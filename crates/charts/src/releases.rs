//! Releases section: release cards + native download plane.
//!
//! Two-plane split, deliberately:
//! - Visual plane: pure-SVG cards (dark/light pairs, content-hashed
//!   filenames) for hierarchy and whole-card navigation. GitHub loads
//!   SVGs via `<img>`, so no script, no external fonts, no clickable
//!   internals — the `<a>` wrapping the `<picture>` in the fragment
//!   is the link, never anything inside the SVG.
//! - Executable plane: a native markdown release list plus
//!   `<details>` drawers underneath the cards, mirroring how
//!   zenosmosis.com links downloads — repo, tag, and release pages
//!   only, never direct asset URLs. A drawer renders the release's
//!   own `INSTALL.md` (carried in the graph) verbatim, headings
//!   demoted; a release with none says so and links its tag page.
//!   Agents read raw markdown without parsing pixels.
//!
//! Nothing is hardcoded per repo. Selection, order, blurbs, accents,
//! legs, and the install guide all derive from the swept graph
//! (schema v18 already carries release assets and `INSTALL.md`
//! text): no collector change, no schema bump, no
//! editorial manifest to keep in sync. Zero-count telemetry (stars,
//! CI minutes, issue heat, labels) never renders here; that
//! accounting keeps its home below the fold in the proof sections.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

use jzombie_graph::graph::{Graph, Node, RecentRelease};

/// One platform leg, extracted from an asset name in the graph:
/// an OS token × an arch token. Which legs exist is never declared
/// here — the flagship releases' own assets decide, and the card
/// pill unions whatever legs actually shipped (a macOS x64 leg appears
/// the day a release ships one, with no code change).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Leg {
    os_rank: u8,
    arch_rank: u8,
    pub label: String,
}

impl Leg {
    /// Order a graph-stored platform label (`asset.platform`,
    /// schema v19) for display: OS-major (Linux, macOS, Windows),
    /// x64 before ARM64. Ordering only — the label itself comes
    /// from the graph, never from file-name parsing here.
    fn from_platform(label: &str) -> Self {
        let (os, arch) = label.split_once(' ').unwrap_or((label, ""));
        let os_rank = match os {
            "Linux" => 0,
            "macOS" => 1,
            "Windows" => 2,
            _ => 3,
        };
        let arch_rank = match arch {
            "x64" => 0,
            "ARM64" => 1,
            _ => 2,
        };
        Self {
            os_rank,
            arch_rank,
            label: label.to_string(),
        }
    }
}

/// Order legs were first seen is not meaningful; sort OS-major
/// (Linux, macOS, Windows), x64 before ARM64 within an OS.
fn global_legs(rows: &[FlagshipRow]) -> Vec<&Leg> {
    let mut legs: Vec<&Leg> = vec![];
    for row in rows {
        for leg in &row.legs {
            if !legs.contains(&leg) {
                legs.push(leg);
            }
        }
    }
    legs.sort();
    legs
}

/// Cards on the grid: a layout cap like every other `*_TOPN` here,
/// not a repo list — the graph picks which repos fill it. The
/// Latest releases list below the cards is uncapped: every ranked
/// candidate carries there even when it misses the grid.
const MAGNET_TOPN: usize = 6;
/// Entries shown on a bullet's "also ships" line before the rest
/// collapse to a plain `+ n more` text suffix. The count includes
/// products the install guide declares but the sampled assets
/// missed (see `install_md_other_count`).
const ALSO_SHIPS_MAX: usize = 3;
/// Foundation rows under the drawers, same rule.
const FOUNDATION_TOPN: usize = 7;
/// A foundation repo must be depended on by at least this many
/// distinct portfolio repos; a lone manifest edge does not make
/// a project foundational.
const FOUNDATION_MIN_FAN_IN: u32 = 2;

const CARD_W: f64 = 400.0;
const CARD_H: f64 = 150.0;
const CARD_FONT: &str =
    "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif";
const CARD_MONO: &str = "ui-monospace, SFMono-Regular, 'SF Mono', Menlo, Consolas, monospace";

/// One theme's card tokens. Geometry is shared; only fills differ.
struct Theme {
    file_tag: &'static str,
    surface: &'static str,
    border: &'static str,
    text: &'static str,
    muted: &'static str,
}

const DARK: Theme = Theme {
    file_tag: "dark",
    surface: "#161B22",
    border: "#30363D",
    text: "#E6EDF3",
    muted: "#8B949E",
};

const LIGHT: Theme = Theme {
    file_tag: "light",
    surface: "#FFFFFF",
    border: "#D0D7DE",
    text: "#1F2328",
    muted: "#656D76",
};

/// One other thing a flagship repo ships, however the graph spells
/// it: a second release-tooling stream (qemu's wimlib / drivers
/// tags, linked to their tag pages) or a second product inside the
/// primary release (oxdock-render; docker-embed's examples —
/// linked to the primary release page, never to an asset).
#[derive(Debug, Clone, PartialEq)]
struct AlsoShip {
    label: String,
    url: String,
}

