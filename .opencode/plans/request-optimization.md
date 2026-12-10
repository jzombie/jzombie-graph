# Request Optimization Plan — jzombie-graph sweep (v6 PASS)

## 0. Status

v5 PASS with 4 boundary invariants locked. This v6 adds 3 execution guardrails for coding. No code changed yet.

## 1. Baseline

* `src/pipeline.rs:204-240`: `~30 typical, ~99 worst/repo` x 80.
* Transport `src/github.rs:262-271` retries inside middleware; count below it (Phase 0 v2 stays).
* `VELOCITY_QUERY_TEMPLATE src/github.rs:663-731` timeout risk stays — split by concern, not by day (v2 §6 stays, as amended below).

## 2. Phase 0 — Telemetry (unchanged from v2)

Inner middleware AFTER DriveThrottleBackoff, `(EndpointCategory,StatusCode,AttemptIndex)` + `x-ratelimit-remaining` + GraphQL `rateLimit`. Mock-server 1-vs-4 test.

## 3. Phase 1 — Zero-404 + 403 predicate + truncated guard + force-full + CI persistence (Directives 2+4 partial)

* Gate EVERY lookup vs `tree_set` from `/git/trees/{commit_oid}?recursive=1` (`src/github.rs:343-365`). Delete `list_dir` entirely; prefix-scan `tree_set`.
* Retry `429,500,502,503,504`, `403` ONLY if `retry-after` present or `x-ratelimit-remaining==0`. Else 0 retries.
* `truncated` guardrail: check `truncated` on every recursive tree. If `true`, structured warn + fallback to non-recursive `/git/trees` traversal for target dirs or explicit tree-less resolution for that repo. NEVER treat truncated `tree_set` as exhaustive.
* Retain `--force-full`: bypass `.cache/sweep-state-v1.json` reads, still write fresh state on clean completion. Write sidecar atomically via temp-file + `rename`.
* NEW — persist sidecar in CI: add `.cache/` to `.gitignore` (never committed), add `actions/cache` restore/save in `.github/workflows/nightly.yml` keyed `sweep-state-v1-${{ github.run_id }}` with `restore-keys: sweep-state-v1-`, save on clean exit 0 even when `data/portfolio-graph.json` has zero diff, NEVER save on abort (`velocity_blackout`, rate-limit exhaustion, non-zero exit). Without this every nightly on ephemeral runners is a cold full ~80-repo sweep + risks committing sidecar or poisoning cache with partial state.

## 4. Phase 2 — Single pass + sidecar + correct watermarks (Directives 2+3+4)

* Explicit: DELETE `collect_providers()` (`src/pipeline.rs:82-150`). Single per-repo pass emits `(ProvidedPackages, UnresolvedDependencies)` into Layer A, then global in-memory edge linker across all 80 repos EVERY sweep.
* Sidecar `.cache/sweep-state-v1.json` keyed `(cache_format_version, extractor_version)`, never in `data/portfolio-graph.json`.
* Preflight `batch_repo_watermarks` (20 repos/query = 4 GraphQL):
  - `description homepageUrl isEmpty isArchived isFork pushedAt updatedAt`
  - `defaultBranchRef{name target{oid ...on Commit{tree{oid}}}}`
  - `parent{nameWithOwner defaultBranchRef{name target{oid}}}`
  - `issues(first:1,orderBy:{field:UPDATED_AT,direction:DESC}){totalCount nodes{updatedAt}}`
  - `pullRequests(first:1,orderBy:{field:UPDATED_AT,direction:DESC}){totalCount nodes{updatedAt}}`
  - `releases(first:5,orderBy:{field:CREATED_AT,direction:DESC}){totalCount nodes{tagName updatedAt releaseAssets(first:20){totalCount nodes{databaseId name size updatedAt}}}}`
  - Empty/unborn guard: if `isEmpty==true` or `defaultBranchRef==null`, skip `/git/trees`, blob batch, `refs/heads/` (0 follow-ups), record empty Layer A/B entry keyed to null-ref state. Never treat as error.
  - Sweep-mode scoping: full `--user` prunes sidecar entries absent from live enumeration BEFORE global edge link (deleted/transferred repos cannot export `ProvidedPackages`). Partial `--repos` merges updated entries WITHOUT evicting unselected, and emitted `data/portfolio-graph.json` nodes/edges are restricted STRICTLY to the requested `--repos` slice (never emit all cached repos).
  - Rationale: `ReleaseOrderField` allows ONLY `CREATED_AT|NAME`. Use `first:5/CREATED_AT` so tag-edit / asset-replace on prior tag still surfaces + catches async asset-upload race. `totalCount` detects deletions. `description/homepageUrl/isArchived` here (not Layer C) so repo-scalar edits apply every sweep at ~0 point cost. Select `databaseId+size`, NOT `downloadUrl`: `downloadUrl` is the `github.com/.../releases/download` browser URL, not `/repos/{owner}/{repo}/releases/assets/{id}`; `size` allows pre-flight `>65_536` skip.
