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

/// Shared caps: one canonical source used by Phase 1 packing and Phase 2 scans.
const WORKFLOW_FILES_CAP: usize = 10;
const RS_FILES_CAP: usize = 10;
const GO_BIN_CAP: usize = 10;
/// Blobs over this size skip GraphQL and go straight to `git_blob` REST
/// (avoids batch timeouts on huge lockfiles).
const BLOB_GRAPHQL_MAX_BYTES: u64 = 128 * 1024;
/// Per-batch GraphQL limits: blobs AND aggregate tree bytes.
const BLOB_BATCH_MAX_N: usize = 25;
const BLOB_BATCH_MAX_BYTES: u64 = 512 * 1024;

/// Canonical path predicates — shared by Phase 1 (`wanted_paths`) and
/// Phase 2 scans so a filter change cannot silently orphan blobs.
fn is_workflow_path(p: &str) -> bool {
    p.starts_with(".github/workflows/") && (p.ends_with(".yml") || p.ends_with(".yaml"))
}
fn is_rs_path(p: &str) -> bool {
    p.ends_with(".rs")
}
fn is_go_candidate(p: &str) -> bool {
    p == "main.go" || p.ends_with("/main.go") || (p.starts_with("cmd/") && p.ends_with(".go"))
}
/// All member manifests, uncapped and sorted — provider registration must
/// never truncate large workspaces (Phase 2 may still cap dep parsing).
fn select_member_manifests(paths: &BTreeSet<String>) -> Vec<String> {
    let mut v: Vec<String> = paths
        .iter()
        .filter(|p| collect::manifest_kind_for_member(p).is_some())
        .cloned()
        .collect();
    v.sort();
    v
}
fn select_workflow_files(paths: &BTreeSet<String>) -> Vec<String> {
    let mut v: Vec<String> = paths
        .iter()
        .filter(|p| is_workflow_path(p))
        .cloned()
        .collect();
    v.sort();
    v.truncate(WORKFLOW_FILES_CAP);
    v
}
fn select_rs_files(paths: &BTreeSet<String>) -> Vec<String> {
    // Rust only: phantom-dep use-site verification needs `use foo` / `foo::`
    // evidence from `.rs` sources. JS/Python/etc. trust manifest deps
    // directly — no source prefetch for those ecosystems.
    let mut v: Vec<String> = paths.iter().filter(|p| is_rs_path(p)).cloned().collect();
    v.sort();
    v.truncate(RS_FILES_CAP);
    v
}
fn select_go_candidates(paths: &BTreeSet<String>) -> Vec<String> {
    // Go only: `go.mod` cannot declare executables, so binary detection
    // requires scanning `package main` sources. Other ecosystems declare
    // binaries in their manifests (Cargo `[bin]`, package.json `bin`,
    // pyproject `scripts`), needing no source reads.
    let mut v: Vec<String> = paths
        .iter()
        .filter(|p| is_go_candidate(p))
        .cloned()
        .collect();
    v.sort();
    v.truncate(GO_BIN_CAP);
    v
}

/// Provider map, derived live in-memory from the single structural fetch:
/// package name -> `owner/repo` that provides it. No second network pass —
/// the main loop already fetched every manifest body via `blob_batch`,
/// so this walks those same texts. Collisions are NOT resolved here.
/// Package registration never depends on dependency-table parsing and each
/// manifest parses at most once here (Phase 2 re-parses for deps).
fn providers_from_blobs(works: &[RepoWork]) -> HashMap<String, Vec<String>> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut providers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for w in works {
        for (path, text) in &w.blobs {
            let kind = collect::manifest_kind_for_root(path)
                .or_else(|| collect::manifest_kind_for_member(path));
            let Some(kind) = kind else { continue };
            if let Some(pkg) = (kind.package_name)(text)
                && !pkg.is_empty()
            {
                providers
                    .entry(pkg)
                    .or_default()
                    .insert(w.repo.full_name.clone());
            }
        }
    }
    providers
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect()
}

