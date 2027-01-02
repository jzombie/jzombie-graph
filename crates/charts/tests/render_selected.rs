//! End-to-end: fixture JSON in, selected-work fragment out, snapshot pinned.
//!
//! The list ranks by `selected_score`, not by stars: a repo the portfolio
//! depends on leads even with none of its own, a popular repo nobody
//! imports sits below it, and focus scores (which have their own chart)
//! change nothing. The profile README repo is never selected work.

use jzombie_graph::graph::{BranchHeat, Edge, EdgeKind, Graph, Layer, Node, RecentIssue, RecentPr};

fn branch(name: &str, default: bool, c1: u32, c5: u32, c15: u32, c30: u32) -> BranchHeat {
    BranchHeat {
        branch: name.into(),
        is_default: default,
        commits_1d: c1,
        commits_5d: c5,
        commits_15d: c15,
        commits_30d: c30,
    }
}

/// Contrast of a `#RRGGBB` fill against the black pill (`#000`).
/// Mirrors the badge logic so the test pins readability, not bytes.
fn contrast_on_black(hex: &str) -> f64 {
    let h = hex.strip_prefix('#').unwrap_or(hex);
    let h = if h.len() == 3 {
        h.chars().map(|c| format!("{c}{c}")).collect::<String>()
    } else {
        h.to_string()
    };
    let chan = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64;
    let lin = |c: f64| {
        let s = c / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * lin(chan(0)) + 0.7152 * lin(chan(2)) + 0.0722 * lin(chan(4));
    (lum + 0.05) / 0.05
}

#[allow(clippy::too_many_arguments)]
fn node(
    name: &str,
    desc: Option<&str>,
    lang: Option<&str>,
    stars: u32,
    forks: u32,
    focus: Option<f32>,
    c30: u32,
) -> Node {
    Node {
        id: format!("me/{name}"),
        owner: "me".into(),
        name: name.into(),
        fork: false,
        private: false,
        upstream: None,
        ahead_by: None,
        pushed_at: None,
        description: desc.map(|d| d.into()),
        topics: vec![],
        language: lang.map(|l| l.into()),
        languages: Default::default(),
        language_search_urls: Default::default(),
        homepage: None,
        stars,
        forks_count: forks,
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
        commits_30d: c30,
        issues_open_1d: 0,
        issues_open_5d: 0,
        issues_open_15d: 0,
        issues_open_30d: 0,
        issues_closed_1d: 0,
        issues_closed_5d: 0,
        issues_closed_15d: 0,
        issues_closed_30d: 0,
        issue_heat: None,
        issue_comments_1d: 0,
        issue_comments_5d: 0,
        issue_comments_15d: 0,
        issue_comments_30d: 0,
        issue_labels: Default::default(),
        recent_issues: vec![],
        commit_heat: None,
        focus,
        last_commit_at: None,
        branch_heat: vec![branch("main", true, 0, 0, 0, c30)],
        recent_prs: vec![],
        visible: true,
        visible_reason: None,
        layer: std::collections::BTreeSet::from([Layer::Isolated]),
        has_default_binary: false,
        releases_total: 0,
        recent_releases: vec![],
        ci_usage_30d: Default::default(),
        issue_label_colors: Default::default(),
    }
}

/// Eleven repos, identical 30d activity so only reuse, pull, and forks can
/// move the order. `r0` has no stars at all but three portfolio dependents;
/// `r1` is the most-starred repo and still lands third, behind `r2` on
/// forks. Focus runs backwards from the result to prove it is ignored.
fn eleven() -> Vec<Node> {
    let descs = [
        "Depended-on core that three other repos import",
        "Most popular repo nobody here imports",
        "Popular and forked",
        "Steady earner",
        "Forked more than it stars",
        "Mid-pack",
        "Quiet follower",
        "Small and depended upon",
        "Barely there",
        "Tail one",
        "Tail two",
    ];
    let stats = [
        (0u32, 0u32, -99.0f32),
        (30, 0, 99.0),
        (25, 3, 50.0),
        (20, 1, 5.0),
        (15, 4, 4.0),
        (10, 2, 3.0),
        (8, 1, 2.0),
        (9, 0, 1.0),
        (7, 0, 0.0),
        (2, 0, -5.0),
        (1, 0, -9.0),
    ];
    let langs = [
        Some("Rust"),
        Some("Rust"),
        Some("Rust"),
        Some("Rust"),
        Some("Rust"),
        None,
        Some("Go"),
        Some("Rust"),
        Some("Python"),
        Some("Rust"),
        Some("Rust"),
    ];
    let mut nodes = vec![];
    for (i, name) in [
        "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10",
    ]
    .iter()
    .enumerate()
    {
        let (stars, forks, focus) = stats[i];
        nodes.push(node(
            name,
            Some(descs[i]),
            langs[i],
            stars,
            forks,
            Some(focus),
            5,
        ));
    }
    // Identity data rides the graph too: `r0` carries six topics plus a
    // homepage, `r1` topics only, `r2` neither — so the cap branch (first
    // four links plus a `+N more` count), the link branch, and the
    // dropped-line branch are all covered.
    nodes[0].topics = vec![
        "core".into(),
        "zero-copy".into(),
        "storage".into(),
        "engine".into(),
        "mmap".into(),
        "simd".into(),
    ];
    nodes[0].homepage = Some("https://crates.io/crates/r0".into());
    nodes[1].topics = vec!["popular".into()];
    // `r0` gets the full fact set so every line the renderer can emit
    // is covered: classification, thread traffic, samples.
    let n0 = &mut nodes[0];
    n0.layer = std::collections::BTreeSet::from([Layer::Middleware, Layer::Application]);
    n0.license = Some("Apache-2.0".into());
    n0.size_kb = 6334;
    n0.open_issues = 69;
    n0.has_readme = true;
    n0.has_license_file = true;
    n0.has_agents_md = true;
    n0.last_commit_at = Some("2026-11-15T01:34:48Z".parse().expect("fixed time"));
    n0.branch_heat.push(branch("feat/ui", false, 1, 2, 3, 4));
    n0.issues_open_30d = 6;
    n0.issues_closed_30d = 5;
    n0.issue_comments_30d = 9;
    n0.issue_heat = Some(1.4);
    n0.issue_labels = std::collections::BTreeMap::from([
        ("bug".to_string(), 4u32),
        ("enhancement".to_string(), 5u32),
    ]);
    // `enhancement` carries GitHub's own green; `bug` has none, so
    // the renderer falls back to grey.
    n0.issue_label_colors =
        std::collections::BTreeMap::from([("enhancement".to_string(), "0e8a16".to_string())]);
    n0.recent_prs = vec![
        RecentPr {
            title: "fix: Cut UI lag from mouse bursts".into(),
            branch: "fix/ui".into(),
            base: "main".into(),
            state: "MERGED".into(),
        },
        RecentPr {
            title: "Bump deps".into(),
            branch: "deps".into(),
            base: "main".into(),
            state: "OPEN".into(),
        },
        RecentPr {
            title: "draft - external script imports".into(),
            branch: "draft".into(),
            base: "main".into(),
            state: "CLOSED".into(),
        },
    ];
    n0.recent_issues = vec![
        RecentIssue {
            number: 131,
            title: "100-line app ergonomics".into(),
            state: "OPEN".into(),
            status: None,
            status_category: None,
            labels: vec!["enhancement".into()],
            comments: 1,
        },
        RecentIssue {
            number: 87,
            title: "MCP server for agents".into(),
            state: "OPEN".into(),
            status: None,
            status_category: None,
            labels: vec!["enhancement".into(), "needs research".into()],
            comments: 9,
        },
    ];
    // A diverged fork: still an importer (its edge counts toward
    // `r0`'s reuse), but never a listed row — the slot goes to the
    // next original repo.
    nodes[6].fork = true;
    nodes[6].upstream = Some("other/Quiet".into());
    nodes[6].ahead_by = Some(12);
    // Secondary-language coverage: `r0` speaks Makefile as a breakdown
    // secondary (never any node's primary in this fixture), `r8` speaks
    // Go Template the same way. Both pills must ride code search with
    // working links — repo search would be empty for them.
    nodes[0].languages = std::collections::BTreeMap::from([
        ("Rust".to_string(), 700u64),
        ("Makefile".to_string(), 100u64),
    ]);
    nodes[8].languages = std::collections::BTreeMap::from([
        ("Python".to_string(), 500u64),
        ("Go Template".to_string(), 200u64),
    ]);
    nodes
}

/// Dependence edges into `r0` (three importers) and into `r7` (one).
fn edges() -> Vec<Edge> {
    let edge = |s: &str, t: &str| Edge {
        source: format!("me/{s}"),
        target: format!("me/{t}"),
        kind: EdgeKind::Manifest,
        declaring_branches: vec!["main".into()],
        recency: None,
        version: None,
    };
    vec![
        edge("r1", "r0"),
        edge("r2", "r0"),
        edge("r6", "r0"),
        edge("r5", "r7"),
    ]
}

#[test]
fn selected_fragment_ranks_by_score_not_stars() {
    let mut graph = Graph::new(eleven(), edges());
    // Pin the sweep timestamp so the snapshot stays deterministic even
    // though this fragment carries no cache-bust token.
    graph.generated_at = "2026-11-14T23:03:00Z".parse().expect("fixed time");
    let g = jzombie_graph::output::render_json(&graph).unwrap();
    let md = charts::render_selected_md(&g).unwrap();

    assert!(md.starts_with("## Selected work"), "heading first");
    assert!(
        md.contains("ranking of signal, not a tally of volume"),
        "the prose states the measure"
    );
    // `r0` leads on three dependents despite zero stars; `r2` outranks
    // the more-starred `r1` on forks; focus never enters the order.
    let pos = |needle: &str| {
        md.find(needle)
            .unwrap_or_else(|| panic!("missing {needle}"))
    };
    let r0 = pos("me/r0");
    let r2 = pos("me/r2");
    let r1 = pos("me/r1");
    assert!(r0 < r2 && r2 < r1, "score order, not star order");
    // Forks never list, even diverged ones: `r6` still imports `r0`
    // (its edge counts), but the slot goes to the next original repo.
    // Eleven nodes minus one fork leaves ten eligible, so only the
    // last tail drops.
    assert!(!md.contains("me/r6"), "forks never list");
    assert!(!md.contains("fork of"), "no fork annotation");
    assert!(md.contains("me/r9"), "freed slot goes to the next original");
    assert!(!md.contains("me/r10"), "cut tail");
    // Floated list: one bullet per row, radar pinned right at its
    // configured width at any viewport. A markdown table lets the text
    // column steal width on narrow screens and the image shrinks to
    // illegibility on mobile.
    assert!(md.contains("- **["), "bulleted rows");
    assert!(md.contains("align=\"right\""), "radar floated on every row");
    // Dependents ride as text, zeros included — nothing is suppressed
    // for looking empty.
    assert!(
        md.contains("reuse: 3 in-graph dependents"),
        "fan-in spelled out"
    );
    assert!(
        md.contains("reuse: 0 in-graph dependents"),
        "zeros still print"
    );
    assert!(md.contains("· 1 in-graph dependency"), "singular fan-out");
    // The heat badge is the committed indicator file, sized and centered
    // on the text — `align` is the only vertical alignment GitHub keeps.
    assert!(
        md.contains("dashboard/indicators/"),
        "badge rides the shared indicator family"
    );
    assert!(
        md.contains("width=\"24\" align=\"absmiddle\""),
        "badge sized and truly centered (`middle` measures 4px low):\n{md}"
    );
    // Classification line: positional tags, identity, size, focus.
    // Recency and branch count stay out — the proof line's 30d
    // commits already carry what's live.
    assert!(
        md.contains(
            "layer: `middleware · application` · Rust · Apache-2.0 · size: 6.2 MB | focus: -99.00 (#11/11)"
        ),
        "identity then ranked focus:\n{md}"
    );
    assert!(!md.contains("last commit:"), "recency stays out");
    assert!(!md.contains("branches:"), "branch count stays out");
    // No fixture node carries llms.txt, so no row prints a docs
    // segment at all.
    assert!(!md.contains("docs:"), "docs audit stays out:\n{md}");
    // Proof line: backlog closes its own group now — reuse rides
    // branched under the classification line above.
    assert!(
        md.contains("69 open issues</sub>"),
        "proof line ends at backlog"
    );
    assert!(
        md.contains("\u{2514} reuse: 3 in-graph dependents \u{b7} 0 in-graph dependencies</sub>"),
        "reuse branched under layer"
    );
    assert!(
        md.contains("<sub>[crates.io/crates/r0](https://crates.io/crates/r0)</sub>"),
        "homepage leads discovery, display trimmed"
    );
    assert!(
        !md.contains("[https://crates.io/crates/r0](https://crates.io/crates/r0)"),
        "no scheme in the display text:\n{md}"
    );
    // Thread traffic: lifetime states and the 30d window ride on
    // separate lines, counts only, never titles. Titles were cut
    // (signal destruction at portfolio scale).
    assert!(
        md.contains("issues/30d: 6 opened · 5 closed · 9 comments"),
        "issue window"
    );
    assert!(
        md.contains("issue heat: 1.40 (#1/1)"),
        "gauge on the window line"
    );
    assert!(
        md.contains("labels: [enhancement ×5](https://github.com/me/r0/labels/enhancement) · [bug ×4](https://github.com/me/r0/labels/bug)"),
        "census as capped text links:\n{md}"
    );
    assert!(
        !md.contains("img.shields.io"),
        "no shields in selected rows"
    );
    assert!(
        md.contains("PRs (3): 1 merged · 1 open · 1 closed"),
        "PR counts only"
    );
    assert!(md.contains("issues (2): 2 open · 0 closed"), "issue states");
    assert!(!md.contains("Cut UI lag"), "PR titles purged");
    assert!(
        !md.contains("100-line app ergonomics"),
        "issue titles purged"
    );
    assert!(!md.contains("#131"), "no issue-number samples");
    // Topics render as user-scoped search links, capped at four — the
    // rest collapse to a count instead of burying the metrics.
    assert!(
        md.contains(
            "[#core](https://github.com/search?q=user%3Ame+topic%3Acore&type=repositories)"
        ),
        "topic linked to a user-scoped search"
    );
    assert!(md.contains("+2 more"), "topics cap at four");
    // Bottom-of-row language pills: same hex the top-languages strip
    // uses, 1px rounded border baked into the SVG (GitHub strips
    // `style`), linked to the user-scoped language search — the common
    // place showing every repo under that language. Pill only, no label.
    assert!(
        md.contains("<sub><a href=\"https://github.com/search?q=user%3Ame+language%3ARust&type=repositories\"><img src=\"dashboard/indicators/lang-rust.svg\""),
        "Rust pill links to the language search:\n{md}"
    );
    // Never-primary secondaries ride code search (repo search would be
    // empty): Makefile unquoted, Go Template quoted. The links come
    // from the stored per-node graph links, not rebuilt heuristics.
    assert!(
        md.contains("<a href=\"https://github.com/search?q=user%3Ame+language%3AMakefile&type=code\"><img src=\"dashboard/indicators/lang-makefile.svg\""),
        "Makefile pill rides code search:\n{md}"
    );
    assert!(
        md.contains("<a href=\"https://github.com/search?q=user%3Ame+language%3A%22Go%20Template%22&type=code\"><img src=\"dashboard/indicators/lang-go-template.svg\""),
        "Go Template pill quoted on code search:\n{md}"
    );
    assert!(
        md.contains("height=\"20\" align=\"absmiddle\" alt=\"Rust language\""),
        "pill sized and centered like the heat badge:\n{md}"
    );
    // `r5` reports no language: no pill, no `Unknown` slot — same rule
    // as the strip.
    let r5_item = &md[pos("me/r5")..pos("me/r8")];
    assert!(!r5_item.contains("lang-"), "no pill without a language");
    assert!(!md.contains("Unknown"), "unknown languages stay out");
    // Encoding: `C++`/`C#` keep their symbols, spaced names ride quoted.
    assert_eq!(
        charts::language_search_url("me", "C++"),
        "https://github.com/search?q=user%3Ame+language%3AC%2B%2B&type=repositories"
    );
    assert_eq!(
        charts::language_search_url("me", "Vim script"),
        "https://github.com/search?q=user%3Ame+language%3A%22Vim%20script%22&type=repositories"
    );
    // Code search carries the same encoding with `type=code`: the
    // working link for never-primary languages.
    assert_eq!(
        charts::language_code_search_url("me", "Makefile"),
        "https://github.com/search?q=user%3Ame+language%3AMakefile&type=code"
    );
    assert_eq!(
        charts::language_code_search_url("me", "Go Template"),
        "https://github.com/search?q=user%3Ame+language%3A%22Go%20Template%22&type=code"
    );
    // The badge itself: 1px stroke in the strip color, rounded.
    let badge = charts::render_language_badge_svg("Rust");
    assert!(
        badge.contains("stroke=\"#dea584\""),
        "strip color:\n{badge}"
    );
    assert!(badge.contains("stroke-width=\"1\""), "1px border:\n{badge}");
    assert!(badge.contains("rx=\"6\""), "rounded:\n{badge}");
    // Readable text: light stops keep the exact hex, dark stops lighten
    // to 7:1 against the black pill while the border stays exact.
    assert!(
        badge.contains("fill=\"#dea584\">Rust</text>"),
        "light text exact:\n{badge}"
    );
    let docker = charts::render_language_badge_svg("Dockerfile");
    assert!(
        docker.contains("stroke=\"#384d54\""),
        "dark border exact:\n{docker}"
    );
    assert!(
        !docker.contains("fill=\"#384d54\">Dockerfile</text>"),
        "dark text lightened:\n{docker}"
    );
    // Every badge in the current portfolio must clear 7:1 — the old
    // 4.5:1 floor still read dim at 11px, and the `#333` fallback never
    // lightened at all (short hex). Same set the proof writes.
    for lang in [
        "Rust",
        "Python",
        "Shell",
        "Dockerfile",
        "Makefile",
        "Go Template",
        "Batchfile",
        "PowerShell",
        "Perl",
        "C#",
        "CSS",
    ] {
        let svg = charts::render_language_badge_svg(lang);
        let fill = svg
            .split("fill=\"")
            .nth(2)
            .and_then(|s| s.split('"').next())
            .unwrap_or("?");
        assert!(
            contrast_on_black(fill) >= 7.0,
            "{lang} text {fill} below 7:1:\n{svg}"
        );
    }
    // The whole head line is bold — name and description read as one
    // title — and every row ends with a clearing break that contains
    // its floated radar (a short row would otherwise spill its float
    // into the next bullet and jog that radar left).
    assert!(
        md.contains("**[r0](https://github.com/me/r0): "),
        "head line opens bold"
    );
    assert!(
        md.contains("</sub><br clear=\"both\">"),
        "row ends with a clearing break"
    );
    // Horizontal rules separate rows — one per gap, none dangling after
    // the last row. The rule lives inside the bullet (a column-0 `---`
    // would split the `<ul>` in two).
    let n_rows = md.matches("- **[").count();
    assert_eq!(
        md.matches("<hr>").count(),
        n_rows - 1,
        "a rule between every row"
    );
    // `r2` carries neither: no topic line, no homepage in its proof.
    let r2_item = &md[pos("me/r2")..pos("me/r1")];
    assert!(!r2_item.contains("topic%3A"), "no topics, no topic line");
    assert!(!r2_item.contains("crates.io"), "no homepage, no host");
    insta::assert_snapshot!("selected_frag", md);
}

#[test]
fn selected_fragment_emits_ci_badges_per_label_set() {
    let mut nodes = eleven();
    // `r0` ran CI on two runner sets; `r1` ran none (empty map reads
    // as no CI, never `0 min`).
    nodes[0].ci_usage_30d = jzombie_graph::graph::CiUsage {
        runs_sampled: 10,
        jobs: 4,
        minutes_by_label: std::collections::BTreeMap::from([
            ("ubuntu-latest".to_string(), 12.5),
            ("ubuntu-24.04-arm".to_string(), 30.0),
            ("windows-11-arm".to_string(), 3.0),
        ]),
    };
    let g = jzombie_graph::output::render_json(&Graph::new(nodes, vec![])).unwrap();
    let md = charts::render_selected_md(&g).unwrap();
    // Collapsed text: total minutes plus every runner, most
    // expensive first, and an actions link — nothing inferred,
    // no per-runner shields.
    assert!(md.contains("CI/30d: 45.5 min"), "total minutes:\n{md}");
    assert!(
        md.contains("ubuntu-24.04-arm 30.0 min · ubuntu-latest 12.5 min · windows-11-arm 3.0 min"),
        "all runners listed, priciest first:\n{md}"
    );
    assert!(
        md.contains("[actions](https://github.com/me/r0/actions)"),
        "actions link kept:\n{md}"
    );
    assert!(
        !md.contains("img.shields.io"),
        "no shields in selected rows"
    );
    assert!(
        md.find("<sub>CI/30d:").expect("CI line") > md.find("labels:").expect("threads line"),
        "CI rides last, after the thread lines"
    );
    // One CI line on the row that ran, none on the row that didn't.
    assert_eq!(
        md.matches("<sub>CI/30d:").count(),
        1,
        "only CI rows grow a line"
    );
}

#[test]
fn selected_fragment_links_newest_release() {
    use jzombie_graph::graph::{RecentRelease, ReleaseAsset};
    let mut nodes = eleven();
    // `r0` ships: newest sampled tag linked, repo-wide total plus
    // attached file count. `r1` ships nothing — no releases line.
    nodes[0].releases_total = 37;
    nodes[0].recent_releases = vec![RecentRelease {
        tag_name: "v0.49.0-alpha".into(),
        name: None,
        description: None,
        description_sections: vec![],
        published_at: None,
        is_draft: false,
        is_prerelease: false,
        url: Some("https://github.com/me/r0/releases/tag/v0.49.0-alpha".into()),
        assets: vec![ReleaseAsset {
            name: "r0.tar.gz".into(),
            size: 100,
            content_type: None,
            download_url: None,
            download_count: 0,
            product: None,
            platform: None,
        }],
        assets_total: 14,
        upstream_release_notes: None,
        install_md: None,
        installers_json: None,
        products: vec![],
        primary_product: None,
    }];
    let g = jzombie_graph::output::render_json(&Graph::new(nodes, vec![])).unwrap();
    let md = charts::render_selected_md(&g).unwrap();
    assert!(
        md.contains("[releases (37)](https://github.com/me/r0/releases): [v0.49.0-alpha](https://github.com/me/r0/releases/tag/v0.49.0-alpha) · 14 files"),
        "newest tag linked with total, index, and file count:\n{md}"
    );
    assert_eq!(
        md.matches("releases (").count(),
        1,
        "only shipping rows grow a line"
    );
    assert!(
        md.find("[releases (37)]").expect("releases line")
            < md.find("crates.io/crates/r0").expect("homepage discovery"),
        "releases line rides directly under the head, above discovery"
    );
}

#[test]
fn selected_fragment_links_each_release_series() {
    use jzombie_graph::graph::{RecentRelease, ReleaseAsset};
    let mut nodes = eleven();
    // Multi-line shipper: qemu vs drivers vs wimlib interleave by
    // date, so the newest-three-tags view would hide wimlib. One link
    // per title series instead, no file count (it can't attribute
    // across product lines).
    let release = |tag: &str| RecentRelease {
        tag_name: tag.into(),
        name: None,
        description: None,
        description_sections: vec![],
        published_at: None,
        is_draft: false,
        is_prerelease: false,
        url: Some(format!("https://github.com/me/r0/releases/tag/{tag}")),
        assets: vec![ReleaseAsset {
            name: "x".into(),
            size: 1,
            content_type: None,
            download_url: None,
            download_count: 0,
            product: None,
            platform: None,
        }],
        assets_total: 11,
        upstream_release_notes: None,
        install_md: None,
        installers_json: None,
        products: vec![],
        primary_product: None,
    };
    nodes[0].releases_total = 27;
    nodes[0].recent_releases = vec![
        release("qemu-v11.1.4"),
        release("drivers-20261207"),
        release("qemu-v11.1.3-70"),
        release("wimlib-v1.14.5-54"),
    ];
    let g = jzombie_graph::output::render_json(&Graph::new(nodes, vec![])).unwrap();
    let md = charts::render_selected_md(&g).unwrap();
    assert!(
        md.contains("[releases (27)](https://github.com/me/r0/releases): [qemu-v11.1.4](https://github.com/me/r0/releases/tag/qemu-v11.1.4) · [drivers-20261207](https://github.com/me/r0/releases/tag/drivers-20261207) · [wimlib-v1.14.5-54](https://github.com/me/r0/releases/tag/wimlib-v1.14.5-54)"),
        "newest tag per series plus index link, sample order:\n{md}"
    );
    assert!(
        !md.contains("11 files"),
        "no file count across product lines:\n{md}"
    );
}

#[test]
fn selected_fragment_orders_pills_by_breakdown_bytes() {
    let mut nodes = eleven();
    // `r0` speaks two languages: Rust hottest, Python second. Pills ride
    // hottest first, each linked to its own language search.
    nodes[0].languages = std::collections::BTreeMap::from([
        ("Python".to_string(), 300u64),
        ("Rust".to_string(), 700u64),
    ]);
    // `r1` has no breakdown: falls back to its primary alone, exactly
    // as pre-v13 graphs render.
    let g = jzombie_graph::output::render_json(&Graph::new(nodes, edges())).unwrap();
    let md = charts::render_selected_md(&g).unwrap();
    let r0_item = &md[md.find("me/r0").expect("r0")..md.find("me/r7").expect("r7")];
    let rust = r0_item
        .find("lang-rust.svg")
        .expect("Rust pill:\n{r0_item}");
    let python = r0_item
        .find("lang-python.svg")
        .expect("Python pill:\n{r0_item}");
    assert!(rust < python, "hottest first:\n{r0_item}");
    assert!(
        r0_item.contains("language%3APython"),
        "each pill links to its own search:\n{r0_item}"
    );
    // Fallback row still renders exactly one pill.
    let r1_item = &md[md.find("me/r1").expect("r1")..md.find("me/r4").expect("r4")];
    assert_eq!(
        r1_item.matches("lang-").count(),
        1,
        "empty breakdown falls back to the primary:\n{r1_item}"
    );
}

#[test]
fn selected_fragment_skips_the_profile_readme_repo() {
    let mut nodes = eleven();
    // A profile README (`owner` == `name`) with the loudest stats in the
    // graph: documentation index, never selected work.
    let mut profile = node(
        "profile",
        Some("Portfolio index"),
        None,
        100,
        100,
        Some(9.0),
        100,
    );
    profile.id = "sel/sel".into();
    profile.owner = "sel".into();
    profile.name = "sel".into();
    nodes.push(profile);
    let g = jzombie_graph::output::render_json(&Graph::new(nodes, vec![])).unwrap();
    let md = charts::render_selected_md(&g).unwrap();
    assert!(!md.contains("sel/sel"), "profile repo excluded");
    assert!(!md.contains("Portfolio index"), "its description stays out");
}

#[test]
fn selected_empty_when_no_commits() {
    let nodes = vec![node("quiet", None, None, 0, 0, None, 0)];
    let g = jzombie_graph::output::render_json(&Graph::new(nodes, vec![])).unwrap();
    let md = charts::render_selected_md(&g).unwrap();
    assert!(md.contains("No commits in trailing 30d"));
    insta::assert_snapshot!("selected_empty", md);
}
