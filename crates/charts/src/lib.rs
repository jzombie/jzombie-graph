//! Chart renderers for jzombie-graph JSON.
//!
//! Kept surface: the top-languages strip (pure-Rust SVG, like the
//! magnet cards), section fragments, and the footer line. The
//! magnet release cards live in [`magnet`]; everything renders via
//! Rust string building — no templating engine round-trip.
//! Path knowledge lives once, in `paths::` constants.

use indoc::formatdoc;

pub mod magnet;
pub mod palette;

pub(crate) fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub(crate) fn f1(x: f64) -> String {
    format!("{x:.1}")
}

/// Series key: tag text before the first ASCII digit (`qemu-v11.1.4`
/// -> `qemu-v`, `drivers-20261207` -> `drivers-`, `v0.49.0-alpha` ->
/// `v`). Digit-leading tags share the empty key — unprefixed versions
/// of one product. Newest sample per key wins, sample order kept.
pub(crate) fn release_series_key(tag: &str) -> &str {
    let idx = tag.find(|c: char| c.is_ascii_digit()).unwrap_or(tag.len());
    &tag[..idx]
}

/// Linguist language colors for a language dot; unknown maps to the
/// same `#333` fallback the reference uses. Public so language pills
/// wear exactly the colors the top-languages strip uses — one source.
/// Values track current linguist `languages.yml` (C# is purple
/// `#7355dd`, CSS `#663399`, Go Template rides Go).
pub fn lang_color(lang: &str) -> &'static str {
    match lang {
        "Rust" => "#dea584",
        // Lightened from linguist #3178c6: Python's #3572A5 sits next to
        // it at similar shares, and the two blues were indistinguishable.
        "TypeScript" => "#4FA3D1",
        "JavaScript" => "#f1e05a",
        "Python" => "#3572A5",
        "Shell" => "#89e051",
        "CSS" => "#663399",
        "HTML" => "#e34c26",
        "Dockerfile" => "#384d54",
        "Go" => "#00ADD8",
        "Go Template" => "#00ADD8",
        "Java" => "#b07219",
        "Kotlin" => "#A97BFF",
        "Swift" => "#F05138",
        "C" => "#555555",
        "C++" => "#f34b7d",
        "C#" => "#7355dd",
        "Ruby" => "#701516",
        "PHP" => "#4F5D95",
        "Lua" => "#000080",
        "Vim script" => "#199f4b",
        "Batchfile" => "#C1F12E",
        "Makefile" => "#427819",
        "PowerShell" => "#012456",
        "Perl" => "#0298c3",
        "Objective-C" => "#438eff",
        "Jupyter Notebook" => "#DA5B0B",
        "Fortran" => "#4d41b1",
        "Gherkin" => "#5B2063",
        "Less" => "#1d365d",
        "Svelte" => "#ff3e00",
        _ => "#333",
    }
}

/// Estimated 12px Segoe UI advance, for footer item spacing. The
/// reference measures real glyphs; estimation keeps Rust side-only.
fn est_w(s: &str) -> f64 {
    s.chars().count() as f64 * 6.6
}

/// Cache-bust token for chart URLs: the sweep timestamp, so
/// GitHub's image proxy refetches after every nightly rebuild
/// instead of serving stale bytes.
pub fn bust_token(graph_json: &str) -> anyhow::Result<String> {
    let graph = jzombie_graph::graph::Graph::from_json(graph_json)?;
    Ok(graph.generated_at.format("%Y%m%d%H%M").to_string())
}

/// Top languages strip: repo counts by detected language, own-work
/// non-private repos only. Unknown-language repos stay out entirely —
/// no "Unspecified" slot, same rule as the pin footers. Top-6 plus an
/// Other rollup when the tail is non-empty.
const LANG_TOPN: usize = 6;
/// Misc bucket gray: the shared secondary gray, not a language color.
const LANG_OTHER: &str = "#9198a1";
const LANG_W: f64 = 800.0;
const LANG_H: f64 = 56.0;
const LANG_X0: f64 = 16.0;
const LANG_TRACK: f64 = 768.0;

/// Language rows: `(language, repos, share)` sorted by repos desc, name
/// asc; the tail past `LANG_TOPN` rolls into `Other`.
fn language_shares(graph_json: &str) -> anyhow::Result<Vec<(String, u32, f32)>> {
    let graph = jzombie_graph::graph::Graph::from_json(graph_json)?;
    let mut counts: std::collections::BTreeMap<&str, u32> = std::collections::BTreeMap::new();
    for n in graph
        .nodes
        .iter()
        .filter(|nd| !nd.private && jzombie_graph::graph::is_own_work(nd))
    {
        if let Some(lang) = n.language.as_deref() {
            *counts.entry(lang).or_default() += 1;
        }
    }
    let mut ranked: Vec<(&str, u32)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let total: u32 = ranked.iter().map(|(_, c)| c).sum();
    if total == 0 {
        return Ok(vec![]);
    }
    let mut rows: Vec<(String, u32, f32)> = ranked
        .iter()
        .take(LANG_TOPN)
        .map(|(l, c)| ((*l).to_string(), *c, *c as f32 / total as f32))
        .collect();
    let rest: u32 = ranked.iter().skip(LANG_TOPN).map(|(_, c)| c).sum();
    if rest > 0 {
        rows.push(("Other".to_string(), rest, rest as f32 / total as f32));
    }
    Ok(rows)
}

