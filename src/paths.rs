//! Published-asset paths: one source of truth for where generated files live.
//!
//! Layout rule: everything the nightly sweep regenerates lives under
//! `proof/` and commits — no gitignored working copies, no separate
//! publish step, no duplicated trees. Local runs write the same paths,
//! so what you see is what ships.
//!
//! Splitting rule: directories and file names live once, as constants;
//! every full path below is composed from them by a helper. Moving a
//! directory or renaming a stem touches exactly one line — no base
//! directory is ever repeated inside a full path.

/// Single stem shared by every portfolio-graph asset.
pub const GRAPH_NAME: &str = "portfolio-graph";

/// Link target for chart strips: the owner's repo tab. Fragments embed
/// this instead of templating it, so generated markdown carries no
/// template syntax and every `.md` file is final.
pub const REPOS_URL: &str = "https://github.com/jzombie?tab=repositories";

/// Directories: the only place a location is spelled out.
pub const PROOF_DIR: &str = "proof";
pub const DATA_DIR: &str = "data";
pub const SCHEMAS_DIR: &str = "schemas";
/// Single vendored bundle: everything the profile sync copies lives
/// under here, so the sync wipes and replaces one directory — no
/// dangling artifacts, no sibling dirs to reason about.
pub const DASHBOARD_DIR: &str = "proof/dashboard";
pub const CHARTS_DIR: &str = "proof/dashboard/charts";
pub const FRAGMENTS_DIR: &str = "proof/dashboard/fragments";
pub const INDICATORS_DIR: &str = "proof/dashboard/indicators";
/// Magnet release-card family: dark/light SVG pairs, content-hashed
/// filenames, swept like radars when a release changes the bytes.
pub const CARDS_DIR: &str = "proof/dashboard/charts/cards";

/// File names (no directories): the only place a file name is spelled out.
pub const GRAPH_FILE: &str = "portfolio-graph.json";
pub const MAP_FRAG_FILE: &str = "portfolio-graph.md";
pub const DATA_FRAG_FILE: &str = "commit-data.md";
pub const FOOTER_FRAG_FILE: &str = "footer.md";
pub const SHARE_FILE: &str = "portfolio-graph-share.svg";
pub const SHARE_FRAG_FILE: &str = "commit-share.md";
pub const FOCUS_FILE: &str = "portfolio-graph-developer-focus.svg";
pub const FOCUS_FRAG_FILE: &str = "developer-focus.md";
pub const LANGUAGES_FILE: &str = "portfolio-graph-languages.svg";
pub const LANGUAGES_FRAG_FILE: &str = "languages.md";
pub const FLAME_FILE: &str = "portfolio-graph-flame.svg";
pub const FLAME_FRAG_FILE: &str = "heat-flame.md";
/// Selected-work fragment: the ranked list section, rendered straight to
/// markdown — no image family, no cache-bust, never hand-edited.
pub const SELECTED_FRAG_FILE: &str = "selected.md";
/// Magnet fragment: the card grid + native download table + install
/// drawers section, rendered above the telemetry on the proof page.
pub const MAGNET_FRAG_FILE: &str = "magnet.md";
pub const INDICATORS_FILE: &str = "portfolio-graph-indicators.svg";
pub const PROOF_README_FILE: &str = "README.md";

/// Collector output: node/edge JSON. Committed — the nightly sweep
/// regenerates it and commits it back.
pub fn graph_json() -> String {
    format!("{DATA_DIR}/{GRAPH_FILE}")
}

/// Schema lane output: `schemas/portfolio-graph.schema.json`. Rolling
/// name — no version in the filename (the version lives inside
/// the spec), so a schema bump rewrites this same file and diffs
/// in place. The filename comes from schema-seal's own
/// `rolling_lockfile_path`, so there is one source for the name.
/// The drift test guards this file: whatever
/// `Graph::table_schema()` returns is what ships.
pub fn seal_schema_json() -> String {
    let dir = std::path::Path::new(SCHEMAS_DIR);
    schema_seal::rolling_lockfile_path(dir, &crate::graph::Graph::table_schema())
        .to_string_lossy()
        .into_owned()
}

/// Cartographer output: the verbatim fragment.
pub fn map_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{MAP_FRAG_FILE}")
}

/// Commit-data table fragment: the data section of the proof page,
/// computed from the fresh JSON. Rendered by the charts lane,
/// assembled by `oxdock-render` — never hand-edited.
pub fn commit_data_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{DATA_FRAG_FILE}")
}

/// Footer fragment: render credit plus the sweep timestamp, so the
/// bottom of the page always says when the dashboard was rebuilt.
pub fn footer_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{FOOTER_FRAG_FILE}")
}

/// Commit-share pie SVG.
pub fn share_svg() -> String {
    format!("{CHARTS_DIR}/{SHARE_FILE}")
}

/// Commit-share section fragment (generated with cache-bust, like the
/// chart sections below).
pub fn share_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{SHARE_FRAG_FILE}")
}

/// Developer Focus bars SVG.
pub fn developer_focus_svg() -> String {
    format!("{CHARTS_DIR}/{FOCUS_FILE}")
}

/// Developer-focus section fragment (generated with cache-bust).
pub fn focus_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{FOCUS_FRAG_FILE}")
}

/// Top-languages strip SVG: share of portfolio repos by language.
pub fn languages_svg() -> String {
    format!("{CHARTS_DIR}/{LANGUAGES_FILE}")
}