/// One flagship row: everything the card, list, and drawer print,
/// shaped once from the graph.
#[derive(Debug, Clone)]
struct FlagshipRow {
    id: String,
    name: String,
    url: String,
    blurb: String,
    accent: String,
    license: Option<String>,
    tag: String,
    release_url: String,
    published: Option<String>,
    /// Platform legs this release's binary assets name, sorted.
    /// Presence only — asset URLs never render (see module docs).
    legs: Vec<Leg>,
    stars: u32,
    sampled_downloads: u64,
    /// The release's own `INSTALL.md` text, verbatim from the
    /// graph. `None` when the release ships none — the drawer
    /// then links the tag page instead of inventing a guide.
    install_md: Option<String>,
    /// Everything else this repo ships, one derivation for both
    /// shapes (other tag series + other products in the primary
    /// release) — see `also_ships`.
    also_ships: Vec<AlsoShip>,
}

/// Test-fixture repos (`temp-*` in the sweep) never lead a storefront.
/// The name carries the intent in the graph itself; nothing about a
/// real repo is listed anywhere.
fn is_temp_repo(name: &str) -> bool {
    name.starts_with("temp-")
}

/// Everything else a flagship repo ships, derived one way for both
/// shapes the graph carries:
///
/// - Other tag series: newest sampled tag per series key, linked
///   to its tag page (lab-qemu-portable's wimlib / drivers streams).
/// - Other products in the primary release: the graph's stored
///   `products` minus `primary_product` (schema v19 — ingestion
///   derives them from `installers_json` and asset names, so this
///   renderer only reads them).
///
/// Sorted, deduplicated, capped — a pure function of the graph.
fn also_ships(node: &Node, release: &RecentRelease, release_url: &str) -> Vec<AlsoShip> {
    let mut out: Vec<AlsoShip> = vec![];

    let mut seen_series = BTreeSet::new();
    seen_series.insert(crate::release_series_key(&release.tag_name).to_string());
    for other in &node.recent_releases {
        if other.is_draft || other.tag_name == release.tag_name {
            continue;
        }
        if seen_series.insert(crate::release_series_key(&other.tag_name).to_string()) {
            let url = other.url.clone().unwrap_or_else(|| {
                format!(
                    "https://github.com/{}/releases/tag/{}",
                    node.id, other.tag_name
                )
            });
            out.push(AlsoShip {
                label: other.tag_name.clone(),
                url,
            });
        }
        if out.len() >= 3 {
            break;
        }
    }

    // Other products inside the primary release, from the graph's
    // stored facts (schema v19): `products` minus `primary_product`.
    // No file-name parsing happens here.
    for product in &release.products {
        if Some(product) != release.primary_product.as_ref() {
            out.push(AlsoShip {
                label: product.clone(),
                url: release_url.to_string(),
            });
        }
    }
    out
}

