use crate::{
    collect,
    github::{GitHubClient, RepoMeta},
    graph::{self, Edge, EdgeKind, Graph, Node},
};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Window bucketing for one commit list, newest to oldest irrelevant —
/// every commit lands in 30d plus each smaller window containing its
/// date. Single rule for per-branch rows and the cross-branch union,
/// never a copy. Undated (unparseable date) lands in 30d only: the
/// server returned it under `since: $w30`, but it can't be placed in
/// a smaller window.
/// Label census over the sampled threads: counts labels on
/// currently-open threads only. Closed threads are resolved work,
/// not backlog scheduling mix, so they never count (a `rust x1`
/// from a closed issue must not read as open backlog).
fn open_issue_label_census(recent_issues: &[crate::github::RecentIssue]) -> BTreeMap<String, u32> {
    let mut issue_labels: BTreeMap<String, u32> = BTreeMap::new();
    for ri in recent_issues {
        if !ri.state.eq_ignore_ascii_case("open") {
            continue;
        }
        for l in &ri.labels {
            *issue_labels.entry(l.clone()).or_insert(0) += 1;
        }
    }
    issue_labels
}

fn bucket_windows(
    commits: &[crate::github::BranchCommit],
    now: &chrono::DateTime<chrono::Utc>,
) -> (u32, u32, u32, u32) {
    let (mut c1, mut c5, mut c15, mut c30) = (0u32, 0u32, 0u32, 0u32);
    for c in commits {
        match c.date {
            Some(d) if d >= *now - chrono::Duration::days(1) => {
                c1 += 1;
                c5 += 1;
                c15 += 1;
                c30 += 1;
            }
            Some(d) if d >= *now - chrono::Duration::days(5) => {
                c5 += 1;
                c15 += 1;
                c30 += 1;
            }
            Some(d) if d >= *now - chrono::Duration::days(15) => {
                c15 += 1;
                c30 += 1;
            }
            _ => {
                c30 += 1;
            }
        }
    }
    (c1, c5, c15, c30)
}

/// Output selection: public subgraph by default (store-safe, committable);
/// true graph only with explicit opt-in (briefing lane, never commit).
pub fn select_output(graph: Graph, include_private: bool) -> Graph {
    if include_private {
        eprintln!("note: --include-private: true-graph output (briefing lane only, never commit)");
        graph
    } else {
        graph::public_subgraph(&graph)
    }
}

/// Provider map, derived live: package name -> `owner/repo` that provides it.
///
/// Reads every portfolio repo's root manifests (Cargo `[package]`,
/// package.json, pyproject, go.mod) plus workspace member Cargo.tomls found
/// via the git tree. Multimap: package -> every providing repo, each list
/// sorted and deduped (deterministic). Collisions are NOT resolved here —
/// the edge pass reports them per-consumer and asserts no edge rather than
/// a wrong one. Truncated trees warn (member list may be partial). No caps —
/// completeness matters here, unlike the budget-bound structure pass.
pub async fn collect_providers(
    client: &GitHubClient,
    repos: &[RepoMeta],
) -> HashMap<String, Vec<String>> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut providers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut sorted: Vec<&RepoMeta> = repos.iter().collect();
    sorted.sort_by(|a, b| a.full_name.cmp(&b.full_name));
    let n = sorted.len();
    for (i, repo) in sorted.iter().enumerate() {
        eprintln!("[providers {}/{}] {}", i + 1, n, repo.full_name);
        let sha = client
            .branch_sha(&repo.full_name, &repo.default_branch)
            .await
            .unwrap_or_default();
        // (path, kind) manifest candidates for name extraction.
        let mut candidates: Vec<(String, &'static collect::ManifestKind)> = vec![];
        if sha.is_empty() {
            // SHA unresolved: blind probes on registry roots, no members.
            for kind in collect::MANIFEST_KINDS {
                candidates.push((kind.file.to_string(), kind));
            }
        } else {
            match client.tree_paths(&repo.full_name, &sha).await {
                Ok(listing) => {
                    if listing.truncated {
                        eprintln!(
                            "warning: {} tree truncated — provider list may be partial",
                            repo.full_name
                        );
                    }
                    for p in &listing.paths {
                        if let Some(kind) = collect::manifest_kind_for_root(p) {
                            candidates.push((p.clone(), kind));
                        } else if let Some(kind) = collect::manifest_kind_for_member(p) {
                            candidates.push((p.clone(), kind));
                        }
                    }
                }
                Err(_) => {
                    for kind in collect::MANIFEST_KINDS {
                        candidates.push((kind.file.to_string(), kind));
                    }
                }
            }
        }
        candidates.sort_by(|a, b| a.0.cmp(&b.0));
        candidates.dedup_by(|a, b| a.0 == b.0);
        for (path, kind) in candidates {
            let text = match client
                .file_content(&repo.full_name, &path, &repo.default_branch)
                .await
            {
                Ok(Some(t)) => t,
                _ => continue,
            };
            if let Some(pkg) = (kind.package_name)(&text) {
                providers
                    .entry(pkg)
                    .or_default()
                    .insert(repo.full_name.clone());
            }
        }
    }
    providers
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect()
}

/// Majority-failure gate: per-repo fail-open covers flakes, but when most
/// probes fail the query or token is broken — abort, never zero the live file.
fn velocity_blackout(failures: u32, total: usize) -> bool {
    total > 0 && failures * 2 > total as u32
}