* Layer A (key: `default_branch_tree_oid`): `ProvidedPackages, UnresolvedDependencies, has_non_push_triggers, workflow presence, doc flags, language bytes`. `languages(first:10){totalSize edges{size node{name}}}` is attached to the FIRST Layer A blob-batch GraphQL for that repo (or standalone 1-field query when 0 blobs via GraphQL) — NEVER inside Layer C metadata query, so code pushes refresh languages without forcing issue/PR/release fetches. Parse workflow YAML for `has_non_push_triggers` (`schedule|workflow_dispatch|repository_dispatch`). Drop raw Strings after `collect.rs` parse.
* Layer B per-branch indexed (NOT repo-flat): `branch_tips: BTreeMap<BranchName,CommitOid>`, `branch_commits: BTreeMap<BranchName,BTreeSet<CommitOid>>`, `commit_timestamps: BTreeMap<CommitOid,DateTime<Utc>>`. When `pushedAt != cached.pushedAt`: first fetch `refs(refPrefix:"refs/heads/",first:100){nodes{name target{oid}} pageInfo{hasNextPage endCursor}}`, paginate to exhaustion BEFORE diffing (never GC-delete on partial first page for >100-branch repos), delete removed branches from both maps, fetch `history(first:100, since:$now_minus_365d)` ONLY for new/modified OIDs, OVERWRITE `branch_commits[branch]` with fresh set, GC `commit_timestamps` entries unreferenced by any branch or >365d. Union across branches at query time for `commits_7d/30d`.
* Layer C (keys: `issuesUpdatedAt+totalCount, prsUpdatedAt+totalCount, releasesWatermark, fork_head_oid, parent_head_oid`): refresh only on advance. Reuse preflight `parent.defaultBranchRef` — deletes parent `get_repo` REST. Commit watermarks ONLY on full per-repo success. Repo-scalar `description` NOT here (now in preflight §above).

## 5. Phase 3 — OID blob batch (v2 stays) + hardened asset lane (Directive 5)

* Blobs: `object(oid:"<blob_oid>"){...on Blob{isBinary isTruncated text}}`, 25 blobs / 512KB agg / 128KB each, `>128KB` or truncated via REST `/git/blobs/{oid}`. No `HEAD:<path>`, no append to velocity.
* `upstream-release-notes.md`: discovery free via watermark above (`databaseId+size`). Fetch `GET https://api.github.com/repos/{owner}/{repo}/releases/assets/{databaseId}` with `Accept: application/octet-stream`, STRIP `Authorization` on cross-origin redirect to `*.githubusercontent.com`, pre-skip `size>65_536`, enforce streaming `64KiB` cap before alloc, route through inner telemetry counter. Track `upstream_notes_fetched_for_asset_updated_at` SEPARATE from `releasesUpdatedAt`; on transient fail-open do NOT advance asset watermark → next sweep retries notes without re-fetching metadata. Tree data unchanged by this lane.

## 6. Phase 4 — History/metadata split + quiet-night CI gate with local decay (Directives 1+2)

* No nightly-light/weekly-full split. Keep `releaseAssets(first:20)+description` in full metadata query; `description` also in preflight for cheap scalar refresh.
* History query: bounded `since:$now_minus_365d` per-branch per §4 Layer B. Metadata query: issues/PRs/releases only (NO `languages` — now Layer A §4).
* CI: store `Vec<CachedWorkflowRun>{run_id, created_at, status, conclusion, run_duration_ms}` trailing-30d in sidecar. If zero workflows in `tree_set` → 0 calls. Else if `pushedAt==cached && prsUpdatedAt==cached && !has_non_push_triggers && cached_runs.iter().all(|r| r.status=="completed")` → skip `/actions/runs`, filter cached runs `created_at >= now-30d` and recompute totals locally. Any `queued|in_progress` cached run forces re-poll next sweep even with watermarks static. Else `/actions/runs?created=>={30d_iso}&per_page=5`, 0 detail calls if empty. Quiet-night total 4 preflight + ~0-5 = `<10`.

## 7. Verification additions (amend-2 + PASS invariants)

* Branch-set test + refs pagination test (>100 branches, `hasNextPage` exhausted before GC-delete).
* Cache persistence test + sweep-mode test: full `--user` prunes absent repos before edge link; partial `--repos` merges without evicting unselected.
* CI decay test + non-terminal re-poll test (`queued/in_progress` forces next-sweep fetch).
* Release endpoint test (`databaseId/size`, Bearer strip, 64KiB cap).
* Languages orthogonality test.
* Phase-boundary greenness: Phase 2 keeps `languages` standalone 1-field query until Phase 3 lands; full velocity history/metadata stays wired on Layer B/C misses until Phase 4 lands — `cargo test` + `snapshot_graph` green at every phase.

## 8. Order

0 telemetry → 1 zero-404 + 403 + truncated + force-full → 2 single-pass + sidecar + fixed watermarks → 3 OID blobs + hardened assets → 4 split queries + gated CI.
