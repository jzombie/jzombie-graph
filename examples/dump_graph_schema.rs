//! Regenerate `schemas/portfolio-graph.v<version>.json` from the
//! in-code spec. Run explicitly after changing `Graph::table_schema()`:
//!
//! ```sh
//! cargo run --example dump_graph_schema
//! ```
//!
//! Then commit the dumped file. (An example, not a test: test runs
//! must never mutate the source tree; the committed file is drift-gated
//! by `seal_schema_matches_committed_asset` in
//! `tests/snapshot_graph.rs`.)

use jzombie_graph::graph::Graph;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
    schema_seal::dump_specs_to_dir(&[Graph::table_schema()], &dir)?;
    Ok(())
}
