//! End-to-end: fixture graph in, releases cards + fragment out.
//!
//! The fixture names are invented (`alpha-tool`, `gamma-app`,
//! `temp-junk`) on purpose: selection, ranking, legs, accents and
//! blurbs must all derive from the graph, so a renderer secretly
//! carrying a real repo list fails here.

use jzombie_graph::graph::{Edge, EdgeKind, Graph, Layer, Node, RecentRelease, ReleaseAsset};

#[allow(clippy::too_many_arguments)]
fn node(name: &str) -> Node {
    Node {
        id: format!("me/{name}"),
        owner: "me".into(),
        name: name.into(),
        fork: false,
        private: false,
        upstream: None,
        ahead_by: None,
        pushed_at: None,
        description: Some(format!("{name} does a useful thing with systems.")),
        topics: vec![],
        language: Some("Rust".into()),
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
        has_readme: true,
        has_llms_txt: false,
        has_agents_md: false,
        has_license_file: false,
        commits_1d: 0,
        commits_5d: 0,
        commits_15d: 0,
        commits_30d: 5,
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
        issue_label_colors: Default::default(),
        recent_issues: vec![],
        commit_heat: None,
        focus: None,
        last_commit_at: None,
        branch_heat: vec![],
        recent_prs: vec![],
        visible: true,
        visible_reason: None,
        layer: std::collections::BTreeSet::from([Layer::Application]),
        has_default_binary: true,
        releases_total: 0,
        recent_releases: vec![],
        ci_usage_30d: Default::default(),
    }
}

fn asset(repo: &str, name: &str) -> ReleaseAsset {
    ReleaseAsset {
        name: name.into(),
        size: 1,
        content_type: None,
        download_url: Some(format!("https://downloads.example/{repo}/{name}")),
        download_count: 0,
        product: None,
        platform: None,
    }
}

fn release(repo: &str, tag: &str, names: &[&str]) -> RecentRelease {
    RecentRelease {
        tag_name: tag.into(),
        name: None,
        description: None,
        description_sections: vec![],
        published_at: Some("2026-12-01T00:00:00Z".parse().expect("fixed time")),
        is_draft: false,
        is_prerelease: false,
        url: Some(format!("https://example.invalid/{repo}/releases/{tag}")),
        assets: names.iter().map(|n| asset(repo, n)).collect(),
        assets_total: names.len() as u32,
        upstream_release_notes: None,
        install_md: None,
        installers_json: None,
        products: vec![],
        primary_product: None,
    }
}