/// Top-languages section fragment (generated with cache-bust).
pub fn languages_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{LANGUAGES_FRAG_FILE}")
}

/// Commit activity flame strip SVG (per-band badges live under
/// `proof/dashboard/indicators/`): portfolio → repos → branches → embers.
pub fn flame_svg() -> String {
    format!("{CHARTS_DIR}/{FLAME_FILE}")
}

/// Flame strip section fragment (generated with cache-bust).
pub fn flame_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{FLAME_FRAG_FILE}")
}

/// Selected-work fragment: the ranked list section, regenerated with the
/// other proof inputs — never hand-edited.
pub fn selected_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{SELECTED_FRAG_FILE}")
}

/// Status-indicator strip SVG. The per-repo badges below are what
/// tables embed; the strip above is the look-check.
pub fn indicators_svg() -> String {
    format!("{CHARTS_DIR}/{INDICATORS_FILE}")
}

/// One-off badge file for a heat band. Table cells embed these; the
/// strip above is the preview sheet.
pub fn indicator_badge(name: &str) -> String {
    format!("{INDICATORS_DIR}/{name}.svg")
}

/// One-off badge file for a language pill. Selected rows embed these;
/// the top-languages strip is the source of the colors.
pub fn language_badge(stem: &str) -> String {
    format!("{INDICATORS_DIR}/{stem}.svg")
}

/// File stem for a language pill: `Rust` -> `lang-rust`,
/// `C++` -> `lang-c-plusplus`, `Vim script` -> `lang-vim-script`.
/// Lowercased, `++`/`#` spelled out so C++/C#/C never collide, then
/// any other non-alphanumeric run becomes one `-`.
pub fn language_badge_stem(lang: &str) -> String {
    let lower = lang.to_lowercase();
    let spelled = lower.replace("++", "-plusplus").replace('#', "-sharp");
    let mut slug = String::new();
    let mut dash = false;
    for c in spelled.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
            dash = false;
        } else if !dash {
            slug.push('-');
            dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    format!("lang-{slug}")
}

/// Relative language-pill URL for assembled markdown: same
/// `proof/`-relative rule as indicator badges.
pub fn language_badge_url(stem: &str) -> String {
    let prefix = INDICATORS_DIR
        .strip_prefix("proof/")
        .unwrap_or(INDICATORS_DIR);
    format!("{prefix}/{stem}.svg")
}

/// Assembled proof page. `oxdock-render` owns it — never hand-edited.
pub fn proof_readme() -> String {
    format!("{PROOF_DIR}/{PROOF_README_FILE}")
}

/// Relative chart URL for assembled markdown (`proof/README.md` sits in
/// `proof/`, so the prefix is the charts dir without it). Every rendered
/// asset URL carries the sweep it came from: GitHub's image proxy caches
/// by URL, so a fresh `?v=` per nightly is what refetches.
pub fn chart_url(file: &str, bust: &str) -> String {
    let prefix = CHARTS_DIR.strip_prefix("proof/").unwrap_or(CHARTS_DIR);
    format!("{prefix}/{file}?v={bust}")
}

/// Relative badge URL for assembled markdown: same `proof/`-relative
/// rule as charts, so the vendored profile README resolves it under
/// its own `dashboard/` copy.
pub fn indicator_url(name: &str) -> String {
    let prefix = INDICATORS_DIR
        .strip_prefix("proof/")
        .unwrap_or(INDICATORS_DIR);
    format!("{prefix}/{name}.svg")
}

/// Per-repo radar family: one file per selected repo under the charts
/// dir. A family, not a fixed list — the lane sweeps orphans when the
/// selection or the config changes.
pub const RADAR_DIR: &str = "proof/dashboard/charts/radar";

/// Radar file stem for a repo id: `jzombie/term-wm` -> `jzombie-term-wm`.
/// The owner rides along so two orgs can never collide on a repo name.
pub fn radar_stem(id: &str) -> String {
    id.replace('/', "-")
}

/// On-disk radar file for a stem (what the lane writes).
pub fn radar_file(stem: &str) -> String {
    format!("{RADAR_DIR}/{stem}.svg")
}

/// Relative radar URL for assembled markdown: same `proof/`-relative
/// rule and sweep-stamped bust token as every other image on the page,
/// so GitHub's image proxy refetches after a nightly rebuild.
pub fn radar_url(stem: &str, bust: &str) -> String {
    let prefix = RADAR_DIR.strip_prefix("proof/").unwrap_or(RADAR_DIR);
    format!("{prefix}/{stem}.svg?v={bust}")
}

/// Magnet fragment: the download section of the proof page, regenerated
/// with the other proof inputs — never hand-edited.
pub fn magnet_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{MAGNET_FRAG_FILE}")
}

/// On-disk magnet card file for a full hashed file name (what the lane
/// writes, e.g. `jzombie-rust-oxdock-dark-a1b2c3d4.svg`).
pub fn card_file(file_name: &str) -> String {
    format!("{CARDS_DIR}/{file_name}")
}

/// Relative magnet-card URL for assembled markdown: same `proof/`-relative
/// rule as radars, but no `?v=` bust — the filename carries a content
/// hash, so the URL changes exactly when the SVG bytes change.
pub fn card_url(file_name: &str) -> String {
    let prefix = CARDS_DIR.strip_prefix("proof/").unwrap_or(CARDS_DIR);
    format!("{prefix}/{file_name}")
}
