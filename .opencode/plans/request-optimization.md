# Request Optimization Plan — jzombie-graph sweep

## 1. Context / baseline

Current sweep cost (`src/pipeline.rs:204-240`, `src/github.rs:220-277`):

* Typical: `~30 calls/repo` x 80 repos = `~2400 calls` = 48% of PAT `5000/hr`, 240% of `GITHUB_TOKEN` `1000/hr`.
* Worst: `~99 calls/repo` x 80 = `~7920` > limit, sweep fails.
* Two passes duplicate work: `collect_providers()` (`src/pipeline.rs:82-150`) does `branch_sha + tree_paths + file_content` per repo, structure pass (`src/pipeline.rs:516-895`) repeats `tree_paths + file_content` for same manifests.
* REST fan-out per repo: roots 4 + members 10 + rs 10 + go 10 + workflows 10 + locks 2 + docs 2 + `list_dir` 1 + `tree` 1 + `velocity` 1 GraphQL + `languages` 1 + `CI 1+R (up to 11)` + `ahead_by 2-12` for forks + parent `get_repo` 1.
* `DriveThrottleBackoff::without_cache` + `max_retries:3` retries `404`s (`src/github.rs:279-294`). Every miss costs `4x`.
* Single `VELOCITY_QUERY_TEMPLATE` (`src/github.rs:663-731`) fetches `refs(100) x history(100) + 8x issue counts + recentIssues(10x comments20) + prs20 + releases10 x assets20` in one call — timeout + point-cost risk.

Goal: quiet night `~2400 -> <10 calls`, active night `~30 -> ~8-10 calls/repo` for dirty repos only, no data loss, all existing tests green.

## 2. Phased work

### Phase 0 — Measure (no behavior change)
1. Add request counter to `GitHubClient`: wrap `get_json`, `http.get/post` to log `method path status rate-remaining` to stderr when `JZOMBIE_GRAPH_DEBUG_BUDGET=1`.
2. Record baseline on 5-repo subset: `cargo run -- --repos a,b,c,d,e` with counter, save `calls/repo` breakdown by category (tree, contents, velocity, CI, languages, ahead_by).
3. Assert current budget comment matches reality. Update `pipeline.rs:234-238` estimate if off.

Accept: reproducible `calls/repo` table in PR description.

### Phase 1 — P0: Don't retry 404 (1-2h, immediate 2-4x on miss path)
File: `src/github.rs:264-294`
* Change `ThrottlePolicy` / `ClientBuilder` retry predicate to retry only `429/5xx`, never `404`/`401`/`403`.
* If `reqwest-drive` doesn't expose predicate, short-circuit in `file_content`/`list_dir`: map `404` before middleware retry, or set `max_retries:0` for probing calls vs `3` for real calls.
* Keep tree-gating (`pipeline.rs:517-541`) as-is.

Accept: `file_content` miss = 1 HTTP, hit tests in `github.rs` still pass, `cargo test`.

Saving: up to `3 calls` per missing file x ~10 misses/repo = `~30 calls/repo` worst-case eliminated.

### Phase 2 — P0: Merge provider + structure passes (4-6h, ~35% total)
Files: `src/pipeline.rs:82-150`, `158-250`, `484-651`
* Delete `collect_providers()` second sweep. Do one `tree_paths` per repo.
* From single `tree_set`, build both `providers` map (package names) and `manifest_union` (deps) from same fetched text. Cache `file_content` results in `HashMap<(repo,path,sha), Option<String>>` for the run.
* Provider discovery becomes post-pass over in-memory manifests, not network pass.
* Keep `MANIFEST_KINDS` registry (`src/collect.rs:392-421`) unchanged.

Accept: `cargo test`, 5-repo sweep produces identical `data/portfolio-graph.json` edges (diff empty except `generated_at`), call count `-40%`.

Saving: `~6-15 calls/repo`.