/// Count in an install guide's "(N other binaries also
/// available)" heading, when it has one. The guide is producer
/// generated; this reads only the count, never its commands.
fn install_md_other_count(md: &str) -> usize {
    let Some(at) = md.find(" other binaries also available") else {
        return 0;
    };
    let digits: String = md[..at]
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits
        .chars()
        .rev()
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

/// The release a flagship card leads with: newest sampled non-draft
/// carrying at least one binary leg asset. Multi-stream repos
/// (qemu-v* / wimlib-v* / drivers-*) sample newest-first, so the
/// first match is the flagship stream; the rest ride `also_ships`.
fn primary_release(node: &Node) -> Option<&RecentRelease> {
    node.recent_releases
        .iter()
        .find(|r| !r.is_draft && r.assets.iter().any(|a| a.platform.is_some()))
}

/// Card ranking weights (`score.toml`): one weight per term.
#[derive(Debug, Clone, serde::Deserialize)]
struct ScoreConfig {
    weights: ScoreWeights,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct ScoreWeights {
    stars: f64,
    downloads: f64,
    releases: f64,
}

fn load_score_weights() -> anyhow::Result<ScoreWeights> {
    let cfg: ScoreConfig = toml::from_str(include_str!("../score.toml"))
        .map_err(|e| anyhow::anyhow!("score.toml: {e}"))?;
    for (name, weight) in [
        ("stars", cfg.weights.stars),
        ("downloads", cfg.weights.downloads),
        ("releases", cfg.weights.releases),
    ] {
        anyhow::ensure!(
            weight.is_finite() && weight >= 0.0,
            "score.toml: {name} weight must be finite and >= 0"
        );
    }
    Ok(cfg.weights)
}

/// Flagship rows, ranked from stored graph fields (weights in
/// `score.toml`):
/// - terms: stars, sampled downloads, releases_total
/// - transforms: stars linear; downloads and releases log1p
/// - combination: weighted sum; ties by downloads, stars, name
///
/// Accents cycle the shared palette by rank; blurbs are the
/// nodes' own descriptions. `temp-*` fixtures and repos without
/// a binary release never qualify.
fn flagship_rows(graph: &Graph, limit: Option<usize>) -> Vec<FlagshipRow> {
    let weights = load_score_weights().expect("score.toml parses; weights finite and >= 0");
    // Per-node sampled download totals, keyed by node id.
    let downloads: BTreeMap<String, u64> = graph
        .nodes
        .iter()
        .map(|nd| {
            let total = nd
                .recent_releases
                .iter()
                .flat_map(|r| &r.assets)
                .map(|a| u64::from(a.download_count))
                .sum();
            (nd.id.clone(), total)
        })
        .collect();
    let mut candidates: Vec<(&Node, &RecentRelease)> = graph
        .nodes
        .iter()
        .filter(|nd| !nd.private && !nd.fork && !is_temp_repo(&nd.name))
        .filter_map(|nd| primary_release(nd).map(|r| (nd, r)))
        .collect();
    candidates.sort_by(|(a, _), (b, _)| {
        let dl = |n: &Node| downloads.get(n.id.as_str()).copied().unwrap_or(0);
        let score = |n: &Node| {
            weights.stars * f64::from(n.stars)
                + weights.downloads * ((dl(n) + 1) as f64).ln()
                + weights.releases * (f64::from(n.releases_total) + 1.0).ln()
        };
        score(b)
            .partial_cmp(&score(a))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| dl(b).cmp(&dl(a)))
            .then_with(|| b.stars.cmp(&a.stars))
            .then_with(|| a.name.cmp(&b.name))
    });
    if let Some(limit) = limit {
        candidates.truncate(limit);
    }

    candidates
        .iter()
        .enumerate()
        .map(|(rank, (node, release))| {
            let mut legs: Vec<Leg> = vec![];
            for asset in &release.assets {
                if let Some(platform) = &asset.platform {
                    let leg = Leg::from_platform(platform);
                    if !legs.contains(&leg) {
                        legs.push(leg);
                    }
                }
            }
            legs.sort();
            let release_url = release.url.clone().unwrap_or_else(|| {
                format!(
                    "https://github.com/{}/releases/tag/{}",
                    node.id, release.tag_name
                )
            });
            let also_ships = also_ships(node, release, &release_url);
            FlagshipRow {
                id: node.id.clone(),
                name: node.name.clone(),
                url: format!("https://github.com/{}", node.id),
                blurb: node
                    .description
                    .clone()
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                accent: crate::palette::categorical(rank),
                license: node.license.clone().filter(|l| !l.trim().is_empty()),
                tag: release.tag_name.clone(),
                release_url,
                published: release
                    .published_at
                    .map(|t| t.format("%Y-%m-%d").to_string()),
                legs,
                stars: node.stars,
                sampled_downloads: downloads.get(node.id.as_str()).copied().unwrap_or(0),
                install_md: release
                    .install_md
                    .clone()
                    .filter(|md| !md.trim().is_empty()),
                also_ships,
            }
        })
        .collect()
}

/// Foundation rows: portfolio repos depended on by at least
/// `FOUNDATION_MIN_FAN_IN` distinct repos — most-used first,
/// stars only as a tiebreak, name last. Flagship status does not
/// exclude a repo: a widely used release tool can also be
/// foundational. No counts print; the rows are just links with
/// the node's own description and homepage when the graph
/// carries one.
fn foundation_rows(graph: &Graph) -> Vec<&Node> {
    // Distinct dependents: repeated edges from the same source
    // still count as one use.
    let mut fan_in: BTreeMap<String, u32> = BTreeMap::new();
    let mut seen: BTreeSet<(&str, &str)> = BTreeSet::new();
    for e in &graph.edges {
        if e.kind.is_dependence() && seen.insert((e.source.as_str(), e.target.as_str())) {
            *fan_in.entry(e.target.clone()).or_insert(0) += 1;
        }
    }
    let mut rows: Vec<&Node> = graph
        .nodes
        .iter()
        .filter(|nd| {
            !nd.private
                && !nd.fork
                && !is_temp_repo(&nd.name)
                && fan_in.get(nd.id.as_str()).copied().unwrap_or(0) >= FOUNDATION_MIN_FAN_IN
        })
        .collect();
    rows.sort_by(|a, b| {
        let fan = |n: &Node| fan_in.get(n.id.as_str()).copied().unwrap_or(0);
        fan(b)
            .cmp(&fan(a))
            .then_with(|| b.stars.cmp(&a.stars))
            .then_with(|| a.name.cmp(&b.name))
    });
    rows.truncate(FOUNDATION_TOPN);
    rows
}

fn leg_count(row: &FlagshipRow) -> usize {
    row.legs.len()
}

/// Conservative advance estimate (the `est_w` precedent in lib.rs,
/// fattened): pills pad generously so font substitution on other
/// systems cannot clip. No font metrics are loaded — GitHub serves
/// these SVGs as static images with local fonts only.
fn pill_width(text: &str, font_size: f64) -> f64 {
    text.chars().count() as f64 * font_size * 0.62 + 20.0
}

fn wrap_words(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut current = String::new();
    for word in text.split_whitespace() {
        let needed = if current.is_empty() {
            word.len()
        } else {
            current.len() + 1 + word.len()
        };
        if needed > max_chars && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            if lines.len() >= max_lines {
                break;
            }
        }
        if word.len() > max_chars {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            current.push_str(&word[..max_chars.min(word.len())]);
            break;
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if lines.len() < max_lines && !current.is_empty() {
        lines.push(current);
    } else if lines.len() >= max_lines && max_lines > 0 {
        // Truncated: ellipsize the last kept line.
        let last = lines.len() - 1;
        let keep = max_chars.saturating_sub(1);
        let mut cut: String = lines[last].chars().take(keep).collect();
        cut.push('…');
        lines[last] = cut;
    }
    lines
}

fn pill(
    x: f64,
    y: f64,
    text: &str,
    theme: &Theme,
    accent: &str,
    font_size: f64,
    mono: bool,
) -> (String, f64) {
    let w = pill_width(text, font_size);
    let family = if mono { CARD_MONO } else { CARD_FONT };
    let svg = format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"{}\" fill-opacity=\"0.15\" stroke=\"{accent}\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"{}\" font-family=\"{family}\" fill=\"{}\">{}</text>",
        crate::f1(x),
        crate::f1(y),
        crate::f1(w),
        theme.surface,
        crate::f1(x + w / 2.0),
        crate::f1(y + 15.5),
        crate::f1(font_size),
        accent,
        crate::xml_escape(text),
    );
    (svg, w)
}

/// One pure-SVG release card in one theme: top accent bar, repo name,
/// version pill, two-line coordinate, leg/checksum/license pills, and
/// the canonical repo id footer. Presentation attributes only — no
/// `<style>`, no script, no external references, so Camo/`resvg`
/// render it identically.
/// OS marks for the card's logo row: distinct OSes this release
/// ships (from its stored platform legs), right-aligned in the
/// gap between blurb and pills. Inline paths only — an SVG loaded
/// via `<img>` cannot reference external files, so the vendored
/// icon geometry rides inside every card. Logos only, no labels.
fn os_logo_row(row: &FlagshipRow, theme: &Theme, icons: &[OsIcon]) -> String {
    let mut oses: Vec<&str> = vec![];
    for leg in &row.legs {
        let os = leg
            .label
            .split_once(' ')
            .map(|(os, _)| os)
            .unwrap_or(&leg.label);
        if !oses.contains(&os) {
            oses.push(os);
        }
    }
    let marks: Vec<&OsIcon> = oses
        .iter()
        .filter_map(|os| icons.iter().find(|icon| icon.name == *os))
        .collect();
    if marks.is_empty() {
        return String::new();
    }
    let size = 16.0;
    let gap = 6.0;
    let total = marks.len() as f64 * size + (marks.len() - 1) as f64 * gap;
    let mut x = CARD_W - 16.0 - total;
    let mut out = String::new();
    for icon in &marks {
        out.push_str(&format!(
            "<g transform=\"translate({} 85) scale({})\"><path d=\"{}\" fill=\"{}\"/></g>",
            crate::f1(x),
            crate::f1(size / 24.0),
            icon.path,
            theme.muted,
        ));
        x += size + gap;
    }
    out
}

fn compact_count(count: u64) -> String {
    if count >= 1_000_000 {
        let scaled = format!("{:.1}", count as f64 / 1_000_000.0);
        format!("{}M", scaled.trim_end_matches(".0"))
    } else if count >= 1_000 {
        let scaled = format!("{:.1}", count as f64 / 1_000.0);
        format!("{}K", scaled.trim_end_matches(".0"))
    } else {
        count.to_string()
    }
}

const STAR_PATH: &str = "M8 1.6l1.9 4 4.4.5-3.2 3 .8 4.4L8 11.4l-3.9 2.1.8-4.4-3.2-3 4.4-.5z";
const DOWNLOAD_PATH: &str = "M7 1v7.3L4.6 6 3.2 7.3 8 12l4.8-4.7L11.4 6 9 8.3V1zM2 13h12v2H2z";

fn render_card(row: &FlagshipRow, theme: &Theme, total_legs: usize, icons: &[OsIcon]) -> String {
    let mut pills = String::new();
    let mut px = 16.0;
    let legs_text = format!("{}/{} platforms", leg_count(row), total_legs);
    let (svg, w) = pill(px, 102.0, &legs_text, theme, &row.accent, 11.0, false);
    pills.push_str(&svg);
    px += w + 8.0;
    if let Some(license) = &row.license {
        let (svg, w) = pill(px, 102.0, license, theme, &row.accent, 11.0, false);
        pills.push_str(&svg);
        px += w + 8.0;
    }
    let _ = px;
    let tag_w = pill_width(&row.tag, 11.0);
    let blurb_lines = wrap_words(&row.blurb, 52, 2);
    let mut blurb_svg = String::new();
    for (i, line) in blurb_lines.iter().enumerate() {
        blurb_svg.push_str(&format!(
            "<text x=\"16\" y=\"{}\" font-size=\"12.5\" font-family=\"{CARD_FONT}\" fill=\"{}\">{}</text>",
            crate::f1(62.0 + i as f64 * 17.0),
            theme.muted,
            crate::xml_escape(line),
        ));
    }
    let os_logos = os_logo_row(row, theme, icons);
    // Stats are a fixed-width block anchored to the right edge
    // (icon + number + separator + icon + number). The repo/date
    // text on the left shares the remaining width and ellipsizes
    // rather than pushing the stats off the card.
    let stars_text = row.stars.to_string();
    let downloads_text = compact_count(row.sampled_downloads);
    let char_w = 6.6;
    let icon_w = 10.7;
    let gap_w = 4.25;
    let stats_w = icon_w
        + gap_w
        + stars_text.chars().count() as f64 * char_w
        + gap_w
        + icon_w
        + gap_w
        + downloads_text.chars().count() as f64 * char_w;
    let stats_x = CARD_W - 16.0 - stats_w;
    let stars_x = stats_x + icon_w + gap_w;
    let downloads_icon_x = stars_x + stars_text.chars().count() as f64 * char_w + gap_w;
    let downloads_x = downloads_icon_x + icon_w + gap_w;
    let footer_text = match &row.published {
        Some(date) => format!("{} · {}", row.id, date),
        None => row.id.clone(),
    };
    let available_w = stats_x - 16.0 - 12.0;
    let max_footer_chars = (available_w / char_w).max(1.0) as usize;
    let footer_display = if footer_text.chars().count() > max_footer_chars {
        let keep = max_footer_chars.saturating_sub(1);
        let mut cut: String = footer_text.chars().take(keep).collect();
        cut.push('…');
        cut
    } else {
        footer_text
    };
    let stats_svg = format!(
        "<text x=\"16\" y=\"140\" font-size=\"11\" font-family=\"{CARD_MONO}\" fill=\"{}\">{}</text><g transform=\"translate({} 130) scale(0.6666667)\"><path d=\"{}\" fill=\"{}\"/></g><text x=\"{}\" y=\"140\" font-size=\"11\" font-family=\"{CARD_MONO}\" fill=\"{}\">{}</text><g transform=\"translate({} 130) scale(0.6666667)\"><path d=\"{}\" fill=\"{}\"/></g><text x=\"{}\" y=\"140\" font-size=\"11\" font-family=\"{CARD_MONO}\" fill=\"{}\">{}</text>",
        theme.muted,
        crate::xml_escape(&footer_display),
        crate::f1(stats_x),
        STAR_PATH,
        theme.muted,
        crate::f1(stars_x),
        theme.muted,
        row.stars,
        crate::f1(downloads_icon_x),
        DOWNLOAD_PATH,
        theme.muted,
        crate::f1(downloads_x),
        theme.muted,
        downloads_text,
    );
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {CARD_W} {CARD_H}\" width=\"{CARD_W}\" height=\"{CARD_H}\" role=\"img\" font-family=\"{CARD_FONT}\"><title>{} {}</title><clipPath id=\"cardclip\"><rect x=\"0\" y=\"0\" width=\"{CARD_W}\" height=\"{CARD_H}\" rx=\"10\"/></clipPath><g clip-path=\"url(#cardclip)\"><rect x=\"0\" y=\"0\" width=\"{CARD_W}\" height=\"{CARD_H}\" fill=\"{}\"/><rect x=\"0\" y=\"0\" width=\"{CARD_W}\" height=\"6\" fill=\"{}\"/></g><rect x=\"0.5\" y=\"0.5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"none\" stroke=\"{}\"/><text x=\"16\" y=\"36\" font-size=\"17\" font-weight=\"700\" font-family=\"{CARD_FONT}\" fill=\"{}\">{}</text><g font-family=\"{CARD_MONO}\"><rect x=\"{}\" y=\"16\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"{}\" fill-opacity=\"0.15\" stroke=\"{}\"/><text x=\"{}\" y=\"31.5\" text-anchor=\"middle\" font-size=\"11\" fill=\"{}\">{}</text></g>{blurb_svg}{os_logos}{pills}{stats_svg}</svg>",
        crate::xml_escape(&row.name),
        crate::xml_escape(&row.tag),
        theme.surface,
        row.accent,
        crate::f1(CARD_W - 1.0),
        crate::f1(CARD_H - 1.0),
        theme.border,
        theme.text,
        crate::xml_escape(&row.name),
        crate::f1(CARD_W - 16.0 - tag_w),
        crate::f1(tag_w),
        theme.surface,
        row.accent,
        crate::f1(CARD_W - 16.0 - tag_w / 2.0),
        row.accent,
        crate::xml_escape(&row.tag),
    )
}

