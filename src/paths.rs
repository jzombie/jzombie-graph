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
/// Release-card family: dark/light SVG pairs, content-hashed
/// filenames, swept like radars when a release changes the bytes.
pub const CARDS_DIR: &str = "proof/dashboard/charts/cards";

/// File names (no directories): the only place a file name is spelled out.
pub const GRAPH_FILE: &str = "portfolio-graph.json";
pub const FOOTER_FRAG_FILE: &str = "footer.md";
pub const LANGUAGES_FILE: &str = "portfolio-graph-languages.svg";
pub const LANGUAGES_FRAG_FILE: &str = "languages.md";
/// Releases fragment: the card grid + native download table + install
/// drawers section, rendered above the telemetry on the proof page.
pub const RELEASES_FRAG_FILE: &str = "releases.md";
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

/// Footer fragment: render credit plus the sweep timestamp, so the
/// bottom of the page always says when the dashboard was rebuilt.
pub fn footer_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{FOOTER_FRAG_FILE}")
}

/// Top-languages strip SVG: share of portfolio repos by language.
pub fn languages_svg() -> String {
    format!("{CHARTS_DIR}/{LANGUAGES_FILE}")
}

/// Top-languages section fragment (generated with cache-bust).
pub fn languages_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{LANGUAGES_FRAG_FILE}")
}

/// One-off badge file for a heat band. Table cells embed these; the
/// strip above is the preview sheet.
pub fn indicator_badge(name: &str) -> String {
    format!("{INDICATORS_DIR}/{name}.svg")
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

/// File stem for a repo id: `jzombie/term-wm` -> `jzombie-term-wm`.
/// The owner rides along so two orgs can never collide on a repo name.
/// (Release card filenames build on this stem.)
pub fn radar_stem(id: &str) -> String {
    id.replace('/', "-")
}

/// Releases fragment: the download section of the proof page, regenerated
/// with the other proof inputs — never hand-edited.
pub fn releases_fragment() -> String {
    format!("{FRAGMENTS_DIR}/{RELEASES_FRAG_FILE}")
}

/// On-disk releases card file for a full hashed file name (what the lane
/// writes, e.g. `jzombie-rust-oxdock-dark-a1b2c3d4.svg`).
pub fn card_file(file_name: &str) -> String {
    format!("{CARDS_DIR}/{file_name}")
}

/// Relative releases-card URL for assembled markdown: same `proof/`-relative
/// rule as radars, but no `?v=` bust — the filename carries a content
/// hash, so the URL changes exactly when the SVG bytes change.
pub fn card_url(file_name: &str) -> String {
    let prefix = CARDS_DIR.strip_prefix("proof/").unwrap_or(CARDS_DIR);
    format!("{prefix}/{file_name}")
}