/// One repo's single-pass fetch: velocity GraphQL (head SHAs + languages),
/// one recursive tree, blob batches. No `list_dir`, no per-file `/contents`
/// in the happy path, no blind 404 probes. `branch_sha` is a rare fallback
/// only when velocity omits the default branch.
struct RepoWork {
    repo: RepoMeta,
    velocity: crate::github::RepoVelocity,
    tree_paths: Vec<String>,
    blobs: BTreeMap<String, String>,
    has_ci_workflows: bool,
    ci_usage: graph::CiUsage,
    ahead_by: Option<u32>,
}

/// Wanted file list from a tree. Member manifests are uncapped (provider
/// registration must see members 11..N); workflows/.rs/.go stay capped.
/// Callers split `> BLOB_GRAPHQL_MAX_BYTES` blobs to `git_blob` and pack
/// the rest by `<= 25` blobs AND `<= 512 KiB` aggregate.
fn wanted_paths_for_tree(tree_paths: &[String]) -> Vec<String> {
    let set: BTreeSet<&str> = tree_paths.iter().map(|s| s.as_str()).collect();
    let mut out: Vec<String> = vec![];
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let push = |out: &mut Vec<String>, seen: &mut BTreeSet<String>, p: &str| {
        if set.contains(p) && seen.insert(p.to_string()) {
            out.push(p.to_string());
        }
    };
    for kind in collect::MANIFEST_KINDS {
        push(&mut out, &mut seen, kind.file);
    }
    // Uncapped: large workspaces must register members 11..N as providers.
    let set_owned: BTreeSet<String> = tree_paths.iter().cloned().collect();
    for m in select_member_manifests(&set_owned) {
        if seen.insert(m.clone()) {
            out.push(m);
        }
    }
    for f in select_workflow_files(&set_owned) {
        if seen.insert(f.clone()) {
            out.push(f);
        }
    }
    for doc in [
        "README.md",
        "llms.txt",
        ".gitmodules",
        "Cargo.lock",
        "package-lock.json",
    ] {
        push(&mut out, &mut seen, doc);
    }
    // Source prefetch is manifest-gated: Phase 2 only reads `.rs` when
    // `walked_present` (a Cargo manifest exists) and `.go` when `go.mod`
    // exists, so fetching them without the manifest wastes blobs.
    if set.contains("Cargo.toml") {
        for f in select_rs_files(&set_owned) {
            if seen.insert(f.clone()) {
                out.push(f);
            }
        }
    }
    if set.contains("go.mod") {
        for f in select_go_candidates(&set_owned) {
            if seen.insert(f.clone()) {
                out.push(f);
            }
        }
    }
    out
}

/// Majority-failure gate: per-repo fail-open covers flakes, but when most
/// probes fail the query or token is broken — abort, never zero the live file.
fn velocity_blackout(failures: u32, total: usize) -> bool {
    total > 0 && failures * 2 > total as u32
}

/// Download URL for a named release-asset text doc (upstream notes /
/// `INSTALL.md` / `installers.json`), when the asset is present,
/// non-empty, within the byte cap, and carries a download URL. Name
/// match is ASCII case-insensitive so `INSTALL.md` / `install.md` both
/// land. `None` costs 0 calls — the asset list from the velocity query
/// already proved presence/absence.
fn release_doc_download_url<'a>(assets: &'a [graph::ReleaseAsset], name: &str) -> Option<&'a str> {
    let a = assets.iter().find(|a| a.name.eq_ignore_ascii_case(name))?;
    if a.size == 0 || a.size > crate::github::RELEASE_ASSET_TEXT_MAX_BYTES {
        return None;
    }
    a.download_url.as_deref()
}