fn fixture() -> String {
    // alpha-tool: fan-in 1 (beta -> alpha), 7 stars, full legs.
    let mut alpha = node("alpha-tool");
    alpha.stars = 7;
    alpha.license = Some("Apache-2.0".into());
    alpha.releases_total = 5;
    let mut alpha_rel = release(
        "alpha-tool",
        "v1.2.0",
        &[
            "alpha-tool-x86_64-unknown-linux-musl.tar.gz",
            "alpha-tool-aarch64-unknown-linux-musl.tar.gz",
            "alpha-tool-aarch64-apple-darwin.tar.gz",
            "alpha-tool-x86_64-pc-windows-msvc.tar.gz",
            "alpha-tool-aarch64-pc-windows-msvc.tar.gz",
            "alpha-tool-render-x86_64-unknown-linux-musl.tar.gz",
            "SHA256SUMS",
            "install.sh",
            "installers.json",
            "INSTALL.md",
        ],
    );
    alpha_rel.installers_json = Some(serde_json::json!({
        "schema": 1,
        "product": "alpha-tool",
        "variant": "generic",
        "version": "1.2.0",
        "tag": "v1.2.0",
        "generator": {"name": "fixture", "version": "0"},
        "products": ["alpha-tool", "alpha-tool-render"],
        "installers": [],
        "instructions": "INSTALL.md",
        "checksums": "SHA256SUMS",
        "commands": [
            {
                "product": "alpha-tool",
                "family": "unix",
                "platforms": ["x86_64-unknown-linux-musl"],
                "shell": "curl -fsSL https://downloads.example/alpha/install.sh | bash",
                "latest_shell": "curl -fsSL https://downloads.example/alpha/LATEST | bash"
            },
            {
                "product": "alpha-tool",
                "family": "windows",
                "platforms": ["x86_64-pc-windows-msvc"],
                "powershell": "irm https://downloads.example/alpha/install.ps1 | iex",
                "latest_powershell": "irm https://downloads.example/alpha/LATEST.ps1 | iex"
            }
        ]
    }));
    // Downloads decide card rank: alpha's assets carry counts,
    // gamma's carry none (its 2 stars only break score ties).
    for asset in &mut alpha_rel.assets {
        asset.download_count = 100;
    }
    alpha_rel.install_md = Some(
        "## Install alpha-tool v1.2.0 (2 other binaries also available)\n\nSupported platforms: Linux (x86_64), Linux (ARM64).\n\n### Linux and macOS\n\n```sh\ncurl -fsSL https://downloads.example/alpha-tool/install.sh | bash\n```\n\n### Cargo\n\n```sh\ncargo install --locked alpha-tool@1.2.0\n```\n".into(),
    );
    alpha.recent_releases = vec![alpha_rel];

    // gamma-app: fan-in 0, 2 stars, zero downloads.
    // One leg only, no INSTALL.md, no license.
    let mut gamma = node("gamma-app");
    gamma.stars = 2;
    gamma.releases_total = 9;
    let mut gamma_rel = release(
        "gamma-app",
        "v0.3.0",
        &[
            "gamma-aarch64-unknown-linux-musl.tar.gz",
            "gamma-b-aarch64-unknown-linux-musl.tar.gz",
            "gamma-c-aarch64-unknown-linux-musl.tar.gz",
            "gamma-d-aarch64-unknown-linux-musl.tar.gz",
            "gamma-e-aarch64-unknown-linux-musl.tar.gz",
            "SHA256SUMS.txt",
        ],
    );
    gamma_rel.published_at = Some("2026-12-20T00:00:00Z".parse().expect("fixed time"));
    let gamma_extra = release(
        "gamma-app",
        "gamma-extra-v2.0",
        &["gamma-extra-aarch64-unknown-linux-musl.tar.gz"],
    );
    gamma.recent_releases = vec![gamma_rel, gamma_extra];

    // beta-lib: no releases, depended on by alpha and gamma.
    let mut beta = node("beta-lib");
    beta.homepage = Some("https://crates.io/crates/beta-lib".into());

    // solo-lib: depended on by gamma alone. One dependent is not
    // foundation breadth, even though the edge is real.
    let mut solo = node("solo-lib");
    solo.homepage = Some("https://crates.io/crates/solo-lib".into());

    // temp-junk: fixture repo with everything — must never appear.
    let mut temp = node("temp-junk");
    temp.releases_total = 99;
    temp.recent_releases = vec![release(
        "temp-junk",
        "v9.9.9",
        &["temp-x86_64-unknown-linux-musl.tar.gz", "SHA256SUMS"],
    )];

    let edge = |source: &str, target: &str| Edge {
        source: format!("me/{source}"),
        target: format!("me/{target}"),
        kind: EdgeKind::Manifest,
        declaring_branches: vec!["main".into()],
        recency: None,
        version: None,
    };
    // Fillers occupy card ranks 3-6 by stars; delta-tool (0 stars)
    // ranks 7th — past the card cap, but still carried in the
    // Latest releases list. temp-junk outranks all on releases
    // alone and must never appear anywhere.
    let mut nodes = vec![alpha, beta, solo, gamma, temp];
    for (name, stars) in [
        ("filler-one", 6),
        ("filler-two", 5),
        ("filler-three", 4),
        ("filler-four", 3),
    ] {
        let mut filler = node(name);
        filler.stars = stars;
        filler.releases_total = 1;
        filler.recent_releases = vec![release(
            name,
            "v0.1.0",
            &["filler-aarch64-unknown-linux-musl.tar.gz"],
        )];
        nodes.push(filler);
    }
    let mut delta = node("delta-tool");
    delta.releases_total = 1;
    let mut delta_rel = release(
        "delta-tool",
        "v0.1.0",
        &["delta-aarch64-unknown-linux-musl.tar.gz", "SHA256SUMS"],
    );
    delta_rel.published_at = Some("2026-12-25T00:00:00Z".parse().expect("fixed time"));
    delta.recent_releases = vec![delta_rel];
    nodes.push(delta);

    let mut g = Graph::new(
        nodes,
        vec![
            edge("beta-lib", "alpha-tool"),
            edge("alpha-tool", "beta-lib"),
            edge("gamma-app", "beta-lib"),
            edge("gamma-app", "solo-lib"),
        ],
    );
    g.generated_at = "2026-12-02T00:00:00Z".parse().expect("fixed time");
    jzombie_graph::output::render_json(&g).unwrap()
}

