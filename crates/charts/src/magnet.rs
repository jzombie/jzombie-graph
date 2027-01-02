//! Magnet section: release cards + native download plane.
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
use std::collections::BTreeSet;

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
    fn new(os_rank: u8, os: &str, arch_rank: u8, arch: &str) -> Self {
        Self {
            os_rank,
            arch_rank,
            label: format!("{os} {arch}"),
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
/// not a repo list — the graph picks which repos fill it.
const MAGNET_TOPN: usize = 6;
/// Foundation rows under the drawers, same rule.
const FOUNDATION_TOPN: usize = 7;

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
    /// A `SHA256SUMS*` asset rides this release (card pill only;
    /// the file itself is reached from the release page, like the
    /// website does).
    has_checksums: bool,
    /// The release's own `INSTALL.md` text, verbatim from the
    /// graph. `None` when the release ships none — the drawer
    /// then links the tag page instead of inventing a guide.
    install_md: Option<String>,
    /// Newest tag of each *other* release series (qemu's wimlib /
    /// drivers streams), `(tag, release url)`.
    other_series: Vec<(String, String)>,
}

/// Test-fixture repos (`temp-*` in the sweep) never lead a storefront.
/// The name carries the intent in the graph itself; nothing about a
/// real repo is listed anywhere.
fn is_temp_repo(name: &str) -> bool {
    name.starts_with("temp-")
}

/// Extract a platform leg from an asset file name in the graph:
/// an OS token (linux / macos|darwin / windows|win) crossed with an
/// arch token (x86_64|x64|amd64, aarch64|arm64|clangarm64).
/// `None` for anything that is not a binary archive naming both —
/// installers, checksums, build-info and docs never become a leg,
/// and an archive naming neither token is left unmapped rather
/// than guessed at.
fn leg_of_asset(name: &str) -> Option<Leg> {
    let lower = name.to_lowercase();
    let binary = [".tar.gz", ".tar.xz", ".tgz", ".tar", ".zip", ".7z"]
        .iter()
        .any(|ext| lower.ends_with(ext));
    if !binary {
        return None;
    }
    let arch =
        if lower.contains("aarch64") || lower.contains("arm64") || lower.contains("clangarm64") {
            Some((1, "ARM64"))
        } else if lower.contains("x86_64") || lower.contains("x64") || lower.contains("amd64") {
            Some((0, "x64"))
        } else {
            None
        }?;
    let (os_rank, os) = if lower.contains("linux") {
        (0, "Linux")
    } else if lower.contains("macos") || lower.contains("apple-darwin") || lower.contains("darwin")
    {
        (1, "macOS")
    } else if lower.contains("windows") || lower.contains("-win-") || lower.starts_with("win-") {
        (2, "Windows")
    } else {
        return None;
    };
    Some(Leg::new(os_rank, os, arch.0, arch.1))
}

/// The release a flagship card leads with: newest sampled non-draft
/// carrying at least one binary leg asset. Multi-stream repos
/// (qemu-v* / wimlib-v* / drivers-*) sample newest-first, so the
/// first match is the flagship stream; the rest ride `other_series`.
fn primary_release(node: &Node) -> Option<&RecentRelease> {
    node.recent_releases
        .iter()
        .find(|r| !r.is_draft && r.assets.iter().any(|a| leg_of_asset(&a.name).is_some()))
}

/// Flagship rows, ranked purely from the graph: dependence fan-in
/// (portfolio repos that lean on it) first — load-bearing beats
/// loud — then release count, then name for determinism. Accents
/// cycle the shared palette by rank; blurbs are the nodes' own
/// descriptions. `temp-*` fixtures and repos without a binary
/// release never qualify.
fn flagship_rows(graph: &Graph) -> Vec<FlagshipRow> {
    let fan_in = graph.node_fan_in();
    let mut candidates: Vec<(&Node, &RecentRelease)> = graph
        .nodes
        .iter()
        .filter(|nd| !nd.private && !nd.fork && !is_temp_repo(&nd.name))
        .filter_map(|nd| primary_release(nd).map(|r| (nd, r)))
        .collect();
    candidates.sort_by(|(a, _), (b, _)| {
        let fan = |n: &Node| fan_in.get(n.id.as_str()).copied().unwrap_or(0);
        fan(b)
            .cmp(&fan(a))
            .then_with(|| b.releases_total.cmp(&a.releases_total))
            .then_with(|| a.name.cmp(&b.name))
    });
    candidates.truncate(MAGNET_TOPN);

    candidates
        .iter()
        .enumerate()
        .map(|(rank, (node, release))| {
            let mut legs: Vec<Leg> = vec![];
            for asset in &release.assets {
                if let Some(leg) = leg_of_asset(&asset.name)
                    && !legs.contains(&leg)
                {
                    legs.push(leg);
                }
            }
            legs.sort();
            let has_checksums = release
                .assets
                .iter()
                .any(|a| a.name.to_lowercase().starts_with("sha256sums"));
            let release_url = release.url.clone().unwrap_or_else(|| {
                format!(
                    "https://github.com/{}/releases/tag/{}",
                    node.id, release.tag_name
                )
            });
            let mut seen_series = BTreeSet::new();
            seen_series.insert(crate::release_series_key(&release.tag_name).to_string());
            let mut other_series = vec![];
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
                    other_series.push((other.tag_name.clone(), url));
                }
                if other_series.len() >= 3 {
                    break;
                }
            }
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
                has_checksums,
                install_md: release
                    .install_md
                    .clone()
                    .filter(|md| !md.trim().is_empty()),
                other_series,
            }
        })
        .collect()
}