fn hash8(s: &str) -> String {
    let digest = Sha256::digest(s.as_bytes());
    digest[..4].iter().map(|b| format!("{b:02x}")).collect()
}

/// One generated card file: hashed on-disk name + SVG bytes.
#[derive(Debug, Clone)]
pub struct ReleaseCardFile {
    pub file_name: String,
    pub svg: String,
}

fn card_files(row: &FlagshipRow, total_legs: usize) -> Vec<ReleaseCardFile> {
    let icons = load_os_icons().expect("os-icons.toml parses");
    let stem = jzombie_graph::paths::radar_stem(&row.id);
    [DARK, LIGHT]
        .iter()
        .map(|theme| {
            let svg = render_card(row, theme, total_legs, &icons.os);
            ReleaseCardFile {
                file_name: format!("{stem}-{}-{}.svg", theme.file_tag, hash8(&svg)),
                svg,
            }
        })
        .collect()
}

/// OS icon config (`os-icons.toml`): vendored Simple Icons paths
/// (CC0) plus a drawn Windows mark. Data, not code — same rule as
/// `radar.toml`.
#[derive(Debug, Clone, serde::Deserialize)]
struct OsIcons {
    os: Vec<OsIcon>,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct OsIcon {
    /// OS word as it appears in graph `asset.platform` labels.
    name: String,
    /// Badge file stem suffix (`os-<slug>.svg`).
    slug: String,
    /// Single-path icon geometry, viewBox 0 0 24 24.
    path: String,
}

fn load_os_icons() -> anyhow::Result<OsIcons> {
    toml::from_str(include_str!("../os-icons.toml"))
        .map_err(|e| anyhow::anyhow!("os-icons.toml: {e}"))
}

/// OS badge files (`os-linux.svg`, …): one monochrome mark per
/// configured OS, written beside the language pills so the list's
/// `<img>` logos always ship with the fragment that references
/// them. Mid-gray reads on both GitHub themes.
pub fn render_os_badges() -> anyhow::Result<Vec<(String, String)>> {
    let icons = load_os_icons()?;
    Ok(icons
        .os
        .iter()
        .map(|icon| {
            let svg = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"16\" height=\"16\" role=\"img\"><title>{}</title><path d=\"{}\" fill=\"#6E7781\"/></svg>",
                crate::xml_escape(&icon.name),
                icon.path,
            );
            (format!("os-{}", icon.slug), svg)
        })
        .collect())
}