#[test]
fn cards_are_theme_pairs_derived_from_graph_assets() {
    let cards = charts::releases::render_releases_cards(&fixture()).unwrap();
    // Six card slots (gamma, alpha, four fillers) × dark/light.
    // delta-tool ranks 7th: carried in the list, never a card.
    // temp-junk excluded everywhere.
    assert_eq!(cards.len(), 12, "{cards:?}");
    assert!(
        !cards.iter().any(|c| c.file_name.contains("delta-tool")),
        "delta ranks past the card cap"
    );
    let alpha_dark = cards
        .iter()
        .find(|c| c.file_name.contains("alpha-tool-dark"))
        .expect("alpha dark card");
    let alpha_light = cards
        .iter()
        .find(|c| c.file_name.contains("alpha-tool-light"))
        .expect("alpha light card");
    assert!(alpha_dark.svg.contains("#161B22"), "dark surface");
    assert!(alpha_light.svg.contains("#FFFFFF"), "light surface");
    for card in [&alpha_dark, &alpha_light] {
        assert!(card.svg.contains("alpha-tool"), "name from graph");
        assert!(card.svg.contains("v1.2.0"), "tag from graph");
        assert!(card.svg.contains("5/5 platforms"), "all derived legs ship");
        assert!(card.svg.contains("Apache-2.0"), "license pill from graph");
        assert!(
            card.svg
                .contains("M8 1.6l1.9 4 4.4.5-3.2 3 .8 4.4L8 11.4l-3.9 2.1.8-4.4-3.2-3 4.4-.5z")
                && card.svg.contains(">600</text>"),
            "stars/downloads footer from graph"
        );
        assert!(!card.svg.contains("<script"), "no script in static svg");
        assert!(!card.svg.contains("foreignObject"), "no foreignObject");
        assert_eq!(
            card.svg.matches("http").count(),
            1,
            "only the xmlns namespace, no external references"
        );
        // OS logos inlined (svg-as-image cannot reference files):
        // alpha ships all three OSes.
        assert!(card.svg.contains("M12.504"), "linux mark inlined");
        assert!(card.svg.contains("M12.152"), "apple mark inlined");
        assert!(card.svg.contains("M3 3h8v8H3z"), "windows panes inlined");
    }
    let gamma = cards
        .iter()
        .find(|c| c.file_name.contains("gamma-app-dark"))
        .expect("gamma card");
    // Total legs come from the union across flagships (alpha's 5),
    // not from any declared list.
    assert!(
        gamma.svg.contains("1/5 platforms"),
        "gamma ships one leg: {}",
        gamma.svg
    );
    assert!(!gamma.svg.contains("4/5"), "no invented legs");
    assert!(
        gamma
            .svg
            .contains("M8 1.6l1.9 4 4.4.5-3.2 3 .8 4.4L8 11.4l-3.9 2.1.8-4.4-3.2-3 4.4-.5z")
            && gamma.svg.contains(">0</text>"),
        "gamma footer stats from graph"
    );
    assert!(gamma.svg.contains("M12.504"), "gamma inlines linux only");
    assert!(
        !gamma.svg.contains("M12.152"),
        "no apple mark for linux-only"
    );
    assert!(
        !gamma.svg.contains("M3 3h8v8H3z"),
        "no windows panes for linux-only"
    );
}