### Phase 3 — P1: OID freshness gate / incremental sweep (1 day, quiet-night 2400->4)
Files: new `src/freshness.rs` or `github.rs:749-826`, `pipeline.rs:158-283`
* Store `head_sha` per repo in graph JSON (already have `b_sha` from velocity; persist it as `last_seen_sha`).
* New `batch_head_oids(repos)`: batched GraphQL with aliases, 20 repos/query:
  `r0: repository(owner:$o, name:$n){ defaultBranchRef{ target{ oid } } pushedAt }`
  80 repos = 4 HTTP requests, ~20 pts each, well under GraphQL `5000 pts/hr`.
* If `oid == cached && pushed_at == cached`, reuse stored node, skip all per-repo REST + velocity + CI + languages.
* If dirty, run full per-repo collection.
* `--force-full` flag to bypass gate for backfills.
* Caveat documented: gate is manifest/head freshness only. Velocity/issues/PRs/CI still refreshed for dirty repos; clean repos reuse prior windows. Add digest line `fresh: X/Y skipped`.

Accept: second consecutive run on no-change portfolio = 4-6 calls + 0 writes (pipeline already `gated on change`), dirty repo still fully refreshed.

Saving: quiet night `~2400 -> ~5`.

### Phase 4 — P1: Collapse file fetches into GraphQL Blob batch (1-2d)
File: `src/github.rs:663-826`
* Extend `repo_velocity()` query with `f0: object(expression:"HEAD:Cargo.toml"){...on Blob{text oid}}` aliases for: `Cargo.toml, package.json, pyproject.toml, go.mod, Cargo.lock, package-lock.json, .gitmodules, README.md, llms.txt`.
* Parse texts from same response, keep REST `file_content` fallback for >1MB blobs / truncation.
* Member `Cargo.toml`s (up to 10) + `.rs` use-site files (up to 10) + workflow files (up to 10) stay REST for now — tree-gated.

Accept: `parse_branch_velocities` tests + new blob-parse tests pass, REST calls/repo `-8 to -12`.

Risk: GraphQL `Blob.text` limit / rate points. Mitigate with size guard + fallback.

### Phase 5 — P2: Trim velocity + fold languages + gate CI (half day)
* Split `VELOCITY_QUERY_TEMPLATE`: nightly-light (refs+hist+issue counts+prs) vs weekly-full (+recentIssues comments, releases+assets). Reduce `releaseAssets(first:20->5)`, drop `description` from nightly.
* Fold `repo_languages()` (`src/github.rs:946-960`) into GraphQL `languages(first:10){edges{size node{name}}}` — saves `1/repo` (80 calls).
* Gate `repo_ci_usage` on `commits_30d>0 || has_ci_workflows`; lower `CI_RUNS_CAP 10->5`. Saves up to `6 calls/repo` on dormant repos.
* Cache parent `default_branch` in `HashMap<parent, branch>` in `ahead_by` loop; cap compare paging at 2-3 pages with `truncated` digest note.

Accept: no schema break (`data/portfolio-graph-schema.json` unchanged or version-bumped with drift test updated), 10s timeout errors disappear.

## 3. Verification

* `cargo test` (55 tests) green after each phase.
* `cargo run -- --repos <5 known>` before/after: compare `portfolio-graph.json` (minus timestamps) + request-counter table.
* Nightly dry-run: `JZOMBIE_GRAPH_DEBUG_BUDGET=1 cargo run -- --user jzombie` logs `budget: X calls typical`.
* CI: `.github/workflows/nightly.yml` + `ci.yml` pass, no `velocity_blackout` abort (`pipeline.rs:1074-1079`).

## 4. Non-goals / risks

* No change to public JSON contract unless schema version bumped.
* No multi-process concurrency change to local stores (`simd.drive` single-process constraint stays).
* GraphQL alias batching must respect `max 100 nodes/query` and server 10s timeout — keep batches at 20, 4 queries.
* No `termwm` prose changes — dependency-tree only.
* Token math: REST `5000/hr` vs GraphQL points are separate buckets; track both via `x-ratelimit-remaining` + GraphQL `rateLimit` field in debug mode.

## 5. Order of execution

1. Phase 0 measure
2. Phase 1 no-retry-404
3. Phase 2 merge passes
4. Phase 3 freshness gate
5. Phase 4 blob batch
6. Phase 5 trim/split

Review checkpoint requested after this plan, before Phase 1 code.