/// Link badge files (`atom.svg`): the feed mark used beside the
/// `atom` link, matching the website's stroke icon. Mid-gray reads
/// on both GitHub themes, like the OS badges.
pub fn render_link_badges() -> anyhow::Result<Vec<(String, String)>> {
    Ok(vec![(
        "atom".to_string(),
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"16\" height=\"16\" role=\"img\">",
            "<title>Atom</title>",
            "<path d=\"M4 11a9 9 0 0 1 9 9\" fill=\"none\" stroke=\"#6E7781\" stroke-width=\"2\" stroke-linecap=\"round\"/>",
            "<path d=\"M4 4a16 16 0 0 1 16 16\" fill=\"none\" stroke=\"#6E7781\" stroke-width=\"2\" stroke-linecap=\"round\"/>",
            "<circle cx=\"5\" cy=\"19\" r=\"1.6\" fill=\"#6E7781\"/></svg>",
        )
        .to_string(),
    )])
}

/// Platform segment for the release list: legs grouped by OS with
/// the OS logo in front of each group (`[logo] Linux x64/ARM64`).
/// An OS with no configured icon renders as its graph label text.
fn platforms_text(legs: &[Leg]) -> String {
    let icons = load_os_icons().expect("os-icons.toml parses");
    let mut groups: Vec<(String, Vec<&str>)> = vec![];
    for leg in legs {
        let (os, arch) = leg.label.split_once(' ').unwrap_or((&leg.label, ""));
        match groups.iter_mut().find(|(name, _)| name == os) {
            Some((_, archs)) => archs.push(arch),
            None => groups.push((os.to_string(), vec![arch])),
        }
    }
    groups
        .iter()
        .map(|(os, archs)| {
            let label = format!("{os} {}", archs.join("/"));
            match icons.os.iter().find(|icon| icon.name == *os) {
                Some(icon) => format!(
                    "<img src=\"{}\" width=\"14\" align=\"absmiddle\" alt=\"{os}\"> {label}",
                    jzombie_graph::paths::indicator_url(&format!("os-{}", icon.slug)),
                ),
                None => label,
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// All card files for the graph's flagship releases, in rank order
/// (dark then light per card). The lane writes these and sweeps
/// orphans, exactly like the radar family.
pub fn render_releases_cards(graph_json: &str) -> anyhow::Result<Vec<ReleaseCardFile>> {
    let graph = Graph::from_json(graph_json)?;
    let rows = flagship_rows(&graph, Some(MAGNET_TOPN));
    let total_legs = global_legs(&rows).len();
    let mut out = vec![];
    for row in &rows {
        out.extend(card_files(row, total_legs));
    }
    Ok(out)
}

/// Demote a release's `INSTALL.md` headings two levels so it nests
/// under the fragment's own `###` drawer heading. Fence contents are
/// untouched — this shifts heading markers only, extracts nothing.
fn demote_headings(md: &str) -> String {
    let mut in_fence = false;
    let mut out = String::new();
    for line in md.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            out.push_str(line);
        } else if !in_fence && trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|c| *c == '#').count();
            let rest = &trimmed[level..];
            if rest.starts_with(' ') && level <= 4 {
                out.push_str(&"#".repeat(level + 2));
                out.push_str(rest);
            } else {
                out.push_str(line);
            }
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Render the releases fragment: card grid over the native download
/// plane (website-style release list + install drawers + foundation
/// crates). No link in this fragment points at a release asset —
/// repo, tag, `all releases`, and atom pages only, exactly like
/// zenosmosis.com's Latest binary releases.
pub fn render_releases_md(graph_json: &str) -> anyhow::Result<String> {
    let graph = Graph::from_json(graph_json)?;
    // Uncapped for the list/drawers; the card grid takes only the
    // top `MAGNET_TOPN` (same rows `render_releases_cards` writes).
    let rows = flagship_rows(&graph, None);
    if rows.is_empty() {
        return Ok(
            "## Download the tools\n\n*No flagship releases in the current sweep.*\n".to_string(),
        );
    }
    // Cards keep the ranking above; the Latest releases list
    // and its drawers re-sort by primary release date, newest
    // first (undated last, name as tiebreak).
    let card_rows = &rows[..rows.len().min(MAGNET_TOPN)];
    let total_legs = global_legs(card_rows).len();
    let mut list_rows = rows.clone();
    list_rows.sort_by(|a, b| {
        b.published
            .cmp(&a.published)
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut cards = String::new();
    for row in card_rows {
        let files = card_files(row, total_legs);
        let (dark, light) = (&files[0], &files[1]);
        let dark_url = jzombie_graph::paths::card_url(&dark.file_name);
        let light_url = jzombie_graph::paths::card_url(&light.file_name);
        cards.push_str(&format!(
            "  <a href=\"{}\">\n    <picture>\n      <source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\">\n      <source media=\"(prefers-color-scheme: light)\" srcset=\"{}\">\n      <img alt=\"{} {} — {}/{} platform legs; download from the release\" src=\"{}\" width=\"400\">\n    </picture>\n  </a>\n",
            row.release_url,
            dark_url,
            light_url,
            crate::xml_escape(&row.name),
            crate::xml_escape(&row.tag),
            leg_count(row),
            total_legs,
            light_url,
        ));
    }

    // Latest-releases list, website shape: repo link, description,
    // tag link with date, and the legs this release ships (OS logo
    // per group). All-releases/atom feeds are centered after the
    // installation drawer at the bottom of the bullet. Tag pages
    // carry assets.
    let mut list = String::new();
    for row in &list_rows {
        let legs_text = platforms_text(&row.legs);
        let date = match &row.published {
            Some(date) => format!(" · {date}"),
            None => String::new(),
        };
        let atom_url = jzombie_graph::paths::indicator_url("atom");
        list.push_str(&format!(
            "- **[{}]({})**: {}\n  - [{}]({}){date} · platforms: {}\n",
            row.name, row.url, row.blurb, row.tag, row.release_url, legs_text,
        ));
        let also_total = row
            .also_ships
            .len()
            .max(row.install_md.as_deref().map_or(0, install_md_other_count));
        if also_total > 0 {
            let shown = row.also_ships.len().min(ALSO_SHIPS_MAX);
            let mut text = row
                .also_ships
                .iter()
                .take(shown)
                .map(|entry| format!("[{}]({})", entry.label, entry.url))
                .collect::<Vec<_>>()
                .join(" · ");
            if also_total > shown {
                let more = format!("+ {} more", also_total - shown);
                text = if text.is_empty() {
                    more
                } else {
                    format!("{text} · {more}")
                };
            }
            list.push_str(&format!("  - also ships: {text}\n"));
        }
        // GitHub strips inline styles, so use a zero-height empty
        // paragraph as the spacer: Primer's block margin gives a
        // small top gap above the drawer summary (a <br> line is a
        // full line-height taller).
        let mut drawer = format!(
            "<p></p>\n<details>\n<summary>Show installation instructions for <code>{}</code> <code>{}</code></summary>\n\n",
            row.name, row.tag,
        );
        match &row.install_md {
            Some(md) => {
                drawer.push_str(&demote_headings(md));
                drawer.push('\n');
            }
            None => {
                // Zero-height spacer so the fallback text gets the
                // same small gap below the summary that headings
                // get in real install guides.
                drawer.push_str("<p></p>\n\n");
                drawer.push_str(&format!(
                    "No installation instructions ship with this release — the archives are on its [release page]({}).\n\n",
                    row.release_url,
                ));
            }
        }
        drawer.push_str("</details>\n");
        // Indented into this bullet's list item, blank line and
        // empty-paragraph spacer first so GitHub renders the drawer
        // as part of the item with a little top margin.
        list.push('\n');
        for line in drawer.lines() {
            if line.is_empty() {
                list.push('\n');
            } else {
                list.push_str(&format!("  {line}\n"));
            }
        }
        // All-releases/atom feeds centered at the bottom of this
        // bullet, after the installation drawer: a block <sub> div,
        // not a sub-bullet and not right-floated. The repo name
        // labels the group so it reads with this bullet, not the
        // next one. No blank line above it: keep it tucked under
        // the drawer.
        list.push_str(&format!(
            "  <div align=\"center\"><sub>{} · <a href=\"{}/releases\">all releases</a> · <img src=\"{}\" width=\"14\" align=\"absmiddle\" alt=\"\"> <a href=\"{}/releases.atom\">atom</a></sub></div>\n",
            crate::xml_escape(&row.name),
            row.url,
            atom_url,
            row.url,
        ));
        list.push('\n');
    }

    let mut foundation = String::new();
    let mut items = vec![];
    for node in foundation_rows(&graph) {
        let desc = node
            .description
            .as_deref()
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let desc = if desc.is_empty() {
            String::new()
        } else if desc.chars().count() > 80 {
            let head: String = desc.chars().take(80).collect();
            let cut = head.rsplit_once(' ').map(|(keep, _)| keep).unwrap_or(&head);
            format!(" — {cut}…")
        } else {
            format!(" — {desc}")
        };
        let crates = match node.homepage.as_deref() {
            Some(home) if home.contains("crates.io") => {
                format!(" ([crates.io]({home}))")
            }
            _ => String::new(),
        };
        items.push(format!(
            "- [{}](https://github.com/{}){}{crates}",
            node.name, node.id, desc
        ));
    }
    if !items.is_empty() {
        foundation = format!(
            "### Foundation\n\nRepos in this portfolio that other repos depend on. These are the projects underneath the releases above, linked to crates.io where published there.\n\n{}\n\n",
            items.join("\n")
        );
    }

    Ok(format!(
        "## Download the tools\n\n<p align=\"center\">\n{cards}</p>\n\n### Latest releases\n\n{list}{foundation}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_fixtures_are_the_only_name_filter() {
        assert!(is_temp_repo("temp-hello-world-autorelease"));
        assert!(!is_temp_repo("term-wm"));
        assert!(!is_temp_repo("temperature"));
    }

    #[test]
    fn compact_counts_abbreviate_thousands_and_millions() {
        assert_eq!(compact_count(0), "0");
        assert_eq!(compact_count(999), "999");
        assert_eq!(compact_count(1000), "1K");
        assert_eq!(compact_count(1500), "1.5K");
        assert_eq!(compact_count(34206), "34.2K");
        assert_eq!(compact_count(1_000_000), "1M");
        assert_eq!(compact_count(1_500_000), "1.5M");
    }

    #[test]
    fn os_badges_parse_and_render() {
        let badges = render_os_badges().expect("os-icons.toml parses");
        assert_eq!(badges.len(), 3);
        for (stem, svg) in &badges {
            assert!(stem.starts_with("os-"), "{stem}");
            assert!(svg.starts_with("<svg "), "{stem}");
            assert!(svg.contains("viewBox=\"0 0 24 24\""), "{stem}");
            assert!(svg.contains("<path d=\""), "{stem}");
        }
        let joined = platforms_text(&[
            Leg::from_platform("Linux x64"),
            Leg::from_platform("Linux ARM64"),
            Leg::from_platform("macOS ARM64"),
        ]);
        assert!(joined.contains("os-linux.svg"), "{joined}");
        assert!(joined.contains("Linux x64/ARM64"), "{joined}");
        assert!(joined.contains("os-macos.svg"), "{joined}");
        assert!(!joined.contains("os-windows.svg"), "{joined}");
    }

    #[test]
    fn score_weights_parse_positive() {
        let weights = load_score_weights().expect("score.toml parses");
        assert!(weights.stars > 0.0 && weights.stars.is_finite());
        assert!(weights.downloads > 0.0 && weights.downloads.is_finite());
        assert!(weights.releases > 0.0 && weights.releases.is_finite());
    }

    #[test]
    fn install_md_other_count_reads_the_declared_total() {
        assert_eq!(
            install_md_other_count("## Install x v1 (4 other binaries also available)\n"),
            4
        );
        assert_eq!(
            install_md_other_count("## Install x v1 (2 other binaries also available)\n"),
            2
        );
        assert_eq!(
            install_md_other_count("## Install x v1\n\nno others here\n"),
            0
        );
        assert_eq!(install_md_other_count(""), 0);
    }

    #[test]
    fn wrap_never_exceeds_line_budget() {
        let lines = wrap_words(
            "one two three four five six seven eight nine ten eleven twelve",
            12,
            2,
        );
        assert!(lines.len() <= 2);
        assert!(lines.iter().all(|l| l.chars().count() <= 12), "{lines:?}");
        assert!(lines.last().expect("lines").ends_with('…'));
    }
}