#[test]
fn fragment_pairs_cards_with_native_download_plane() {
    let json = fixture();
    let md = charts::releases::render_releases_md(&json).unwrap();
    // Cards: picture pairs with hashed filenames from the same sweep.
    let cards = charts::releases::render_releases_cards(&json).unwrap();
    for card in &cards {
        assert!(
            md.contains(&card.file_name),
            "fragment references {}",
            card.file_name
        );
        assert!(!card.file_name.contains('?'), "hash replaces query bust");
    }
    assert!(md.contains("<picture>"));
    assert!(md.contains("prefers-color-scheme: dark"));
    assert!(md.contains("href=\"https://example.invalid/alpha-tool/releases/v1.2.0\""));
    // Website-style release list (zenosmosis.com): repo, tag, all
    // releases and atom links; platform legs grouped by OS with a
    // logo badge per group. No link points at a release asset.
    assert!(md.contains("[v1.2.0](https://example.invalid/alpha-tool/releases/v1.2.0)"));
    assert!(md.contains(
        "<div align=\"center\"><sub>alpha-tool · <a href=\"https://github.com/me/alpha-tool/releases\">all releases</a>"
    ));
    assert!(md.contains(
        "<img src=\"dashboard/indicators/atom.svg\" width=\"14\" align=\"absmiddle\" alt=\"\"> <a href=\"https://github.com/me/alpha-tool/releases.atom\">atom</a>"
    ));
    assert!(md.contains(
        "atom</a> · <img src=\"dashboard/indicators/os-linux.svg\" width=\"14\" align=\"absmiddle\" alt=\"Linux\"> Linux x64/ARM64 · <img src=\"dashboard/indicators/os-macos.svg\" width=\"14\" align=\"absmiddle\" alt=\"macOS\"> macOS ARM64 · <img src=\"dashboard/indicators/os-windows.svg\" width=\"14\" align=\"absmiddle\" alt=\"Windows\"> Windows x64/ARM64</sub></div>"
    ));
    assert!(
        !md.contains("platforms: <img"),
        "platforms move off the tag line: {md}"
    );
    assert!(
        md.contains("os-linux.svg\" width=\"14\" align=\"absmiddle\" alt=\"Linux\"> Linux ARM64")
    );
    assert!(md.contains("2026-12-01"));
    assert!(
        !md.contains("](https://downloads.example/"),
        "no direct asset downloads are linked: {md}"
    );
    assert!(
        !md.contains("[SHA256SUMS]("),
        "checksums reached via release page"
    );
    assert!(
        !md.contains("Verify downloads"),
        "no boilerplate verify line: the guides carry no checksum text"
    );
    // Centralized also-ships: alpha's second in-release product and
    // gamma's second tag series render through the same line.
    assert!(md.contains(
        "also ships: [alpha-tool-render](https://example.invalid/alpha-tool/releases/v1.2.0) · [+ 1 more](https://github.com/me/alpha-tool/releases)"
    ));
    // Gamma has five also entries (one tag series + four products):
    // three shown, the rest collapse to a linked "+ 2 more".
    assert!(
        md.contains("· [+ 2 more](https://github.com/me/gamma-app/releases)"),
        "overflow renders linked +n more: {md}"
    );
    // The suffix is always "+ n more" — never a generated
    // "1 other binaries" style phrase (fixture heading says 2).
    assert!(
        !md.contains("1 other"),
        "no generated 1-other phrasing: {md}"
    );
    assert!(md.contains(
        "[gamma-extra-v2.0](https://example.invalid/gamma-app/releases/gamma-extra-v2.0)"
    ));
    // Card rank: alpha's score beats gamma's.
    let alpha_at = md.find("alpha-tool").expect("alpha row");
    let gamma_at = md.find("gamma-app").expect("gamma row");
    assert!(alpha_at < gamma_at, "composite score ranks the cards");
    // ...but the Latest releases list re-sorts by release date:
    // delta (Dec 25) before gamma (Dec 20) before alpha (Dec 1),
    // while the cards above keep the stars order.
    let list_at = md.find("### Latest releases").expect("list heading");
    let list = &md[list_at..];
    let delta_i = list.find("delta-tool").expect("delta in list");
    let gamma_i = list.find("gamma-app").expect("gamma in list");
    let alpha_i = list.find("alpha-tool").expect("alpha in list");
    assert!(
        delta_i < gamma_i && gamma_i < alpha_i,
        "list is date-desc: delta@{delta_i} gamma@{gamma_i} alpha@{alpha_i}"
    );
    assert!(list.contains("2026-12-25"), "delta date carries in list");
    // No installation drawers anywhere: every bullet links to its
    // release page(s) instead of embedding INSTALL.md, and
    // installers_json commands never render.
    assert!(!md.contains("<details>"));
    assert!(!md.contains("<summary>Show installation instructions"));
    assert!(md.contains(
        "Installation instructions are on the [release page](https://example.invalid/alpha-tool/releases/v1.2.0)."
    ));
    assert!(!md.contains("#### Install alpha-tool v1.2.0"));
    assert!(!md.contains("curl -fsSL https://downloads.example/alpha-tool/install.sh | bash"));
    assert!(!md.contains("cargo install --locked alpha-tool@1.2.0"));
    assert!(
        !md.contains("LATEST"),
        "installers_json commands never render"
    );
    // No INSTALL.md on gamma: no empty drawer, just a plain
    // release-page link in its place.
    assert!(md.contains(
        "Installation instructions are on the release pages: [v0.3.0](https://example.invalid/gamma-app/releases/v0.3.0) · [gamma-extra-v2.0](https://example.invalid/gamma-app/releases/gamma-extra-v2.0)."
    ));
    assert!(!md.contains("No installation instructions ship with this release"));
    assert!(!md.contains("<summary>Show installation instructions for <code>gamma-app</code>"));
    // Delta-tool ranks past the card cap but is carried in the
    // Latest releases list (no INSTALL.md there either: release-page
    // link, no drawer), with no card.
    assert!(md.contains("[delta-tool](https://github.com/me/delta-tool)"));
    assert!(md.contains("[v0.1.0](https://example.invalid/delta-tool/releases/v0.1.0)"));
    assert!(
        !md.contains("<summary>Show installation instructions for <code>delta-tool</code>"),
        "delta has no installer drawer: {md}"
    );
    assert!(
        !md.contains("charts/cards/me-delta-tool"),
        "no delta card referenced anywhere"
    );
    // Each drawer or release-page link is nested under its own
    // bullet, not a trailing separate list: delta's link sits
    // between delta's bullet and the next bullet (gamma's),
    // indented into the list item.
    let delta_link = list
        .find("Installation instructions are on the [release page](https://example.invalid/delta-tool/releases/v0.1.0).")
        .expect("delta release page sentence");
    assert!(
        delta_i < delta_link && delta_link < gamma_i,
        "link nests under delta bullet"
    );
    assert!(
        list.contains("\n  - Installation instructions are on the [release page](https://example.invalid/delta-tool/releases/v0.1.0)."),
        "link indented into item"
    );
    // Foundation: beta-lib (depended-upon, unshipped), crates.io
    // link from its graph homepage.
    assert!(md.contains("### Foundation\n"));
    assert!(
        md.contains("Repos in this portfolio that other repos depend on"),
        "foundation is defined in writing, not just headed"
    );
    assert!(md.contains("[beta-lib](https://github.com/me/beta-lib)"));
    assert!(md.contains("https://crates.io/crates/beta-lib"));
    assert!(
        !md.contains("[solo-lib](https://github.com/me/solo-lib)"),
        "a single dependent is not foundation breadth"
    );
    // Anti-signals and fixtures stay out entirely.
    assert!(!md.contains("temp-junk"));
    assert!(!md.contains("CI/30d"));
    assert!(!md.contains("issue heat"));
    assert!(!md.contains('★'));
}