pub async fn collect_live(
    user: Option<String>,
    org: Option<String>,
    explicit_repos: Vec<String>,
    token: &str,
    allow_unauthenticated: bool,
    velocity_scope: graph::VelocityScope,
) -> Result<Graph> {
    let client = GitHubClient::with_base_optional(
        token.to_string(),
        "https://api.github.com".into(),
        allow_unauthenticated,
    )?;
    if token.is_empty() {
        eprintln!("note: --allow-unauthenticated: no token (public repos only, 60/hr)");
    }

    // 1. Repo set: explicit list (fetched for fork/private facts) or enumerate.
    // Forks included: filtering is the visibility pass's job, not collection's.
    let repos: Vec<RepoMeta> = if !explicit_repos.is_empty() {
        let mut out = vec![];
        for full in &explicit_repos {
            out.push(
                client
                    .get_repo(full)
                    .await
                    .with_context(|| format!("fetching repo {full}"))?,
            );
        }
        out
    } else {
        client
            .enumerate_repos(user.as_deref(), org.as_deref(), true)
            .await?
    };

    let portfolio: BTreeSet<String> = repos.iter().map(|r| r.full_name.clone()).collect();
    // Provider map, derived live every run: each portfolio repo's own
    // manifests declare the package names it provides. Nothing checked in,
    // nothing regenerated by hand — rename a package and the next sweep
    // picks it up. Private repos included (transit; never rendered).
    let aliases = collect_providers(&client, &repos).await;
    if aliases.is_empty() {
        eprintln!("warning: no packages discovered in portfolio manifests — no manifest edges.");
    }

    // API budget (default-branch-only, tree-first, two passes): providers pass
    // (1 SHA + 1 tree + root manifests + member Cargo.tomls, uncapped) then the
    // structure pass (1 tree gates every probe; workflows<=10 + members<=10 +
    // rs<=10; +1 parent fetch for forks missing it — the enumerate endpoint
    // returns parent:null; +1 GraphQL velocity call (per-branch 1d/5d/15d/30d).
    // Typical ~26/repo; sequential today, fan-out in 1.1.
    const WORKFLOW_FILES_CAP: usize = 10;
    const MEMBER_MANIFEST_CAP: usize = 10;
    const RS_FILES_CAP: usize = 10;
    const GO_BIN_CAP: usize = 10;
    /// CI lane: newest completed runs sampled per repo (1 list call +
    /// 1 jobs call per run). Tree-gated on `.github/workflows/` like
    /// the uses-scan, so repos without CI cost zero calls.
    const CI_RUNS_CAP: usize = 10;
    const CI_SINCE_DAYS: i64 = 30;
    {
        let n_repos = repos.len();
        // Providers pass: 1 SHA + 1 tree + ~4 roots + members (uncapped, ~10 typical).
        // Structure pass: as before (tree-gated, caps above).
        let per_repo_worst = (2 + 1 + 4 + 40)
            + (2 + 1
                + 1
                + 2
                + 2
                + 3
                + 1
                + WORKFLOW_FILES_CAP
                + MEMBER_MANIFEST_CAP
                + RS_FILES_CAP
                + GO_BIN_CAP);
        let est_worst = n_repos * per_repo_worst;
        let est_typ = n_repos * 30;
        eprintln!(
            "budget: {n_repos} repos (default branch only): ~{est_typ} API calls typical, ~{est_worst} worst-case \
             (two passes: live provider map + tree-gated structure; CI lane adds 1+R capped for workflow repos; languages lane adds 1/repo; no 404-retry mult; rate limit 5000/hr)"
        );
    }

    // 2. Per-repo collection, sequential (drive middleware concurrency-limits
    // each request; tokio fan-out across repos lands in 1.1).
    // Fork parents: the enumerate endpoint returns `parent: null` for forks,
    // so resolve it here (+1 call/fork) — without it `ahead_by` short-returns
    // None for every fork and the divergence rule never fires.
    let mut repos = repos;
    for repo in repos
        .iter_mut()
        .filter(|r| r.fork && r.parent_full_name.is_none())
    {
        if let Ok(full) = client.get_repo(&repo.full_name).await {
            repo.parent_full_name = full.parent_full_name;
        }
    }
    let mut nodes: Vec<Node> = vec![];
    let mut all_edges: Vec<Edge> = vec![];
    // Briefing digest lines: every phantom nullification + lockfile gate drop.
    let mut digest: Vec<String> = vec![];
    // Sweep-owner authorship for velocity: one lookup, every `history`
    // call filtered by it. Fail-open to all-authors (org scope or a
    // broken lookup) with a digest note — never abort on this.
    let sweep_owner: Option<String> = repos.first().map(|r| r.owner.clone());
    let velocity_author: Option<(String, String)> = match sweep_owner {
        Some(login) => match client.owner_user_id(&login).await {
            Ok(id) => {
                digest.push(format!("velocity: owner-filtered to {login}"));
                Some((login, id))
            }
            Err(_) => {
                digest.push(format!(
                    "velocity: owner id unresolvable for {login} — counts all authors"
                ));
                None
            }
        },
        None => None,
    };
    // Velocity probe failures: per-repo fail-open covers flakes, but a
    // majority failing means the probe/token is broken — gate below aborts.
    let mut velocity_failures: u32 = 0;

    let now = chrono::Utc::now();
    for (i, repo) in repos.iter().enumerate() {
        eprintln!(
            "[{}/{}] {} @{} …",
            i + 1,
            repos.len(),
            repo.full_name,
            repo.default_branch
        );
        let ahead_by = match client.ahead_by(repo).await {
            Ok(v) => {
                if repo.fork && v.is_none() {
                    digest.push(format!(
                        "{}: ahead_by unavailable (private/deleted upstream?) — fail-open to hidden unless load-bearing",
                        repo.full_name
                    ));
                }
                if let Some(a) = &v
                    && a.raw > a.own
                {
                    digest.push(format!(
                        "{}: {} ahead commits, {} authored by you — stale fork of rewritten upstream counts as pristine, not diverged",
                        repo.full_name, a.raw, a.own
                    ));
                }
                v.map(|a| a.own)
            }
            Err(_) => None,
        };
        // Velocity + recent PRs in one GraphQL call: per-branch 1d/5d/15d/30d
        // counts + head SHAs + newest dates; PR titles keyed by head-ref
        // branch. Headline gauges sum the in-scope branches
        // (`--velocity-scope`, default all); branch_heat keeps
        // every branch regardless. The default head SHA rides the same
        // response, so no separate branch_sha call.
        // Fail-open 0 with a digest note — a silent 0 would read as dead.
        let velocity = match client
            .repo_velocity(
                &repo.owner,
                &repo.name,
                &now,
                velocity_author.as_ref().map(|(_, id)| id.as_str()),
            )
            .await
        {
            Ok(v) => v,
            Err(e) => {
                // Carry the cause: a bare note hid a query-wide breakage
                // (every probe failing identically) behind 97 zeros.
                velocity_failures += 1;
                let why: String = format!("{e:#}").chars().take(150).collect();
                digest.push(format!(
                    "{}: commit velocity unavailable ({why}) — heat fail-open 0",
                    repo.full_name
                ));
                crate::github::RepoVelocity::default()
            }
        };
        let velocities = velocity.branches;
        let in_scope = |b: &crate::github::BranchVelocity| {
            velocity_scope.includes(&repo.default_branch, &b.name)
        };
        let mut branch_heat: Vec<graph::BranchHeat> = velocities
            .iter()
            .map(|b| {
                let (c1, c5, c15, c30) = bucket_windows(&b.commits, &now);
                graph::BranchHeat {
                    branch: b.name.clone(),
                    is_default: b.name == repo.default_branch,
                    commits_1d: c1,
                    commits_5d: c5,
                    commits_15d: c15,
                    commits_30d: c30,
                }
            })
            .collect();
        branch_heat.sort_by(|a, b| {
            b.commits_30d
                .cmp(&a.commits_30d)
                .then(b.commits_5d.cmp(&a.commits_5d))
                .then(a.branch.cmp(&b.branch))
        });
        let default_v = velocities.iter().find(|b| b.name == repo.default_branch);
        if default_v.is_none() && !velocities.is_empty() {
            digest.push(format!(
                "{}: default branch missing from refs — tree probes blind",
                repo.full_name
            ));
        }
        let (commits_1d, commits_5d, commits_15d, commits_30d, latest_30d, latest_overall, b_sha) =
            match default_v {
                Some(b) => {
                    // Headline windows are the oid union across in-scope
                    // branches, bucketed by date. The same commit reachable
                    // from main plus five dependabot branches counts once —
                    // the old branch-sum counted it six times.
                    let mut seen: BTreeSet<&str> = BTreeSet::new();
                    let mut union: Vec<crate::github::BranchCommit> = vec![];
                    for v in velocities.iter().filter(|v| in_scope(v)) {
                        if v.truncated {
                            digest.push(format!(
                                "{}: {} hit the 100-commit list cap — windows undercount",
                                repo.full_name, v.name
                            ));
                        }
                        for c in &v.commits {
                            if seen.insert(c.oid.as_str()) {
                                union.push(c.clone());
                            }
                        }
                    }
                    let (c1, c5, c15, c30) = bucket_windows(&union, &now);
                    (
                        c1,
                        c5,
                        c15,
                        c30,
                        velocities
                            .iter()
                            .filter(|v| in_scope(v))
                            .filter_map(|v| v.latest_30d)
                            .max(),
                        velocities
                            .iter()
                            .filter(|v| in_scope(v))
                            .filter_map(|v| v.latest_overall)
                            .max(),
                        b.head_sha.clone(),
                    )
                }
                None => (0, 0, 0, 0, None, None, String::new()),
            };
        // Latest commit anywhere: the 30d window's newest IS the newest
        // overall when non-empty. Only empty baselines use the overall
        // newest (dormant repos — exactly where idle matters). Feature
        // work counts, so a live branch keeps the repo warm.
        let last_commit_at = match latest_30d {
            Some(d) => Some(d),
            None if commits_30d == 0 => latest_overall,
            None => None,
        };
        // Captured gauges as of collection (frozen into the JSON; live
        // paths recompute from the inputs above via the same formula).
        // Focus is the mean of the available heats — triage-free repos
        // score on commits alone, commit-free weeks on issues alone.
        let commit_heat =
            graph::commit_heat_from_windows(commits_1d, commits_5d, commits_15d, commits_30d);
        // Issue comment volume (owner-authored when the sweep owner
        // resolved, all authors on fail-open) + label census + plan
        // threads — all from the sampled `recentIssues` in the same
        // GraphQL call, no new requests. Opening plus commenting is
        // focus; an untouched thread is just backlog.
        let sweep_login: Option<&str> = velocity_author.as_ref().map(|(l, _)| l.as_str());
        let mine = |a: &Option<String>| match (sweep_login, a) {
            (Some(login), Some(who)) => who.eq_ignore_ascii_case(login),
            (None, _) => true,
            _ => false,
        };
        let in_window = |days: i64| {
            let cut = now - chrono::Duration::days(days);
            velocity
                .recent_issues
                .iter()
                .flat_map(|ri| ri.comments.iter())
                .filter(|c| c.created_at.is_some_and(|t| t >= cut) && mine(&c.author))
                .count()
                .min(u32::MAX as usize) as u32
        };
        let (cc1, cc5, cc15, cc30) = (in_window(1), in_window(5), in_window(15), in_window(30));
        let issue_labels = open_issue_label_census(&velocity.recent_issues);
        let recent_issues: Vec<graph::RecentIssue> = velocity
            .recent_issues
            .iter()
            .map(|ri| graph::RecentIssue {
                number: ri.number,
                title: ri.title.clone(),
                state: ri.state.clone(),
                status: ri.status.clone(),
                status_category: ri.status_category.clone(),
                labels: ri.labels.clone(),
                comments: ri.comments.len().min(u32::MAX as usize) as u32,
            })
            .collect();
        let issue_heat = graph::commit_heat_from_windows(cc1, cc5, cc15, cc30);
        let focus = last_commit_at.or(repo.pushed_at).map(|t| {
            let idle = (chrono::Utc::now() - t).num_days().max(0) as f32;
            let heats: Vec<f32> = [commit_heat, issue_heat].into_iter().flatten().collect();
            let base = if heats.is_empty() {
                0.0
            } else {
                heats.iter().sum::<f32>() / heats.len() as f32
            };
            base - idle / 30.0
        });
        // Structure stays default-branch: manifests/trees/edges come from
        // the default tree (proposals aren't structure). Velocity is
        // all-branch (branch_heat); `declaring_branches` still records the
        // single branch the manifests were read from.
        let b_name = repo.default_branch.clone();
        let branch_names: Vec<String> = vec![b_name.clone()];

        // Manifests/etc. from the default branch; each edge carries it.
        let mut manifest_union = collect::ManifestSet::default();
        let mut lock_union: BTreeSet<String> = BTreeSet::new();
        let mut saw_lockfile = false;
        let mut lock_versions: HashMap<String, String> = HashMap::new();
        let mut submodule_targets: BTreeSet<String> = BTreeSet::new();
        let mut workflow_targets: BTreeSet<String> = BTreeSet::new();
        let mut docs_targets: BTreeSet<String> = BTreeSet::new();
        // package -> referenced? (None = unscanned -> match)
        let mut use_sites: HashMap<String, bool> = HashMap::new();
        // Ships an executable? Manifest-text signals merge here;
        // Cargo explicit-primary + autobins resolve against the
        // already-fetched tree below — zero new calls.
        let mut has_default_binary = false;
        let mut autobin_pkgs: Vec<(String, String)> = vec![];
        // Tree-gated CI gate, hoisted out of the probe scope below: the
        // CI lane reuses it, so repos without `.github/workflows/` cost
        // zero CI calls (no extra tree call to decide).
        let has_ci_workflows: bool;
        // Default-branch-only: edge recency is the source repo's own
        // freshness signal (`pushed_at`, free in enumerate/get). No extra
        // commit-date fetch; single branch means max() is identity.
        let branch_recency: Vec<collect::BranchDecl> = vec![collect::BranchDecl {
            branch: b_name.clone(),
            recency: repo.pushed_at,
        }];
        // Agent-parseability audit (free: derived from the tree already fetched).
        let mut has_readme = false;
        let mut has_llms_txt = false;
        let mut has_agents_md = false;
        let mut has_license_file = false;

        {
            // Tree-first: one tree call gates every existence probe.
            // Files are only fetched when present in the tree, so
            // missing-file 404s (x4 drive-retry each) drop to ~zero.
            let tree_set: Option<BTreeSet<String>> = if b_sha.is_empty() {
                None // SHA unresolved: fall back to blind probes
            } else {
                match client.tree_paths(&repo.full_name, &b_sha).await {
                    Ok(listing) => {
                        if listing.truncated {
                            digest.push(format!(
                                "{}@{}: git tree truncated — workspace members/.rs list incomplete",
                                repo.full_name, b_name
                            ));
                        }
                        Some(listing.paths.into_iter().collect())
                    }
                    Err(_) => None, // tree failed: fall back to blind probes
                }
            };
            let has = |p: &str| -> bool {
                match &tree_set {
                    Some(set) => set.contains(p),
                    None => true, // no tree: probe (fail-open, may 404)
                }
            };
            // has_* surfaces: exact tree hits (case-insensitive where GitHub varies).
            if let Some(set) = &tree_set {
                has_readme = set.iter().any(|p| {
                    p.eq_ignore_ascii_case("README.md") || p.eq_ignore_ascii_case("README")
                });
                has_llms_txt = set.iter().any(|p| p == "llms.txt" || p == "llms-full.txt");
                has_agents_md = set.iter().any(|p| {
                    p.eq_ignore_ascii_case("AGENTS.md") || p.eq_ignore_ascii_case("agents.md")
                });
                has_license_file = set.iter().any(|p| {
                    p == "LICENSE"
                        || p.starts_with("LICENSE-")
                        || p.starts_with("LICENSE.")
                        || p.eq_ignore_ascii_case("licence")
                });
            }

            // Manifests, registry-driven: one loop over MANIFEST_KINDS.
            // Presence-union: the package is declared or it isn't. Walked
            // kinds (Cargo) additionally merge workspace members (below) and
            // run the use-site scan. No per-ecosystem branches.
            let mut walked_present = false;
            // Root workspace fallback for members whose `default-run`
            // uses `workspace = true` (no new calls — root text in hand).
            let mut workspace_default_run: Option<String> = None;
            for kind in collect::MANIFEST_KINDS {
                if !has(kind.file) {
                    continue;
                }
                if kind.walk_members {
                    walked_present = true;
                }
                let text: Option<String> = client
                    .file_content(&repo.full_name, kind.file, &b_name)
                    .await
                    .unwrap_or_default();
                if let Some(text) = text
                    && let Ok(m) = (kind.parse)(&text)
                {
                    // Presence-union: the package is declared or it isn't.
                    for (k, v) in m.deps {
                        manifest_union.deps.entry(k).or_insert(v);
                    }
                    manifest_union.workspace_members.extend(m.workspace_members);
                    manifest_union.workspace_members.sort();
                    manifest_union.workspace_members.dedup();
                    // Binary signal rides the same text — no new calls.
                    // Cargo is tree-gated (lib presence + autobin layout),
                    // so it bypasses the registry `has_binary` hook. The
                    // manifest parses once; every question reads the value.
                    if kind.file == "Cargo.toml" {
                        let parsed = collect::cargo_value(&text);
                        if workspace_default_run.is_none() {
                            workspace_default_run = collect::cargo_workspace_default_run(&text);
                        }
                        let has_lib_file = tree_set
                            .as_ref()
                            .is_some_and(|set| set.contains("src/lib.rs"));
                        if collect::cargo_explicit_primary_bin_from_value(
                            &parsed,
                            has_lib_file,
                            workspace_default_run.as_deref(),
                        ) {
                            has_default_binary = true;
                        }
                        autobin_pkgs.push((String::new(), text.clone()));
                    } else if kind.has_binary.is_some_and(|f| f(&text)) {
                        has_default_binary = true;
                    }
                }
            }
            // Workspace members walked via git trees, collapsed to repo node.
            // Single branch scanned, so the use-site verdict is complete
            // (capped at RS_FILES_CAP with a digest note when partial).
            // Zero references nullifies (phantom dep).
            if walked_present && let Some(set) = &tree_set {
                // Fetch member manifests (cap MEMBER_MANIFEST_CAP to bound API cost).
                let member_files: Vec<(&String, &'static collect::ManifestKind)> = set
                    .iter()
                    .filter_map(|p| collect::manifest_kind_for_member(p).map(|k| (p, k)))
                    .take(MEMBER_MANIFEST_CAP)
                    .collect();
                for (mf, kind) in member_files {
                    if let Ok(Some(mt)) = client.file_content(&repo.full_name, mf, &b_name).await
                        && let Ok(mm) = (kind.parse)(&mt)
                    {
                        for (k, v) in mm.deps {
                            manifest_union.deps.entry(k).or_insert(v);
                        }
                        if kind.file == "Cargo.toml"
                            && let Some(dir) = mf.strip_suffix("/Cargo.toml")
                        {
                            let parsed = collect::cargo_value(&mt);
                            let lib = format!("{dir}/src/lib.rs");
                            let has_lib_file = tree_set
                                .as_ref()
                                .is_some_and(|set| set.contains(lib.as_str()));
                            if collect::cargo_explicit_primary_bin_from_value(
                                &parsed,
                                has_lib_file,
                                workspace_default_run.as_deref(),
                            ) {
                                has_default_binary = true;
                            }
                            autobin_pkgs.push((dir.to_string(), mt.clone()));
                        } else if kind.has_binary.is_some_and(|f| f(&mt)) {
                            has_default_binary = true;
                        }
                    }
                }
                // Rust use-site check: .rs files capped. Partial coverage is
                // fail-open (keep the edge): a capped scan that finds zero
                // refs proves nothing, so unscanned verdicts stay absent
                // (build_manifest_edges treats absent as match). Only a FULL
                // scan with zero refs nullifies (phantom dep).
                {
                    let total_rs = set.iter().filter(|p| p.ends_with(".rs")).count();
                    let rs_files: Vec<_> = set
                        .iter()
                        .filter(|p| p.ends_with(".rs"))
                        .take(RS_FILES_CAP)
                        .cloned()
                        .collect();
                    let partial = total_rs > rs_files.len();
                    if partial {
                        digest.push(format!(
                                "{}@{}: .rs file list capped at {RS_FILES_CAP} of {total_rs} — use-site verdict is partial (fail-open, edges kept)",
                                repo.full_name, b_name
                            ));
                    }
                    if !rs_files.is_empty() {
                        let mut contents: Vec<String> = vec![];
                        for f in rs_files.iter() {
                            if let Ok(Some(c)) =
                                client.file_content(&repo.full_name, f, &b_name).await
                            {
                                contents.push(c);
                            }
                        }
                        for pkg in manifest_union.deps.keys().cloned().collect::<Vec<_>>() {
                            let used = contents
                                .iter()
                                .any(|src| collect::rust_crate_used(&pkg, src));
                            if used {
                                use_sites
                                    .entry(pkg.clone())
                                    .and_modify(|e| *e = *e || used)
                                    .or_insert(used);
                            } else if !partial {
                                use_sites
                                    .entry(pkg.clone())
                                    .and_modify(|e| *e = *e || used)
                                    .or_insert(used);
                                digest.push(format!(
                                        "{}@{}: phantom-nullified `{}` (zero use-sites in {RS_FILES_CAP} scanned files, full coverage)",
                                        repo.full_name, b_name, pkg
                                    ));
                            }
                            // partial + unused = fail-open: no entry (match),
                            // no phantom line — the cap note above covers it.
                        }
                    }
                }
                // Cargo autobins: primary products only, checked against the
                // fetched tree — zero calls. `src/main.rs` always counts
                // (named for the package); `src/bin/*` counts for pure-bin
                // packages, else only when matching `package.name` /
                // `default-run` — helpers (`xtask`, `codegen`) never fire.
                // Layout follows Cargo's own discovery: top-level `*.rs`
                // plus direct-child `*/main.rs`; deeper modules ignored.
                if !has_default_binary {
                    for (dir, text) in &autobin_pkgs {
                        let parsed = collect::cargo_value(text);
                        if collect::cargo_autobins_disabled_from_value(&parsed) {
                            continue;
                        }
                        if !collect::cargo_has_package_from_value(&parsed) {
                            continue; // virtual root: no package to name
                        }
                        let pkg_name = collect::cargo_package_name(text);
                        let default_run =
                            collect::cargo_default_run_from_value(&parsed).or_else(|| {
                                let inherits = parsed
                                    .get("package")
                                    .and_then(|p| p.get("default-run"))
                                    .and_then(|d| d.as_table())
                                    .is_some_and(|t| {
                                        t.get("workspace")
                                            .and_then(|w| w.as_bool())
                                            .unwrap_or(false)
                                    });
                                if inherits {
                                    workspace_default_run
                                        .clone()
                                        .map(|s| s.to_lowercase().replace('_', "-"))
                                } else {
                                    None
                                }
                            });
                        let lib_path = if dir.is_empty() {
                            "src/lib.rs".to_string()
                        } else {
                            format!("{dir}/src/lib.rs")
                        };
                        let has_lib = collect::cargo_has_explicit_lib_from_value(&parsed)
                            || set.contains(lib_path.as_str());
                        let main = if dir.is_empty() {
                            "src/main.rs".to_string()
                        } else {
                            format!("{dir}/src/main.rs")
                        };
                        if set.contains(main.as_str()) {
                            has_default_binary = true;
                            break;
                        }
                        let prefix = if dir.is_empty() {
                            String::new()
                        } else {
                            format!("{dir}/")
                        };
                        let mut hit = false;
                        for p in set.iter() {
                            let rel = if prefix.is_empty() {
                                p.as_str()
                            } else {
                                match p.strip_prefix(prefix.as_str()) {
                                    Some(r) => r,
                                    None => continue,
                                }
                            };
                            let Some(bin) = collect::cargo_src_bin_name(rel) else {
                                continue;
                            };
                            if !has_lib {
                                hit = true;
                                break;
                            }
                            // lib present: only the namesake counts.
                            let nn = bin.to_lowercase().replace('_', "-");
                            if Some(&nn) == pkg_name.as_ref() {
                                hit = true;
                                break;
                            }
                            if let Some(dr) = &default_run
                                && &nn == dr
                            {
                                hit = true;
                                break;
                            }
                        }
                        if hit {
                            has_default_binary = true;
                            break;
                        }
                    }
                }
            }
            // Go binaries: `package main` in tree-gated candidates
            // (`main.go` anywhere, `cmd/**/*.go`), capped — the only
            // binary signal that needs source, so the only new calls.
            if !has_default_binary
                && has("go.mod")
                && let Some(set) = &tree_set
            {
                let cands: Vec<&String> = set
                    .iter()
                    .filter(|p| {
                        *p == "main.go"
                            || p.ends_with("/main.go")
                            || (p.starts_with("cmd/") && p.ends_with(".go"))
                    })
                    .take(GO_BIN_CAP)
                    .collect();
                for c in cands {
                    if let Ok(Some(src)) = client.file_content(&repo.full_name, c, &b_name).await
                        && collect::go_has_main(&src)
                    {
                        has_default_binary = true;
                        break;
                    }
                }
            }
            // Lockfile gate: presence confirms, absence-with-lockfile deletes.
            // Tree-gated: only fetched when the lockfile is in the tree.
            // Versions feed Edge.version (briefing fact, never scored).
            for lock in ["Cargo.lock", "package-lock.json"] {
                if !has(lock) {
                    continue;
                }
                if let Ok(Some(text)) = client.file_content(&repo.full_name, lock, &b_name).await
                    && let Some((names, versions)) = collect::parse_lockfile_names(lock, &text)
                {
                    saw_lockfile = true;
                    lock_union.extend(names);
                    for (k, v) in versions {
                        lock_versions.entry(k).or_insert(v);
                    }
                }
            }

            // Submodules: .gitmodules -> owner/repo pins (1.0 flat).
            // Tree-gated: skipped when absent from the tree.
            if has(".gitmodules")
                && let Ok(Some(text)) = client
                    .file_content(&repo.full_name, ".gitmodules", &b_name)
                    .await
            {
                for (_, url) in collect::parse_gitmodules(&text) {
                    if let Some(target) = collect::github_repo_from_url(&url)
                        && portfolio.contains(&target)
                    {
                        submodule_targets.insert(target);
                    }
                }
            }

            // Workflows: list .github/workflows, scan `uses: owner/repo`.
            // Tree-gated: skip the list call when no workflow prefix in tree.
            // The CI lane reuses the same gate (no extra tree call).
            has_ci_workflows = match &tree_set {
                Some(set) => set.iter().any(|p| p.starts_with(".github/workflows/")),
                None => true,
            };
            if has_ci_workflows
                && let Ok(files) = client
                    .list_dir(&repo.full_name, ".github/workflows", &b_name)
                    .await
            {
                for f in files.iter().take(WORKFLOW_FILES_CAP) {
                    if let Ok(Some(text)) = client.file_content(&repo.full_name, f, &b_name).await {
                        for u in collect::scan_workflow_uses(&text) {
                            // `uses: owner/repo` — strip action subpaths (`me/reusable/.github/...`).
                            let base = u.split('/').take(2).collect::<Vec<_>>().join("/");
                            if portfolio.contains(&base) && base != repo.full_name {
                                workflow_targets.insert(base);
                            }
                        }
                    }
                }
            }

            // Docs: README.md + llms.txt links to siblings. Tree-gated.
            for doc in ["README.md", "llms.txt"] {
                if !has(doc) {
                    continue;
                }
                if let Ok(Some(text)) = client.file_content(&repo.full_name, doc, &b_name).await {
                    for link in collect::scan_docs_links(&text) {
                        if portfolio.contains(&link) && link != repo.full_name {
                            docs_targets.insert(link);
                        }
                    }
                }
            }
        }

        // CI usage (REST runs + jobs, tree-gated above): raw label-set
        // inventory + wall-clock minutes. Fail-open empty —
        // most repos run no CI, and a missing endpoint reads as none.
        // Cost: 1 list call + 1 jobs call per sampled run, capped.
        let ci_usage_30d = if has_ci_workflows {
            let since = now - chrono::Duration::days(CI_SINCE_DAYS);
            client
                .repo_ci_usage(&repo.full_name, &since, CI_RUNS_CAP)
                .await
                .unwrap_or_default()
        } else {
            graph::CiUsage::default()
        };

        // Language breakdown (REST languages endpoint, 1 call/repo):
        // per-language byte counts for the selected-row pills. Fail-open
        // to empty — renderers fall back to the primary `language`, so an
        // old graph or a missing endpoint renders exactly as before.
        let languages = client
            .repo_languages(&repo.full_name)
            .await
            .unwrap_or_default();

        // Manifest edges (one per target, default branch).
        let lock_gate: Option<BTreeSet<String>> =
            if saw_lockfile { Some(lock_union) } else { None };
        let mut ambiguities: Vec<(String, Vec<String>)> = vec![];
        let mut edges = collect::build_manifest_edges(
            &repo.full_name,
            &branch_recency,
            &manifest_union,
            &aliases,
            &portfolio,
            lock_gate.as_ref(),
            &use_sites,
            &lock_versions,
            &mut ambiguities,
        );
        for (pkg, candidates) in ambiguities {
            digest.push(format!(
                "{}: ambiguous dep `{pkg}` provided by {} — no edge (not asserting a wrong one)",
                repo.full_name,
                candidates.join(", ")
            ));
        }
        // Submodule / workflow / docs associations (displayed only).
        for t in submodule_targets {
            edges.push(Edge {
                source: repo.full_name.clone(),
                target: t,
                kind: EdgeKind::Submodule,
                declaring_branches: branch_names.clone(),
                recency: None,
                version: None,
            });
        }
        for t in workflow_targets {
            edges.push(Edge {
                source: repo.full_name.clone(),
                target: t,
                kind: EdgeKind::Workflow,
                declaring_branches: branch_names.clone(),
                recency: None,
                version: None,
            });
        }
        for t in docs_targets {
            edges.push(Edge {
                source: repo.full_name.clone(),
                target: t,
                kind: EdgeKind::Docs,
                declaring_branches: branch_names.clone(),
                recency: None,
                version: None,
            });
        }
        // Registry (reverse-deps) + xrefs land in milestone 1.1 — same shape.
        let n_new = all_edges.len();
        all_edges.extend(edges);
        eprintln!(
            "    -> {} new edges ({} total), {} manifest deps",
            all_edges.len() - n_new,
            all_edges.len(),
            manifest_union.deps.len()
        );
        if has_default_binary {
            digest.push(format!(
                "{}: has a default binary (manifest/source signal)",
                repo.full_name
            ));
        }

        nodes.push(Node {
            id: repo.full_name.clone(),
            owner: repo.owner.clone(),
            name: repo.name.clone(),
            fork: repo.fork,
            private: repo.private,
            upstream: repo.parent_full_name.clone(),
            ahead_by,
            pushed_at: repo.pushed_at,
            description: repo.description.clone(),
            topics: repo.topics.clone(),
            language: repo.language.clone(),
            languages,
            // Populated by `Graph::new` from the sweep's primaries.
            language_search_urls: Default::default(),
            homepage: repo.homepage.clone(),
            stars: repo.stars,
            forks_count: repo.forks_count,
            open_issues: repo.open_issues,
            license: repo.license.clone(),
            archived: repo.archived,
            disabled: repo.disabled,
            size_kb: repo.size_kb,
            has_readme,
            has_llms_txt,
            has_agents_md,
            has_license_file,
            commits_1d,
            commits_5d,
            commits_15d,
            commits_30d,
            issues_open_1d: velocity.issues_open_1d,
            issues_open_5d: velocity.issues_open_5d,
            issues_open_15d: velocity.issues_open_15d,
            issues_open_30d: velocity.issues_open_30d,
            issues_closed_1d: velocity.issues_closed_1d,
            issues_closed_5d: velocity.issues_closed_5d,
            issues_closed_15d: velocity.issues_closed_15d,
            issues_closed_30d: velocity.issues_closed_30d,
            issue_comments_1d: cc1,
            issue_comments_5d: cc5,
            issue_comments_15d: cc15,
            issue_comments_30d: cc30,
            issue_labels,
            issue_label_colors: velocity.issue_label_colors,
            recent_issues,
            issue_heat,
            commit_heat,
            focus,
            last_commit_at,
            branch_heat,
            recent_prs: velocity.prs,
            releases_total: velocity.releases_total,
            recent_releases: velocity.releases,
            ci_usage_30d,
            has_default_binary,
            visible: false, // computed below
            visible_reason: None,
            layer: std::collections::BTreeSet::new(), // computed below via apply_layers
        });
    }

    // Pristine forks are never edge targets (`ahead_by == Some(0)` is
    // positive evidence of zero contributions). Dropped before visibility
    // so a phantom edge can't bootstrap load-bearing fan-in. `None`
    // (unknown) fails open.
    {
        let pristine_names: Vec<String> = nodes
            .iter()
            .filter(|n| n.fork && n.ahead_by == Some(0))
            .map(|n| n.id.clone())
            .collect();
        let dropped = cut_pristine_fork_edges(&nodes, &mut all_edges);
        if dropped > 0 {
            digest.push(format!(
                "pristine-fork cut: dropped {dropped} edge(s) to {} (ahead_by=0, not own work)",
                pristine_names.join(", ")
            ));
        }
    }
    graph::apply_visibility(&mut nodes, &all_edges);
    // Systematic probe failure aborts the sweep: a majority failing means
    // the probe itself (or the token) is broken — writing would wipe the
    // live file with zeros. Flakes still fail open per repo above.
    if velocity_blackout(velocity_failures, repos.len()) {
        anyhow::bail!(
            "velocity probe failed on {velocity_failures}/{} repos — aborting instead of writing zeros",
            repos.len()
        );
    }
    graph::apply_layers(&mut nodes, &all_edges);
    let mut g = Graph::new(nodes, all_edges);
    g.velocity_scope = velocity_scope;
    g.velocity_owner = velocity_author.map(|(login, _)| login);
    eprintln!(
        "done: {} repos, {} nodes, {} edges",
        repos.len(),
        g.nodes.len(),
        g.edges.len()
    );

    if !digest.is_empty() {
        eprintln!("-- briefing digest ({} notes) --", digest.len());
        for line in digest.iter().take(50) {
            eprintln!("  {line}");
        }
    }
    Ok(g)
}

/// CI-only merge lane: collect Actions usage for every node in an
/// already-swept graph and fill `ci_usage_30d` in place. Testing lane —
/// ~1+R calls/repo instead of a full sweep, gated by the caller on
/// `--format ci`. Order, gauges, and `generated_at` are preserved;
/// only the CI fields move. Per-repo fail-open to empty.
pub async fn merge_ci_usage(
    client: &GitHubClient,
    graph: &mut Graph,
    since_days: i64,
    runs_cap: usize,
) {
    let since = chrono::Utc::now() - chrono::Duration::days(since_days);
    let n = graph.nodes.len();
    for (i, node) in graph.nodes.iter_mut().enumerate() {
        eprintln!("[ci {}/{}] {} …", i + 1, n, node.id);
        match client.repo_ci_usage(&node.id, &since, runs_cap).await {
            Ok(u) => node.ci_usage_30d = u,
            Err(_) => node.ci_usage_30d = graph::CiUsage::default(),
        }
    }
    eprintln!("ci merge done: {n} repos");
}

/// Drop edges targeting pristine forks (`ahead_by == Some(0)`).
/// Positive evidence of zero contributions: not own work, never a
/// proximity. Returns the number dropped. `None` (unknown) fails open.
pub fn cut_pristine_fork_edges(nodes: &[Node], all_edges: &mut Vec<Edge>) -> usize {
    use std::collections::BTreeSet;
    let pristine: BTreeSet<&str> = nodes
        .iter()
        .filter(|n| n.fork && n.ahead_by == Some(0))
        .map(|n| n.id.as_str())
        .collect();
    if pristine.is_empty() {
        return 0;
    }
    let before = all_edges.len();
    all_edges.retain(|e| !pristine.contains(e.target.as_str()));
    before - all_edges.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velocity_blackout_gates_majority_failure() {
        // Flakes pass through; a broken probe aborts instead of zeroing.
        assert!(!velocity_blackout(0, 97));
        assert!(!velocity_blackout(3, 97));
        assert!(!velocity_blackout(48, 97));
        assert!(velocity_blackout(49, 97));
        assert!(velocity_blackout(97, 97));
        assert!(!velocity_blackout(0, 0));
    }

    #[test]
    fn open_issue_label_census_ignores_closed_threads() {
        // term-wm case: `rust x1` came from closed #400; no open
        // thread carries it, so the census must not show it.
        use crate::github::RecentIssue;
        let ri = |number: u64, state: &str, labels: &[&str]| RecentIssue {
            number,
            title: format!("issue {number}"),
            state: state.to_string(),
            status: None,
            status_category: None,
            labels: labels.iter().map(|s| s.to_string()).collect(),
            comments: vec![],
        };
        let recent = vec![
            ri(414, "OPEN", &["enhancement"]),
            ri(131, "OPEN", &["enhancement", "needs research"]),
            ri(400, "CLOSED", &["bug", "rust"]),
            ri(398, "CLOSED", &["bug"]),
        ];
        let got = open_issue_label_census(&recent);
        let mut want = BTreeMap::new();
        want.insert("enhancement".to_string(), 2);
        want.insert("needs research".to_string(), 1);
        assert_eq!(got, want);
    }

    #[test]
    fn bucket_windows_places_each_commit_in_its_windows() {
        // The dedupe fix's bucketing rule: a 12h-old commit lands in
        // every window; undated lands in 30d only (server returned it
        // under since:$w30, but it can't be placed smaller).
        use crate::github::BranchCommit;
        let now = chrono::Utc::now();
        let at = |h: i64| BranchCommit {
            oid: format!("c{h}"),
            date: Some(now - chrono::Duration::hours(h)),
        };
        let commits = vec![
            at(12),
            at(72),
            at(240),
            at(480),
            BranchCommit {
                oid: "undated".into(),
                date: None,
            },
        ];
        assert_eq!(bucket_windows(&commits, &now), (1, 2, 3, 5));
    }

    #[test]
    fn union_counts_shared_ancestry_once() {
        // The bug: main's commits reachable from five dependabot
        // branches summed six times. The union counts each oid once.
        use crate::github::BranchCommit;
        use std::collections::BTreeSet;
        let now = chrono::Utc::now();
        let main = vec![
            BranchCommit {
                oid: "m1".into(),
                date: Some(now - chrono::Duration::hours(12)),
            },
            BranchCommit {
                oid: "m2".into(),
                date: Some(now - chrono::Duration::days(20)),
            },
        ];
        let bot = vec![
            BranchCommit {
                oid: "m1".into(),
                date: Some(now - chrono::Duration::hours(12)),
            },
            BranchCommit {
                oid: "m2".into(),
                date: Some(now - chrono::Duration::days(20)),
            },
        ];
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut union: Vec<BranchCommit> = vec![];
        for list in [&main, &bot, &bot, &bot, &bot, &bot] {
            for c in list {
                if seen.insert(c.oid.as_str()) {
                    union.push(c.clone());
                }
            }
        }
        // Six branches, two unique commits — not twelve.
        assert_eq!(union.len(), 2);
        assert_eq!(bucket_windows(&union, &now), (1, 1, 1, 2));
    }

    fn test_graph_with_private() -> Graph {
        let mut nodes = vec![
            Node {
                id: "me/pub".into(),
                owner: "me".into(),
                name: "pub".into(),
                fork: false,
                private: false,
                upstream: None,
                ahead_by: None,
                pushed_at: None,
                description: None,
                topics: vec![],
                language: None,
                languages: Default::default(),
                language_search_urls: Default::default(),
                homepage: None,
                stars: 0,
                forks_count: 0,
                open_issues: 0,
                license: None,
                archived: false,
                disabled: false,
                size_kb: 0,
                has_readme: false,
                has_llms_txt: false,
                has_agents_md: false,
                has_license_file: false,
                commits_1d: 0,
                commits_5d: 0,
                commits_15d: 0,
                commits_30d: 0,
                issues_open_1d: 0,
                issues_open_5d: 0,
                issues_open_15d: 0,
                issues_open_30d: 0,
                issues_closed_1d: 0,
                issues_closed_5d: 0,
                issues_closed_15d: 0,
                issues_closed_30d: 0,
                issue_comments_1d: 0,
                issue_comments_5d: 0,
                issue_comments_15d: 0,
                issue_comments_30d: 0,
                issue_labels: Default::default(),
                issue_label_colors: Default::default(),
                recent_issues: vec![],
                issue_heat: None,
                commit_heat: None,
                focus: None,
                last_commit_at: None,
                branch_heat: vec![],
                visible: true,
                recent_prs: vec![],
                ci_usage_30d: Default::default(),
                visible_reason: None,
                layer: std::collections::BTreeSet::new(),
                has_default_binary: false,
                releases_total: 0,
                recent_releases: vec![],
            },
            Node {
                id: "me/secret".into(),
                owner: "me".into(),
                name: "secret".into(),
                fork: false,
                private: true,
                upstream: None,
                ahead_by: None,
                pushed_at: None,
                description: None,
                topics: vec![],
                language: None,
                languages: Default::default(),
                language_search_urls: Default::default(),
                homepage: None,
                stars: 0,
                forks_count: 0,
                open_issues: 0,
                license: None,
                archived: false,
                disabled: false,
                size_kb: 0,
                has_readme: false,
                has_llms_txt: false,
                has_agents_md: false,
                has_license_file: false,
                commits_1d: 0,
                commits_5d: 0,
                commits_15d: 0,
                commits_30d: 0,
                issues_open_1d: 0,
                issues_open_5d: 0,
                issues_open_15d: 0,
                issues_open_30d: 0,
                issues_closed_1d: 0,
                issues_closed_5d: 0,
                issues_closed_15d: 0,
                issues_closed_30d: 0,
                issue_comments_1d: 0,
                issue_comments_5d: 0,
                issue_comments_15d: 0,
                issue_comments_30d: 0,
                issue_labels: Default::default(),
                issue_label_colors: Default::default(),
                recent_issues: vec![],
                issue_heat: None,
                commit_heat: None,
                focus: None,
                last_commit_at: None,
                branch_heat: vec![],
                visible: false,
                visible_reason: None,
                recent_prs: vec![],
                ci_usage_30d: Default::default(),
                layer: std::collections::BTreeSet::new(),
                has_default_binary: false,
                releases_total: 0,
                recent_releases: vec![],
            },
        ];
        let edges = vec![Edge {
            source: "me/pub".into(),
            target: "me/secret".into(),
            kind: EdgeKind::Manifest,
            declaring_branches: vec!["main".into()],
            recency: None,
            version: None,
        }];
        graph::apply_visibility(&mut nodes, &edges);
        graph::apply_layers(&mut nodes, &edges);
        Graph::new(nodes, edges)
    }

    #[test]
    fn default_output_strips_private_opt_in_keeps() {
        let g = test_graph_with_private();
        assert_eq!(g.nodes.len(), 2);
        let pub_out = select_output(g.clone(), false);
        assert!(pub_out.nodes.iter().all(|n| !n.private));
        assert!(pub_out.edges.is_empty());
        let priv_out = select_output(g, true);
        assert_eq!(priv_out.nodes.len(), 2);
    }

    #[test]
    fn graph_json_roundtrips_across_crate_boundary() {
        // Simulates downstream crate use: serialize here, parse back via
        // the library entry point (schema-checked).
        let g = test_graph_with_private();
        let text = crate::output::render_json(&g).unwrap();
        let back = Graph::from_json(&text).unwrap();
        assert_eq!(back.schema_version, crate::graph::SCHEMA_VERSION);
        assert_eq!(back.nodes.len(), 2);
    }

    fn cut_node(id: &str, fork: bool, ahead_by: Option<u32>) -> Node {
        Node {
            id: id.into(),
            owner: "me".into(),
            name: id.rsplit('/').next().unwrap_or(id).into(),
            fork,
            private: false,
            upstream: None,
            ahead_by,
            pushed_at: None,
            description: None,
            topics: vec![],
            language: None,
            languages: Default::default(),
            language_search_urls: Default::default(),
            homepage: None,
            stars: 0,
            forks_count: 0,
            open_issues: 0,
            license: None,
            archived: false,
            disabled: false,
            size_kb: 0,
            has_readme: false,
            has_llms_txt: false,
            has_agents_md: false,
            has_license_file: false,
            commits_1d: 0,
            commits_5d: 0,
            commits_15d: 0,
            commits_30d: 0,
            issues_open_1d: 0,
            issues_open_5d: 0,
            issues_open_15d: 0,
            issues_open_30d: 0,
            issues_closed_1d: 0,
            issues_closed_5d: 0,
            issues_closed_15d: 0,
            issues_closed_30d: 0,
            issue_comments_1d: 0,
            issue_comments_5d: 0,
            issue_comments_15d: 0,
            issue_comments_30d: 0,
            issue_labels: Default::default(),
            issue_label_colors: Default::default(),
            recent_issues: vec![],
            issue_heat: None,
            commit_heat: None,
            focus: None,
            last_commit_at: None,
            branch_heat: vec![],
            visible: false,
            visible_reason: None,
            layer: std::collections::BTreeSet::new(),
            has_default_binary: false,
            releases_total: 0,
            recent_releases: vec![],
            recent_prs: vec![],
            ci_usage_30d: Default::default(),
        }
    }

    fn cut_edge(source: &str, target: &str) -> Edge {
        Edge {
            source: source.into(),
            target: target.into(),
            kind: EdgeKind::Manifest,
            declaring_branches: vec!["main".into()],
            recency: None,
            version: None,
        }
    }

    #[test]
    fn pristine_forks_are_never_edge_targets() {
        // The ratatui case: pristine fork (ahead_by 0) must not anchor.
        let nodes = vec![
            cut_node("me/app", false, None),
            cut_node("me/pristine-fork", true, Some(0)),
            cut_node("me/diverged-fork", true, Some(3)),
            cut_node("me/unknown-fork", true, None),
        ];
        let mut edges = vec![
            cut_edge("me/app", "me/pristine-fork"),
            cut_edge("me/app", "me/diverged-fork"),
            cut_edge("me/app", "me/unknown-fork"),
        ];
        let dropped = cut_pristine_fork_edges(&nodes, &mut edges);
        assert_eq!(dropped, 1);
        assert!(edges.iter().all(|e| e.target != "me/pristine-fork"));
        assert!(edges.iter().any(|e| e.target == "me/diverged-fork"));
        assert!(edges.iter().any(|e| e.target == "me/unknown-fork"));
    }
}