/// Splice an `installers.json` asset body into the graph as a raw
/// JSON value — deliberately unmodeled: the producer's own
/// `schema` field versions the shape, so future producer fields
/// splice through without a graph change. Fail-open `None` only
/// when the body is not a JSON object (the index is an object by
/// construction; a scalar/array asset is not an index).
///
/// TODO: potentially parse this into a typed installers index
/// once the graph's schema-seal locking gains map support
/// (https://github.com/jzombie/rust-schema-seal/issues/8); until
/// then a freeform value cannot be seal-locked, so it splices raw.
fn splice_installers_json(text: &str) -> Option<serde_json::Value> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value.is_object().then_some(value)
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
    // Stateless budget (single pass, no sidecar): per repo 1 velocity GraphQL
    // (head SHAs + languages + issues/PRs/releases) + 1 tree REST + 1 blob_batch
    // GraphQL + CI only for workflow repos. No branch_sha, no list_dir,
    // no per-file REST in the happy path, no 404 retry (raw client = 1 call).
    const CI_RUNS_CAP: usize = 10;
    const CI_SINCE_DAYS: i64 = 30;
    {
        let n_repos = repos.len();
        let est_typ = n_repos * 4;
        let est_worst = n_repos * (3 + 1 + CI_RUNS_CAP);
        eprintln!(
            "budget: {n_repos} repos (default branch only): ~{est_typ} API calls typical, ~{est_worst} worst-case \
             (1 velocity GQL + 1 tree + 1 blob_batch GQL; CI 1+R capped for workflow repos only; 0 blind 404s; rate limit 5000/hr)"
        );
    }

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
    // Phase 1 (network, single pass): velocity + tree + blob_batch + CI + ahead_by.
    // Strict tree gating: empty/failed SHA or tree => empty blobs, zero blind probes.
    let mut works: Vec<RepoWork> = Vec::with_capacity(repos.len());
    for (i, repo) in repos.iter().enumerate() {
        eprintln!(
            "[fetch {}/{}] {} @{} …",
            i + 1,
            repos.len(),
            repo.full_name,
            repo.default_branch
        );
        let mut velocity = match client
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
                velocity_failures += 1;
                let why: String = format!("{e:#}").chars().take(150).collect();
                digest.push(format!(
                    "{}: commit velocity unavailable ({why}) — heat fail-open 0",
                    repo.full_name
                ));
                crate::github::RepoVelocity::default()
            }
        };
        let mut b_sha = velocity
            .branches
            .iter()
            .find(|b| b.name == repo.default_branch)
            .map(|b| b.head_sha.clone())
            .unwrap_or_default();
        // Rare fallback (0 calls happy path): velocity failure or >100-branch
        // repos where refs(first:100) omits the default branch.
        if b_sha.is_empty()
            && let Ok(sha) = client
                .branch_sha(&repo.full_name, &repo.default_branch)
                .await
        {
            b_sha = sha;
        }
        if b_sha.is_empty() {
            digest.push(format!(
                "{}: default branch SHA unresolved (velocity + branch fallback failed) — structure skipped",
                repo.full_name
            ));
        }
        let (tree_paths, _tree_truncated, oid_map, size_map) = if b_sha.is_empty() {
            (vec![], false, BTreeMap::new(), BTreeMap::new())
        } else {
            match client.tree_paths(&repo.full_name, &b_sha).await {
                Ok(l) => {
                    if l.truncated {
                        digest.push(format!(
                            "{}@{}: git tree truncated — workspace members/.rs list incomplete",
                            repo.full_name, repo.default_branch
                        ));
                    }
                    (l.paths, l.truncated, l.oids, l.sizes)
                }
                Err(_) => (vec![], false, BTreeMap::new(), BTreeMap::new()),
            }
        };
        let wanted = if tree_paths.is_empty() {
            vec![]
        } else {
            wanted_paths_for_tree(&tree_paths)
        };
        // Split: >128 KiB blobs go straight to git_blob; the rest pack by
        // <=25 blobs AND <=512 KiB aggregate tree bytes per GraphQL call.
        // Every path missing from `blobs` after batching (whole-query Err,
        // partial alias None, isBinary/isTruncated, oversize) falls back to
        // per-oid `git_blob` REST (base64, ~100 MB cap — not `/contents/`).
        let mut want_paths: Vec<String> = vec![];
        let mut want_oids: Vec<String> = vec![];
        let mut big_paths: Vec<String> = vec![];
        let mut big_oids: Vec<String> = vec![];
        for p in wanted {
            let Some(oid) = oid_map.get(&p) else { continue };
            let sz = size_map.get(&p).copied().unwrap_or(0);
            if sz > BLOB_GRAPHQL_MAX_BYTES {
                big_paths.push(p);
                big_oids.push(oid.clone());
            } else {
                want_paths.push(p);
                want_oids.push(oid.clone());
            }
        }
        let mut blobs: BTreeMap<String, String> = BTreeMap::new();
        // Size-bounded chunks, executed sequentially (still ~1 call).
        let mut chunks: Vec<(Vec<String>, Vec<String>)> = vec![];
        let mut chunk_paths: Vec<String> = vec![];
        let mut chunk_oids: Vec<String> = vec![];
        let mut chunk_bytes = 0u64;
        for (p, oid) in want_paths.iter().zip(want_oids.iter()) {
            let sz = size_map.get(p).copied().unwrap_or(0);
            if !chunk_paths.is_empty()
                && (chunk_paths.len() >= BLOB_BATCH_MAX_N
                    || chunk_bytes + sz > BLOB_BATCH_MAX_BYTES)
            {
                chunks.push((
                    std::mem::take(&mut chunk_paths),
                    std::mem::take(&mut chunk_oids),
                ));
                chunk_bytes = 0;
            }
            chunk_bytes += sz;
            chunk_paths.push(p.clone());
            chunk_oids.push(oid.clone());
        }
        if !chunk_paths.is_empty() {
            chunks.push((chunk_paths, chunk_oids));
        }
        let mut binary_paths: BTreeSet<String> = BTreeSet::new();
        for (paths_chunk, oids_chunk) in &chunks {
            use crate::github::BlobFetch;
            match client.blob_batch(&repo.owner, &repo.name, oids_chunk).await {
                Ok(fetches) => {
                    for (p, f) in paths_chunk.iter().zip(fetches) {
                        match f {
                            BlobFetch::Text(text) => {
                                blobs.insert(p.clone(), text);
                            }
                            BlobFetch::Binary => {
                                // Never a manifest/source — skip git_blob.
                                binary_paths.insert(p.clone());
                            }
                            BlobFetch::Missing => {
                                // Handled by the per-blob fallback below.
                            }
                        }
                    }
                }
                Err(_) => {
                    // Whole-chunk Err: leave empty, per-blob fallback below.
                }
            }
        }
        // Per-missing-blob fallback via oid-addressed git_blob (not contents API):
        // covers whole-query Err, `Missing` aliases (isTruncated/null-text),
        // and pre-split >128 KiB blobs. `Binary` aliases never reach here
        // (no blob entry, no fallback). 1 retried call per miss.
        for (p, oid) in big_paths
            .iter()
            .chain(want_paths.iter())
            .zip(big_oids.iter().chain(want_oids.iter()))
        {
            if blobs.contains_key(p) || binary_paths.contains(p) {
                continue;
            }
            if let Ok(Some(t)) = client.git_blob(&repo.full_name, oid).await {
                // git_blob returns None for binary/non-UTF8 — no poison.
                blobs.insert(p.clone(), t);
            }
        }
        // YAML-only: a bare `.github/workflows/README.md` must not trigger CI calls.
        let has_ci_workflows = tree_paths.iter().any(|p| is_workflow_path(p));
        let ci_usage = if has_ci_workflows {
            let since = now - chrono::Duration::days(CI_SINCE_DAYS);
            client
                .repo_ci_usage(&repo.full_name, &since, CI_RUNS_CAP)
                .await
                .unwrap_or_default()
        } else {
            graph::CiUsage::default()
        };
        let ahead_by = if repo.fork {
            match client.ahead_by(repo).await {
                Ok(v) => {
                    if v.is_none() {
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
            }
        } else {
            None
        };
        // Release-doc asset texts (upstream notes + `INSTALL.md` +
        // `installers.json`): newest 2 releases only, public repos only,
        // and only when the asset is known present and within the byte
        // cap. 0 calls otherwise. Fail-open: a missed download (or, for
        // the index, a failed parse) reads as `None`.
        if !repo.private {
            for rel in velocity.releases.iter_mut().take(2) {
                let notes_url = release_doc_download_url(
                    &rel.assets,
                    crate::github::UPSTREAM_RELEASE_NOTES_ASSET,
                )
                .map(str::to_string);
                if let Some(u) = notes_url
                    && let Ok(Some(text)) = client.release_asset_text(&u).await
                {
                    rel.upstream_release_notes = Some(text);
                }
                let install_url =
                    release_doc_download_url(&rel.assets, crate::github::INSTALL_MD_ASSET)
                        .map(str::to_string);
                if let Some(u) = install_url
                    && let Ok(Some(text)) = client.release_asset_text(&u).await
                {
                    rel.install_md = Some(text);
                }
                let installers_url =
                    release_doc_download_url(&rel.assets, crate::github::INSTALLERS_JSON_ASSET)
                        .map(str::to_string);
                if let Some(u) = installers_url
                    && let Ok(Some(text)) = client.release_asset_text(&u).await
                {
                    rel.installers_json = splice_installers_json(&text);
                }
            }
        }
        works.push(RepoWork {
            repo: repo.clone(),
            velocity,
            tree_paths,
            blobs,
            has_ci_workflows,
            ci_usage,
            ahead_by,
        });
    }
    // Provider map from the same in-memory blobs — no second network pass.
    let aliases = providers_from_blobs(&works);
    if aliases.is_empty() {
        eprintln!("warning: no packages discovered in portfolio manifests — no manifest edges.");
    }

    for (i, work) in works.iter().enumerate() {
        let repo = &work.repo;
        eprintln!(
            "[{}/{}] {} @{} …",
            i + 1,
            works.len(),
            repo.full_name,
            repo.default_branch
        );
        let ahead_by = work.ahead_by;
        // Velocity already fetched in Phase 1 (single GraphQL with languages).
        let velocity = work.velocity.clone();
        let velocities = &velocity.branches;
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
            // Already noted in Phase-1; keep heat fail-open 0, no blind probes.
        }
        let (commits_1d, commits_5d, commits_15d, commits_30d, latest_30d, latest_overall, _b_sha) =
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
        // Tree-gated CI gate comes from Phase-1 fetch (zero extra calls).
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
        let mut license_files: Vec<String> = vec![];

        // Phase-2 is pure: all bodies already fetched in Phase-1 `blob_batch`.
        // Strict gating: empty tree => empty everything, zero blind 404 probes.
        // Truncation was already logged once in Phase 1 — never duplicate here.
        let has_ci_workflows = work.has_ci_workflows;
        {
            // Tree set comes from Phase-1 fetch, not a second network call.
            let tree_set: Option<BTreeSet<String>> = if work.tree_paths.is_empty() {
                None
            } else {
                Some(work.tree_paths.iter().cloned().collect())
            };
            let blobs = &work.blobs;
            let get_blob = |p: &str| -> Option<String> { blobs.get(p).cloned() };
            let has = |p: &str| -> bool {
                match &tree_set {
                    Some(set) => set.contains(p),
                    None => false, // strict: no tree => no blind probes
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
                license_files = set
                    .iter()
                    .filter(|p| p.starts_with("LICENSE"))
                    .cloned()
                    .collect();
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
                let text: Option<String> = get_blob(kind.file);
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
                // Member manifests come from the Phase-1 blob_batch map — no calls.
                // Uncapped here to match Phase 1 provider registration (large
                // workspaces must not silently drop members 11..N from edges).
                let member_files: Vec<(&String, &'static collect::ManifestKind)> = set
                    .iter()
                    .filter_map(|p| collect::manifest_kind_for_member(p).map(|k| (p, k)))
                    .collect();
                for (mf, kind) in member_files {
                    if let Some(mt) = get_blob(mf)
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
                    // Shared selector: same capped .rs set Phase 1 packed.
                    let total_rs = set.iter().filter(|p| is_rs_path(p)).count();
                    let rs_files: Vec<String> = select_rs_files(set);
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
                            if let Some(c) = get_blob(f) {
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
            // Go binaries: shared selector, bodies already in `blobs`, zero calls.
            if !has_default_binary
                && has("go.mod")
                && let Some(set) = &tree_set
            {
                let cands: Vec<String> = select_go_candidates(set);
                for c in &cands {
                    if let Some(src) = get_blob(c)
                        && collect::go_has_main(&src)
                    {
                        has_default_binary = true;
                        break;
                    }
                }
            }
            // Lockfile gate: presence confirms, absence-with-lockfile deletes.
            // Bodies already in `blobs` — zero calls.
            for lock in ["Cargo.lock", "package-lock.json"] {
                if !has(lock) {
                    continue;
                }
                if let Some(text) = get_blob(lock)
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
            // Body already in `blobs` — zero calls.
            if has(".gitmodules")
                && let Some(text) = get_blob(".gitmodules")
            {
                for (_, url) in collect::parse_gitmodules(&text) {
                    if let Some(target) = collect::github_repo_from_url(&url)
                        && portfolio.contains(&target)
                    {
                        submodule_targets.insert(target);
                    }
                }
            }

            // Workflows: shared selector (no list_dir) + blob bodies (no REST).
            if has_ci_workflows && let Some(set) = &tree_set {
                let files: Vec<String> = select_workflow_files(set);
                for f in &files {
                    if let Some(text) = get_blob(f) {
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

            // Docs: README.md + llms.txt links to siblings. Bodies in `blobs`.
            for doc in ["README.md", "llms.txt"] {
                if !has(doc) {
                    continue;
                }
                if let Some(text) = get_blob(doc) {
                    for link in collect::scan_docs_links(&text) {
                        if portfolio.contains(&link) && link != repo.full_name {
                            docs_targets.insert(link);
                        }
                    }
                }
            }
        }

        // CI usage prefetched in Phase-1 (tree-gated, 0 calls when no workflows).
        let ci_usage_30d = work.ci_usage.clone();

        // Languages folded into velocity GraphQL — zero extra calls.
        let languages = velocity.languages.clone();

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
            // Dual-licensed when both LICENSE-MIT and
            // LICENSE-APACHE ride the tree (see license_expression).
            license: crate::graph::license_expression(repo.license.as_deref(), &license_files),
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
    fn release_doc_download_url_matches_install_md_case_insensitively() {
        use crate::graph::ReleaseAsset;
        let asset = |name: &str, size: u64, url: Option<&str>| ReleaseAsset {
            name: name.to_string(),
            size,
            content_type: None,
            download_url: url.map(str::to_string),
            download_count: 0,
            product: None,
            platform: None,
        };
        let url = "https://github.com/o/r/releases/download/v1/INSTALL.md";
        // Exact conventional name lands, among other assets.
        let assets = vec![
            asset(
                "r.tar.gz",
                10,
                Some("https://github.com/o/r/releases/download/v1/r.tar.gz"),
            ),
            asset("INSTALL.md", 10, Some(url)),
        ];
        assert_eq!(
            release_doc_download_url(&assets, crate::github::INSTALL_MD_ASSET),
            Some(url)
        );
        // Lower-case producer spelling lands too ("any INSTALL.md").
        let assets = vec![asset("install.md", 10, Some(url))];
        assert_eq!(
            release_doc_download_url(&assets, crate::github::INSTALL_MD_ASSET),
            Some(url)
        );
        // Absent, empty, oversize, and URL-less assets cost 0 calls.
        let assets = vec![asset("upstream-release-notes.md", 10, Some(url))];
        assert_eq!(
            release_doc_download_url(&assets, crate::github::INSTALL_MD_ASSET),
            None
        );
        for assets in [
            vec![asset("INSTALL.md", 0, Some(url))],
            vec![asset(
                "INSTALL.md",
                crate::github::RELEASE_ASSET_TEXT_MAX_BYTES + 1,
                Some(url),
            )],
            vec![asset("INSTALL.md", 10, None)],
        ] {
            assert_eq!(
                release_doc_download_url(&assets, crate::github::INSTALL_MD_ASSET),
                None
            );
        }
        // The upstream-notes selector rides the same rule.
        let assets = vec![asset(
            crate::github::UPSTREAM_RELEASE_NOTES_ASSET,
            10,
            Some(url),
        )];
        assert_eq!(
            release_doc_download_url(&assets, crate::github::UPSTREAM_RELEASE_NOTES_ASSET),
            Some(url)
        );
    }

    #[test]
    fn splice_installers_json_splices_upstream_golden_verbatim() {
        // Golden string verbatim from the generator's pinned
        // multi-package render test (`installers_json_pinned_
        // multi_package_renders_exactly`, rust-oxdock PR #434);
        // only the generator-version placeholder is substituted
        // with the PR branch's version word.
        let pinned = r#"{
          "schema": 1,
          "product": "oxdock",
          "variant": "oxdock",
          "version": "9.9.9-t",
          "tag": "v9.9.9-t",
          "generator": {
            "name": "OxDock",
            "version": "0.56.0-debug"
          },
          "products": [
            "oxdock",
            "oxdock-render"
          ],
          "installers": [
            {
              "file": "install.sh",
              "platforms": [
                "x86_64-unknown-linux-musl",
                "aarch64-unknown-linux-musl",
                "aarch64-apple-darwin",
                "x86_64-apple-darwin"
              ],
              "url": "https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.sh",
              "latest_url": "https://github.com/jzombie/rust-oxdock/releases/latest/download/install.sh"
            },
            {
              "file": "install.ps1",
              "platforms": [
                "x86_64-pc-windows-msvc",
                "aarch64-pc-windows-msvc"
              ],
              "url": "https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.ps1",
              "latest_url": "https://github.com/jzombie/rust-oxdock/releases/latest/download/install.ps1"
            },
            {
              "file": "install.oxfile",
              "platforms": [
                "x86_64-unknown-linux-musl",
                "aarch64-unknown-linux-musl",
                "aarch64-apple-darwin",
                "x86_64-apple-darwin",
                "x86_64-pc-windows-msvc",
                "aarch64-pc-windows-msvc"
              ],
              "url": "https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.oxfile",
              "latest_url": "https://github.com/jzombie/rust-oxdock/releases/latest/download/install.oxfile"
            }
          ],
          "commands": [
            {
              "product": "oxdock",
              "family": "unix",
              "platforms": [
                "x86_64-unknown-linux-musl",
                "aarch64-unknown-linux-musl",
                "aarch64-apple-darwin",
                "x86_64-apple-darwin"
              ],
              "shell": "curl -fsSL https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.sh | bash",
              "latest_shell": "curl -fsSL https://github.com/jzombie/rust-oxdock/releases/latest/download/install.sh | bash"
            },
            {
              "product": "oxdock",
              "family": "windows",
              "platforms": [
                "x86_64-pc-windows-msvc",
                "aarch64-pc-windows-msvc"
              ],
              "powershell": "powershell -c \"(irm https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.ps1) | iex\"",
              "latest_powershell": "powershell -c \"(irm https://github.com/jzombie/rust-oxdock/releases/latest/download/install.ps1) | iex\""
            },
            {
              "product": "oxdock-render",
              "family": "unix",
              "platforms": [
                "x86_64-unknown-linux-musl",
                "aarch64-unknown-linux-musl",
                "aarch64-apple-darwin",
                "x86_64-apple-darwin"
              ],
              "shell": "(export OXDOCK_PRODUCT=oxdock-render; curl -fsSL https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.sh | bash)",
              "latest_shell": "(export OXDOCK_PRODUCT=oxdock-render; curl -fsSL https://github.com/jzombie/rust-oxdock/releases/latest/download/install.sh | bash)"
            },
            {
              "product": "oxdock-render",
              "family": "windows",
              "platforms": [
                "x86_64-pc-windows-msvc",
                "aarch64-pc-windows-msvc"
              ],
              "powershell": "powershell -c \"Set-Item Env:OXDOCK_PRODUCT oxdock-render; (irm https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.ps1) | iex\"",
              "latest_powershell": "powershell -c \"Set-Item Env:OXDOCK_PRODUCT oxdock-render; (irm https://github.com/jzombie/rust-oxdock/releases/latest/download/install.ps1) | iex\""
            }
          ],
          "instructions": "INSTALL.md",
          "checksums": "SHA256SUMS"
        }"#;
        let idx = splice_installers_json(pinned).expect("golden index splices");
        fn str_of(v: &serde_json::Value) -> &str {
            v.as_str().unwrap_or_default()
        }
        assert_eq!(idx["schema"], serde_json::json!(1));
        assert_eq!(str_of(&idx["product"]), "oxdock");
        assert_eq!(str_of(&idx["variant"]), "oxdock");
        assert_eq!(str_of(&idx["version"]), "9.9.9-t");
        assert_eq!(str_of(&idx["tag"]), "v9.9.9-t");
        assert_eq!(str_of(&idx["generator"]["name"]), "OxDock");
        assert_eq!(str_of(&idx["generator"]["version"]), "0.56.0-debug");
        assert_eq!(
            idx["products"],
            serde_json::json!(["oxdock", "oxdock-render"])
        );
        let installers = idx["installers"].as_array().expect("installers array");
        let files: Vec<&str> = installers.iter().map(|i| str_of(&i["file"])).collect();
        assert_eq!(files, ["install.sh", "install.ps1", "install.oxfile"]);
        assert_eq!(
            str_of(&installers[0]["url"]),
            "https://github.com/jzombie/rust-oxdock/releases/download/v9.9.9-t/install.sh"
        );
        assert_eq!(
            str_of(&installers[0]["latest_url"]),
            "https://github.com/jzombie/rust-oxdock/releases/latest/download/install.sh"
        );
        assert_eq!(installers[1]["platforms"].as_array().unwrap().len(), 2);
        assert_eq!(installers[2]["platforms"].as_array().unwrap().len(), 6);
        let commands = idx["commands"].as_array().expect("commands array");
        assert_eq!(commands.len(), 4);
        assert_eq!(str_of(&commands[0]["product"]), "oxdock");
        assert_eq!(str_of(&commands[0]["family"]), "unix");
        assert_eq!(commands[0]["platforms"].as_array().unwrap().len(), 4);
        assert!(str_of(&commands[0]["shell"]).contains("/v9.9.9-t/install.sh"));
        assert!(str_of(&commands[0]["latest_shell"]).contains("/latest/download/install.sh"));
        assert_eq!(str_of(&commands[1]["product"]), "oxdock");
        assert_eq!(str_of(&commands[1]["family"]), "windows");
        assert!(str_of(&commands[1]["powershell"]).contains("/v9.9.9-t/install.ps1"));
        assert!(str_of(&commands[1]["latest_powershell"]).contains("/latest/download/install.ps1"));
        assert_eq!(str_of(&commands[2]["product"]), "oxdock-render");
        assert!(str_of(&commands[2]["shell"]).contains("OXDOCK_PRODUCT=oxdock-render"));
        assert_eq!(str_of(&commands[3]["product"]), "oxdock-render");
        assert!(str_of(&commands[3]["powershell"]).contains("Env:OXDOCK_PRODUCT oxdock-render"));
        assert_eq!(str_of(&idx["instructions"]), "INSTALL.md");
        assert_eq!(str_of(&idx["checksums"]), "SHA256SUMS");
        // Splice round-trips losslessly as a value: serializing the
        // spliced object and splicing again yields the same value
        // (object key order is not part of the splice contract).
        let rendered = serde_json::to_string_pretty(&idx).unwrap();
        assert_eq!(splice_installers_json(&rendered), Some(idx.clone()));
        // Unpinned generation carries explicit nulls, spliced as-is.
        let unpinned = pinned.replace("\"version\": \"9.9.9-t\"", "\"version\": null");
        let unpinned = unpinned.replace("\"tag\": \"v9.9.9-t\"", "\"tag\": null");
        let idx = splice_installers_json(&unpinned).expect("unpinned index splices");
        assert!(idx["version"].is_null());
        assert!(idx["tag"].is_null());
        // No local schema gate: a future producer schema splices
        // through untouched — that is the point of not modeling it.
        let future = pinned.replace("\"schema\": 1", "\"schema\": 2");
        let idx = splice_installers_json(&future).expect("future schema splices");
        assert_eq!(idx["schema"], serde_json::json!(2));
        // Garbage and non-object bodies fail open to None.
        assert_eq!(splice_installers_json("not json"), None);
        assert_eq!(splice_installers_json("[1, 2]"), None);
        assert_eq!(splice_installers_json("\"text\""), None);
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