#[test]
fn volume_can_beat_moderate_stars_but_stars_still_count() {
    // Oxdock archetype: 1 star, heavy downloads, long release history.
    let mut volume = node("volume-tool");
    volume.stars = 1;
    volume.releases_total = 50;
    let mut volume_rel = release(
        "volume-tool",
        "v9.0.0",
        &["volume-tool-aarch64-unknown-linux-musl.tar.gz"],
    );
    for asset in &mut volume_rel.assets {
        asset.download_count = 5000;
    }
    volume.recent_releases = vec![volume_rel];

    // Windows-headless archetype: more stars, no downloads.
    let mut star = node("star-tool");
    star.stars = 3;
    star.releases_total = 2;
    star.recent_releases = vec![release(
        "star-tool",
        "v1.0.0",
        &["star-tool-aarch64-unknown-linux-musl.tar.gz"],
    )];

    // Control: enough bare stars to beat the same extreme-volume
    // fixture, so stars still carry meaningful force.
    let mut mid = node("mid-tool");
    mid.stars = 32;
    mid.releases_total = 2;
    mid.recent_releases = vec![release(
        "mid-tool",
        "v1.0.0",
        &["mid-tool-aarch64-unknown-linux-musl.tar.gz"],
    )];

    let g = Graph::new(vec![volume, star, mid], vec![]);
    let json = jzombie_graph::output::render_json(&g).unwrap();
    let md = charts::releases::render_releases_md(&json).unwrap();
    let card_at = |name: &str| {
        md.find(&format!("href=\"https://example.invalid/{name}/releases/"))
            .expect("card link")
    };
    let (mid_at, volume_at, star_at) = (
        card_at("mid-tool"),
        card_at("volume-tool"),
        card_at("star-tool"),
    );
    assert!(
        volume_at < star_at,
        "volume (1 star, 5000 downloads, 50 releases) beats moderate stars (3, none)"
    );
    assert!(
        mid_at < volume_at,
        "but a sufficiently starred tool still beats that volume"
    );
}

#[test]
fn empty_graph_renders_no_flagships() {
    let mut g = Graph::new(vec![node("quiet")], vec![]);
    g.generated_at = "2026-12-02T00:00:00Z".parse().expect("fixed time");
    let json = jzombie_graph::output::render_json(&g).unwrap();
    let md = charts::releases::render_releases_md(&json).unwrap();
    assert!(md.contains("No flagship releases"));
    assert!(
        charts::releases::render_releases_cards(&json)
            .unwrap()
            .is_empty()
    );
}
