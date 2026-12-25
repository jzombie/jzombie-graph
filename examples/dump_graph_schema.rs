//! Regenerate `schemas/portfolio-graph.schema.json` from the in-code
//! spec (rolling name: no version in the filename). Run explicitly
//! after changing `Graph::table_schema()`:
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
    // Rolling: schema-seal writes the stable `portfolio-graph.schema.json`
    // and prunes any versioned `portfolio-graph.v<old>.json` files.
    schema_seal::dump_specs_to_dir(&[Graph::table_schema()], &dir, true)?;
    Ok(())
}
