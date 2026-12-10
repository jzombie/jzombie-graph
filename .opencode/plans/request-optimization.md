# Request Optimization — stateless (sidecar abandoned)

## Decision
Drop cross-run cache (`sweep_state.rs`, watermarks, decay, poison guards).
Keep single-run stateless cuts only. 320–400 calls/sweep fits 5000/hr PAT
and 1000/hr GITHUB_TOKEN; stateful saves ~300 calls/day at high complexity cost.

## Kept (this diff)
- `src/github.rs`: `raw` no-retry client for blind `file_content`/
  `repo_languages` probes (404 = 1 call). `TreeListing.{oids,sizes}` +
  `blob_batch` (1 GraphQL/repo, `<=25` oids AND `<=512 KiB` aggregate per
  call, `isBinary`/`isTruncated` aware, no `byteSize`). `BlobFetch::{Text,
  Binary, Missing}` — `Binary` skips REST, only `Missing` retries via
  `git_blob`. `git_blob` (`GET /git/blobs/{oid}`, base64, ~100 MB cap) via
  retried `http`, decode failure => `Ok(None)`. `>128 KiB` blobs pre-split
  straight to `git_blob`. `langs` folded into velocity query +
  `parse_languages`. No `list_dir`. `branch_sha` retained as rare fallback
  (0 calls happy path; 1 call when velocity omits the default branch).
- `src/pipeline.rs`: delete `collect_providers` second pass. Phase-1 fetch
  (velocity + tree + size-packed blob batches + per-`Missing` `git_blob` +
  tree-gated CI + fork `ahead_by`), in-memory `providers_from_blobs`
  (uncapped members, `package_name` direct, no dep-parse gate), Phase-2 pure
  edge build from `blobs` map. Strict gating: empty SHA/tree => empty blobs,
  0 blind 404s. `.rs` prefetch gated on `Cargo.toml` (phantom-dep use-sites
  only), `.go` on `go.mod` (`package main` scan; other ecosystems declare
  binaries in manifests). Workflows via tree prefix scan, YAML-only
  (`is_workflow_path`); `has_ci_workflows` uses the same predicate so a bare
  `README.md` never triggers CI calls. Shared caps/selectors
  (`select_member/workflow/rs/go`) + single truncation digest in Phase-1.
- Budget: ~4/repo typical, ~(3+1+R) worst for workflow repos. No `.cache/`,
  no nightly.yml changes, no `--force-full`.

## Explicitly dropped
Sidecar file, watermarks, `is_clean`, decay, soft-failure commit gates,
`prune_to_enumeration`, release-asset streaming, per-lane dirty merging.
