//! `charts` binary: languages strip + releases cards out.
//!
//! One artifact family per invocation — no bundles, no sequencing.
//! The lanes own order (`BUILD_PROOF_INPUTS` runs languages, then
//! releases); this binary only computes. Input is always the
//! `paths::graph_json` working copy (single source, never a
//! duplicated path).

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "charts", about = "Chart renderers for jzombie-graph JSON")]
struct Cli {
    /// Which artifact to render. No default — say what you want.
    #[arg(long, value_enum)]
    chart: Chart,

    /// Input graph JSON file. Defaults to the standard working copy.
    #[arg(long)]
    input: Option<PathBuf>,

    /// Write to file instead of stdout (languages only; releases
    /// writes its fixed family + fragment paths).
    #[arg(long)]
    output: Option<PathBuf>,

    /// Print to stdout even though the lane has a default file path
    /// (languages only; releases has no stdout mode).
    #[arg(long, default_value_t = false)]
    stdout: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, clap::ValueEnum)]
enum Chart {
    Languages,
    Releases,
}

/// Release cards + OS badges: badges first (the fragment embeds
/// them), then hashed card pairs, sweeping orphaned hashes —
/// write first, sweep second, so an interrupted run never leaves
/// the fragment pointing at a deleted file.
fn write_releases_cards(text: &str) -> anyhow::Result<()> {
    let mut badges = charts::releases::render_os_badges()?;
    badges.extend(charts::releases::render_link_badges()?);
    for (stem, svg) in &badges {
        let dest = jzombie_graph::paths::indicator_badge(stem);
        jzombie_graph::output::write_file(std::path::Path::new(&dest), svg)?;
    }
    eprintln!("indicator badges: {} files", badges.len());
    let cards = charts::releases::render_releases_cards(text)?;
    let mut keep = std::collections::BTreeSet::new();
    for card in &cards {
        let dest = jzombie_graph::paths::card_file(&card.file_name);
        jzombie_graph::output::write_file(std::path::Path::new(&dest), &card.svg)?;
        keep.insert(card.file_name.clone());
    }
    let dir = std::path::Path::new(jzombie_graph::paths::CARDS_DIR);
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(".svg") && !keep.contains(name.as_ref()) {
                std::fs::remove_file(entry.path())?;
            }
        }
    }
    eprintln!(
        "releases cards: {} files in {}",
        cards.len(),
        jzombie_graph::paths::CARDS_DIR
    );
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    let input = cli
        .input
        .unwrap_or_else(|| PathBuf::from(jzombie_graph::paths::graph_json()));
    let text = match std::fs::read_to_string(&input) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("reading {}: {e}", input.display());
            std::process::exit(1);
        }
    };

    // Releases writes the card family plus its fragment — hashed
    // filenames, so the fragment must render from the same sweep
    // the cards were written from. Fixed layout.
    if cli.chart == Chart::Releases {
        if cli.stdout || cli.output.is_some() {
            eprintln!("--chart releases writes the card family + fragment; no --stdout/--output");
            std::process::exit(1);
        }
        if let Err(e) = write_releases_cards(&text) {
            eprintln!("render error: {e:#}");
            std::process::exit(1);
        }
        let md = match charts::releases::render_releases_md(&text) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("render error: {e:#}");
                std::process::exit(1);
            }
        };
        let dest = jzombie_graph::paths::releases_fragment();
        if let Err(e) = jzombie_graph::output::write_file(std::path::Path::new(&dest), &md) {
            eprintln!("writing {dest}: {e:#}");
            std::process::exit(1);
        }
        return;
    }

    // Languages: strip SVG (stdout/file per flags), plus its
    // section fragment whenever writing to the fixed path.
    let svg = match charts::render_languages_svg(&text) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("render error: {e:#}");
            std::process::exit(1);
        }
    };
    if cli.stdout {
        print!("{svg}");
        return;
    }
    let dest = cli
        .output
        .unwrap_or_else(|| PathBuf::from(jzombie_graph::paths::languages_svg()));
    if let Err(e) = jzombie_graph::output::write_file(&dest, &svg) {
        eprintln!("writing {}: {e:#}", dest.display());
        std::process::exit(1);
    }
    // Section fragment carries the same bust token as the chart,
    // so the assembled page refetches the SVG after every rebuild.
    match charts::render_languages_md(&text) {
        Ok(md) => {
            let rel = jzombie_graph::paths::languages_fragment();
            if let Err(e) = jzombie_graph::output::write_file(std::path::Path::new(&rel), &md) {
                eprintln!("writing {rel}: {e:#}");
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("render error: {e:#}");
            std::process::exit(1);
        }
    }
}