/// Foundation rows: depended-upon portfolio repos that did not make
/// the flagship cut — fan-in first, stars only as a tiebreak, name
/// last. No counts print; the rows are just links with the node's
/// own description and homepage when the graph carries one.
fn foundation_rows<'g>(graph: &'g Graph, flagship_ids: &BTreeSet<String>) -> Vec<&'g Node> {
    let fan_in = graph.node_fan_in();
    let mut rows: Vec<&Node> = graph
        .nodes
        .iter()
        .filter(|nd| {
            !nd.private
                && !nd.fork
                && !is_temp_repo(&nd.name)
                && !flagship_ids.contains(nd.id.as_str())
                && fan_in.get(nd.id.as_str()).copied().unwrap_or(0) > 0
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
fn render_card(row: &FlagshipRow, theme: &Theme, total_legs: usize) -> String {
    let mut pills = String::new();
    let mut px = 16.0;
    let legs_text = format!("{}/{} platforms", leg_count(row), total_legs);
    let (svg, w) = pill(px, 102.0, &legs_text, theme, &row.accent, 11.0, false);
    pills.push_str(&svg);
    px += w + 8.0;
    if row.has_checksums {
        let (svg, w) = pill(px, 102.0, "SHA256SUMS", theme, &row.accent, 11.0, false);
        pills.push_str(&svg);
        px += w + 8.0;
    }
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
    let footer = match &row.published {
        Some(date) => format!("{} · {}", row.id, date),
        None => row.id.clone(),
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {CARD_W} {CARD_H}\" width=\"{CARD_W}\" height=\"{CARD_H}\" role=\"img\" font-family=\"{CARD_FONT}\"><title>{} {}</title><clipPath id=\"cardclip\"><rect x=\"0\" y=\"0\" width=\"{CARD_W}\" height=\"{CARD_H}\" rx=\"10\"/></clipPath><g clip-path=\"url(#cardclip)\"><rect x=\"0\" y=\"0\" width=\"{CARD_W}\" height=\"{CARD_H}\" fill=\"{}\"/><rect x=\"0\" y=\"0\" width=\"{CARD_W}\" height=\"6\" fill=\"{}\"/></g><rect x=\"0.5\" y=\"0.5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"none\" stroke=\"{}\"/><text x=\"16\" y=\"36\" font-size=\"17\" font-weight=\"700\" font-family=\"{CARD_FONT}\" fill=\"{}\">{}</text><g font-family=\"{CARD_MONO}\"><rect x=\"{}\" y=\"16\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"{}\" fill-opacity=\"0.15\" stroke=\"{}\"/><text x=\"{}\" y=\"31.5\" text-anchor=\"middle\" font-size=\"11\" fill=\"{}\">{}</text></g>{blurb_svg}{pills}<text x=\"16\" y=\"140\" font-size=\"11\" font-family=\"{CARD_MONO}\" fill=\"{}\">{}</text></svg>",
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
        theme.muted,
        crate::xml_escape(&footer),
    )
}

fn hash8(s: &str) -> String {
    let digest = Sha256::digest(s.as_bytes());
    digest[..4].iter().map(|b| format!("{b:02x}")).collect()
}

/// One generated card file: hashed on-disk name + SVG bytes.
#[derive(Debug, Clone)]
pub struct MagnetCardFile {
    pub file_name: String,
    pub svg: String,
}

fn card_files(row: &FlagshipRow, total_legs: usize) -> Vec<MagnetCardFile> {
    let stem = jzombie_graph::paths::radar_stem(&row.id);
    [DARK, LIGHT]
        .iter()
        .map(|theme| {
            let svg = render_card(row, theme, total_legs);
            MagnetCardFile {
                file_name: format!("{stem}-{}-{}.svg", theme.file_tag, hash8(&svg)),
                svg,
            }
        })
        .collect()
}

/// All card files for the graph's flagship releases, in rank order
/// (dark then light per card). The lane writes these and sweeps
/// orphans, exactly like the radar family.
pub fn render_magnet_cards(graph_json: &str) -> anyhow::Result<Vec<MagnetCardFile>> {
    let graph = Graph::from_json(graph_json)?;
    let rows = flagship_rows(&graph);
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

/// Render the magnet fragment: card grid over the native download
/// plane (website-style release list + install drawers + foundation
/// crates). No link in this fragment points at a release asset —
/// repo, tag, `all releases`, and atom pages only, exactly like
/// zenosmosis.com's Latest binary releases.
pub fn render_magnet_md(graph_json: &str) -> anyhow::Result<String> {
    let graph = Graph::from_json(graph_json)?;
    let rows = flagship_rows(&graph);
    if rows.is_empty() {
        return Ok(
            "## Download the tools\n\n*No flagship releases in the current sweep.*\n".to_string(),
        );
    }
    let flagship_ids: BTreeSet<String> = rows.iter().map(|r| r.id.clone()).collect();
    let legs_union = global_legs(&rows);
    let total_legs = legs_union.len();

    let mut cards = String::new();
    for row in &rows {
        let files = card_files(row, total_legs);
        let (dark, light) = (&files[0], &files[1]);
        let dark_url = jzombie_graph::paths::card_url(&dark.file_name);
        let light_url = jzombie_graph::paths::card_url(&light.file_name);
        let verified = if row.has_checksums {
            ", SHA256SUMS verified"
        } else {
            ""
        };
        cards.push_str(&format!(
            "  <a href=\"{}\">\n    <picture>\n      <source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\">\n      <source media=\"(prefers-color-scheme: light)\" srcset=\"{}\">\n      <img alt=\"{} {} — {}/{} platform legs{}; download from the release\" src=\"{}\" width=\"400\">\n    </picture>\n  </a>\n",
            row.release_url,
            dark_url,
            light_url,
            crate::xml_escape(&row.name),
            crate::xml_escape(&row.tag),
            leg_count(row),
            total_legs,
            verified,
            light_url,
        ));
    }

    // Latest-releases list, website shape: repo link, description,
    // tag link with date, the legs this release ships (text only),
    // all-releases and atom links. Tag pages carry the assets.
    let mut list = String::new();
    for row in &rows {
        let legs_text: Vec<&str> = row.legs.iter().map(|leg| leg.label.as_str()).collect();
        let date = match &row.published {
            Some(date) => format!(" · {date}"),
            None => String::new(),
        };
        list.push_str(&format!(
            "- **[{}]({})**: {}\n  - [{}]({}){date} · platforms: {}\n  - [all releases]({}/releases) · [atom]({}/releases.atom)\n",
            row.name,
            row.url,
            row.blurb,
            row.tag,
            row.release_url,
            legs_text.join(" · "),
            row.url,
            row.url,
        ));
        if !row.other_series.is_empty() {
            let links: Vec<String> = row
                .other_series
                .iter()
                .map(|(tag, url)| format!("[{tag}]({url})"))
                .collect();
            list.push_str(&format!("  - also: {}\n", links.join(" · ")));
        }
    }
    list.push('\n');

    let mut drawers = String::new();
    for row in &rows {
        drawers.push_str(&format!(
            "<details>\n<summary><code>{}</code> <code>{}</code> — install &amp; verify</summary>\n\n",
            row.name, row.tag,
        ));
        match &row.install_md {
            Some(md) => {
                drawers.push_str(&demote_headings(md));
                drawers.push('\n');
            }
            None => {
                drawers.push_str(&format!(
                    "No install guide ships with this release — the archives are on its [release page]({}).\n\n",
                    row.release_url,
                ));
            }
        }
        if row.has_checksums {
            drawers.push_str(
                "Verify downloads against the checksums file attached to the release.\n\n",
            );
        }
        drawers.push_str("</details>\n\n");
    }

    let mut foundation = String::new();
    let mut items = vec![];
    for node in foundation_rows(&graph, &flagship_ids) {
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
        foundation = format!("### Foundation crates\n\n{}\n\n", items.join("\n"));
    }

    Ok(format!(
        "## Download the tools\n\nLatest binary releases — each tag links its release page, where the archives and checksums live; install guides expand below.\n\n<p align=\"center\">\n{cards}</p>\n\n### Latest releases\n\n{list}{drawers}{foundation}"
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
    fn leg_extraction_covers_rust_and_qemu_naming() {
        let label = |name: &str| leg_of_asset(name).map(|leg| leg.label);
        assert_eq!(
            label("oxdock-x86_64-unknown-linux-musl.tar.gz").as_deref(),
            Some("Linux x64")
        );
        assert_eq!(
            label("oxdock-aarch64-apple-darwin.tar.gz").as_deref(),
            Some("macOS ARM64")
        );
        assert_eq!(
            label("oxdock-aarch64-pc-windows-msvc.tar.gz").as_deref(),
            Some("Windows ARM64")
        );
        assert_eq!(
            label("qemu-portable-linux-x86_64-11.2.0.tar.xz").as_deref(),
            Some("Linux x64")
        );
        assert_eq!(
            label("qemu-portable-macos-arm64-11.2.0.tar.gz").as_deref(),
            Some("macOS ARM64")
        );
        assert_eq!(
            label("qemu-portable-win-x64-UCRT64-11.2.0.zip").as_deref(),
            Some("Windows x64")
        );
        assert_eq!(
            label("qemu-portable-win-arm64-CLANGARM64-11.2.0.zip").as_deref(),
            Some("Windows ARM64")
        );
        // A leg nobody declared: macOS x64 is extracted from the
        // asset name alone, no list entry required.
        assert_eq!(
            label("tool-x86_64-apple-darwin.tar.gz").as_deref(),
            Some("macOS x64")
        );
        // Non-binaries never become a leg.
        assert_eq!(leg_of_asset("SHA256SUMS"), None);
        assert_eq!(leg_of_asset("SHA256SUMS.txt"), None);
        assert_eq!(leg_of_asset("install.sh"), None);
        assert_eq!(leg_of_asset("BUILD-INFO-linux-x64.txt"), None);
        assert_eq!(leg_of_asset("tool.tar.gz"), None);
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