/// Render the top-languages strip: one rounded bar, segments pro-rata
/// repo counts, legend with shares. Pure-Rust markup (no engine round
/// trip — the layout is arithmetic, fully unit-testable).
pub fn render_languages_svg(graph_json: &str) -> anyhow::Result<String> {
    let rows = language_shares(graph_json)?;
    let family = palette::family();
    if rows.is_empty() {
        return Ok(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" role=\"img\" font-family=\"{family}\"><title>Top languages</title><text x=\"16\" y=\"34\" font-size=\"14\" fill=\"{muted}\">No language data in scope</text></svg>",
            W = f1(LANG_W),
            H = f1(LANG_H),
            muted = palette::muted(),
        ));
    }
    let mut x = LANG_X0;
    let mut segs = String::new();
    for (lang, _, share) in &rows {
        let w = *share as f64 * LANG_TRACK;
        let color = if lang == "Other" {
            LANG_OTHER.to_string()
        } else {
            lang_color(lang).to_string()
        };
        segs.push_str(&format!(
            "<rect x=\"{}\" y=\"16\" width=\"{}\" height=\"12\" fill=\"{color}\"/>",
            f1(x),
            f1(w),
        ));
        x += w;
    }
    let mut lx = LANG_X0;
    let mut legend = String::new();
    for (lang, _, share) in &rows {
        let label = format!("{lang} {:.1}%", share * 100.0);
        let color = if lang == "Other" {
            LANG_OTHER.to_string()
        } else {
            lang_color(lang).to_string()
        };
        legend.push_str(&format!(
            "<circle cx=\"{}\" cy=\"40\" r=\"5\" fill=\"{color}\"/><text x=\"{}\" y=\"44\" font-size=\"11\" fill=\"#9198a1\">{label}</text>",
            f1(lx + 5.0),
            f1(lx + 14.0),
        ));
        lx += 14.0 + est_w(&label) + 18.0;
    }
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" role=\"img\" font-family=\"{family}\"><title>Top languages</title><clipPath id=\"langclip\"><rect x=\"{X}\" y=\"16\" width=\"{T}\" height=\"12\" rx=\"6\"/></clipPath><g clip-path=\"url(#langclip)\">{segs}</g>{legend}</svg>",
        W = f1(LANG_W),
        H = f1(LANG_H),
        X = f1(LANG_X0),
        T = f1(LANG_TRACK),
    ))
}

pub fn render_languages_md(graph_json: &str) -> anyhow::Result<String> {
    let bust = bust_token(graph_json)?;
    Ok(formatdoc! {
        r#"
        ## Top languages

        [![languages]({})]({})

        <sub>Share of portfolio repos by detected language; repos without one stay out.</sub>
        "#,
        jzombie_graph::paths::chart_url(jzombie_graph::paths::LANGUAGES_FILE, &bust),
        jzombie_graph::paths::REPOS_URL,
    })
}

/// Footer fragment: credit plus the sweep timestamp, so the bottom of
/// the page always names when the dashboard was last rebuilt.
pub fn render_footer_md(graph_json: &str) -> anyhow::Result<String> {
    let graph = jzombie_graph::graph::Graph::from_json(graph_json)?;
    Ok(formatdoc! {
        r#"
        <sub>Charts rendered with [OxDock](https://github.com/jzombie/rust-oxdock); data generated by [jzombie-graph](https://github.com/jzombie/jzombie-graph) · updated {}.</sub>
        "#,
        graph.generated_at.format("%Y-%m-%dT%H:%MZ"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_escape_xml() {
        // Repo names can't contain these, but the emitter must be safe anyway.
        assert_eq!(xml_escape("a&b<c>"), "a&amp;b&lt;c&gt;");
        assert_eq!(f1(12.345), "12.3");
    }

    #[test]
    fn release_series_key_splits_title_lines() {
        assert_eq!(release_series_key("qemu-v11.1.4"), "qemu-v");
        assert_eq!(release_series_key("drivers-20261207"), "drivers-");
        assert_eq!(release_series_key("wimlib-v1.14.5-54"), "wimlib-v");
        // Single-line repos collapse: every versioned tag shares `v`.
        assert_eq!(release_series_key("v0.49.0-alpha"), "v");
        assert_eq!(release_series_key("v0.48.0-alpha"), "v");
    }

    #[test]
    fn token_set_matches_style_oxfile() {
        let mut names: Vec<&str> = super::palette::token_names();
        names.sort_unstable();
        assert_eq!(
            names,
            vec![
                "cat3",
                "cat4",
                "cat5",
                "cat6",
                "cat7",
                "cooling",
                "dim",
                "dormant",
                "family",
                "heating",
                "ink",
                "ink_on_bar",
                "portfolio_bar",
                "steady",
            ]
        );
    }
}
