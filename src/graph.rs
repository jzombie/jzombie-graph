use chrono::{DateTime, Utc};
use schema_seal::{ColumnSpec, LogicalType, TableSchema};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Stable schema version. Bump only with a documented migration.
/// v15: `RecentRelease.upstream_release_notes` (text of the
/// `upstream-release-notes.md` asset when attached).
/// v16: `RecentRelease.install_md` (text of the `INSTALL.md` asset
/// when attached).
/// v17: `RecentRelease.installers_json` (`installers.json` asset
/// spliced verbatim as a JSON object when attached).
/// v18: `RecentRelease.description_sections` (`description` split at
/// its top-level headings into heading/body entries).
/// v19: `ReleaseAsset.product` / `ReleaseAsset.platform` (product and
/// platform leg derived from the asset name) and
/// `RecentRelease.products` / `RecentRelease.primary_product`
/// (distinct products in the release, declared first). All filled
/// at ingestion and backfilled on read, so renderers consume stored
/// facts instead of re-deriving them from file names.
pub const SCHEMA_VERSION: u32 = 19;

fn is_false(b: &bool) -> bool {
    !*b
}

/// Mechanically collected edge kinds. Dependence kinds count toward fan-in;
/// association kinds display only (see plan: workflow/docs/xrefs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum EdgeKind {
    Manifest,
    Submodule,
    Registry,
    Workflow,
    Docs,
    Xrefs,
}

impl EdgeKind {
    /// Per spec: manifest/submodule/registry are dependence (count toward
    /// fan-in); lockfile is a gate (not a kind); workflow/docs/xrefs are
    /// associations (displayed only).
    pub fn is_dependence(self) -> bool {
        matches!(
            self,
            EdgeKind::Manifest | EdgeKind::Submodule | EdgeKind::Registry
        )
    }
}

/// Structural roles from *dependence* fan-in/fan-out
/// (`EdgeKind::is_dependence`: manifest/submodule/registry) plus the
/// default-binary tag. A node holds every tag it earns — position and
/// product are independent, so `term-wm` is both middleware (transit
/// positionally) and application (has a default binary).
///
/// - `Foundation`: depended upon, depends on nothing.
/// - `Middleware`: both used and using (`in > 0, out > 0`).
/// - `Application`: has a default binary — nothing else earns it.
/// - `Isolated`: no dependence edges.
/// - A consuming endpoint with no default binary and no dependents here
///   falls back to middleware (assumed transit — the private graph may
///   depend on it where this data cannot see).
///
/// The contract is the stored `Node.layer` tag set, set once by
/// `apply_layers` and never recomputed: identical in the briefing lane
/// and the public file, regardless of render. Dependence edges
/// (docs/workflow/xrefs) never count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    Foundation,
    Middleware,
    Application,
    #[default]
    Isolated,
}

impl std::fmt::Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Layer::Foundation => "foundation",
            Layer::Middleware => "middleware",
            Layer::Application => "application",
            Layer::Isolated => "isolated",
        };
        write!(f, "{s}")
    }
}

/// Gauge scope: all branches or default-branch-only. CLI-selectable;
/// frozen into the JSON so audits know what the headlines sum.
/// `branch_heat` always carries every branch either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum VelocityScope {
    #[default]
    All,
    Default,
}

impl VelocityScope {
    /// In-scope check: everything under `All`, only the default under `Default`.
    pub fn includes(self, default_branch: &str, branch: &str) -> bool {
        matches!(self, VelocityScope::All) || branch == default_branch
    }
}

/// Per-branch velocity, hottest first. Stored raw counts (same rule as
/// the top-level gauges: inputs frozen, heat derivable on read).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BranchHeat {
    pub branch: String,
    pub is_default: bool,
    pub commits_1d: u32,
    pub commits_5d: u32,
    pub commits_15d: u32,
    pub commits_30d: u32,
}

/// A recent pull request, branch-associated via the head ref name.
/// Display only, never scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecentPr {
    pub title: String,
    pub branch: String,
    pub base: String,
    pub state: String,
}

/// A sampled planning thread: what it is, where it stands, how tagged
/// and how discussed. Display plus agent roadmap signal — the plan
/// outside the code, minable straight from the JSON. Never scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecentIssue {
    pub number: u64,
    pub title: String,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_category: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub comments: u32,
}

/// One file attached to a GitHub release (binary tarball, installer,
/// checksum, …). Display plus distribution signal — what ships as a
/// downloadable artifact, minable straight from the JSON. Never scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    /// File size in bytes (GitHub `size`).
    #[serde(default)]
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    /// Times this asset was downloaded (GitHub `downloadCount`).
    #[serde(default)]
    pub download_count: u32,
    /// Binary product this asset belongs to (`oxdock-render` in
    /// `oxdock-render-aarch64-...tar.gz`), derived from the name by
    /// `release_asset_product`. `None` for non-binary assets
    /// (installers, checksums, docs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Platform leg this asset ships for (`Linux x64`, `macOS
    /// ARM64`, …), derived from the name by
    /// `release_asset_platform`. `None` for non-binary assets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
}

/// One slice of a markdown body: the heading it starts under and
/// the markdown text below it, up to the next heading at the same
/// level. `heading` is `None` only for the text before the first
/// heading. Pieces are plain markdown in order, so a reader can
/// take the whole list or just the section it wants (for example
/// the last one, which is usually the changelog).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkdownSection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    pub body: String,
}

/// A sampled release: what shipped, when, and as what artifacts.
/// Display plus agent release signal — the distribution outside the
/// code, minable straight from the JSON. Never scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecentRelease {
    pub tag_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Full release notes body (GitHub `description` markdown). Stored
    /// verbatim, untruncated — no anticipated 50 KB changelogs here, and
    /// the JSON is the minable record. Renderers truncate for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `description` split at its top-level headings (the shallowest
    /// heading level in the text), in order, by
    /// `split_markdown_sections`. Filled at ingestion and backfilled
    /// on read, so older graph files gain it without a new sweep.
    /// Empty when there is no `description`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub description_sections: Vec<MarkdownSection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_draft: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_prerelease: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
    /// Total assets on the release (the query caps `assets`, so this
    /// records truncation — same shape as `open_issues` vs sampled lists).
    #[serde(default)]
    pub assets_total: u32,
    /// Full text of the `upstream-release-notes.md` release asset when
    /// attached (exact asset-name match). This is the upstream project's
    /// own release notes, distinct from `description` (this repo's release
    /// notes body). Fetched via the asset `download_url` — `None` when no
    /// release ships the file or the download fails. Stored verbatim,
    /// untruncated; renderers truncate for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_release_notes: Option<String>,
    /// Full text of the `INSTALL.md` release asset when attached
    /// (asset-name match, case-insensitive). This is the release's own
    /// installation instructions, distinct from both `description`
    /// (the release notes body) and `upstream_release_notes`. Fetched
    /// via the asset `download_url` — `None` when no release ships the
    /// file or the download fails. Stored verbatim, untruncated;
    /// renderers truncate for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_md: Option<String>,
    /// The `installers.json` release asset when attached
    /// (asset-name match, case-insensitive), spliced into the
    /// graph verbatim as a JSON object: the generator's index of
    /// absolute latest/pinned installer URLs and exact
    /// per-product install commands. No local mirror of its
    /// schema — the producer's `schema` field versions it, and
    /// future fields splice through untouched. Fetched via the
    /// asset `download_url` — `None` when no release ships the
    /// file, the download fails, or the body is not a JSON
    /// object. Display plus distribution signal: the
    /// machine-readable install surface. Never scored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installers_json: Option<serde_json::Value>,
    /// Distinct binary products this release ships: declared
    /// `installers_json.products` first (in declared order), then
    /// products derived from binary asset names. Empty when the
    /// release ships no legible binary asset. Backfilled on read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<String>,
    /// The primary product: the declared `installers_json.product`
    /// when present in `products`, else the shortest product name.
    /// `None` exactly when `products` is empty. Backfilled on read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_product: Option<String>,
}

/// CI usage, trailing 30d: wall-clock minutes per raw runner
/// label-set (`+`-joined).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CiUsage {
    /// Completed runs sampled (capped, newest first).
    #[serde(default)]
    pub runs_sampled: u32,
    /// Jobs seen across the sampled runs.
    #[serde(default)]
    pub jobs: u32,
    /// Minutes per label-set.
    #[serde(default)]
    pub minutes_by_label: BTreeMap<String, f32>,
}

impl CiUsage {
    /// Label-sets seen, sorted. Keys exist for every set seen (even at
    /// 0.0 minutes, when jobs lacked timestamps), so this doubles as
    /// the runner inventory.
    pub fn label_sets(&self) -> Vec<String> {
        self.minutes_by_label.keys().cloned().collect()
    }

    /// Total wall-clock minutes across label-sets.
    pub fn total_minutes(&self) -> f32 {
        self.minutes_by_label.values().sum()
    }

    /// schema-seal description of this struct's JSON shape.
    /// `minutes_by_label` maps runner labels to minutes. The labels are
    /// open-ended, so they cannot be listed as fixed fields. `Map` means:
    /// any label is allowed, and every value must be a number.
    /// If a caller validates a `CiUsage` with `validate_struct`, a new or
    /// renamed field that shows up in the JSON fails until this description
    /// is updated. Fields that never appear in the JSON are not checked.
    pub fn table_schema() -> TableSchema {
        TableSchema {
            id: "ci-usage".to_string(),
            version: SCHEMA_VERSION.to_string(),
            description: Some(
                "CI usage, trailing 30d: wall-clock minutes per raw runner label-set.".to_string(),
            ),
            order_significant: false,
            columns: vec![
                ColumnSpec::new(
                    "runs_sampled",
                    LogicalType::UInt32,
                    false,
                    "Completed runs sampled (capped, newest first).",
                ),
                ColumnSpec::new(
                    "jobs",
                    LogicalType::UInt32,
                    false,
                    "Jobs seen across the sampled runs.",
                ),
                ColumnSpec::new(
                    "minutes_by_label",
                    LogicalType::Map {
                        value: Box::new(LogicalType::Float32),
                        nullable: false,
                    },
                    false,
                    "Minutes per label-set (`+`-joined raw runner labels).",
                ),
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// Canonical id: `owner/repo` full name.
    pub id: String,
    pub owner: String,
    pub name: String,
    /// API-native fork flag. Rides along as fact, not verdict.
    pub fork: bool,
    pub private: bool,
    /// Upstream full name when `fork == true` (if known).
    pub upstream: Option<String>,
    /// Commits ahead of upstream authored by you (`compare` API + authorship
    /// filter). Rule (a): divergence re-admits forks. Raw ahead counts lie:
    /// a fork frozen while upstream rewrote history shows ahead commits
    /// authored entirely by upstream — those count as pristine, not diverged.
    pub ahead_by: Option<u32>,
    /// Last push to the repo (API `pushed_at`). Display fact only, never scored.
    /// Free in the enumerate/get responses — staleness/heartbeat signal.
    pub pushed_at: Option<DateTime<Utc>>,
    /// Repo-about facts (API-native, free in the same responses).
    /// Display/classification only, never scored. Stripped with private nodes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Per-language byte counts from the GitHub languages endpoint
    /// (`Rust -> 918234`). Display only, never scored. New in schema
    /// v13: old graphs deserialize to empty and renderers fall back to
    /// `language`, so the contract stays backward compatible.
    /// Stripped with private nodes (same rule as `language`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub languages: BTreeMap<String, u64>,
    /// Working search link per display language
    /// (`Rust -> https://github.com/search?...`), owner-scoped to this
    /// node. GitHub repo search (`type=repositories`) indexes the
    /// *primary* language only, so a language that is never primary
    /// anywhere in the sweep (Makefile, Batchfile: build files, never
    /// the linguist winner) yields an empty repo search — those ride
    /// code search (`type=code`, where `language:` matches files
    /// whatever the repo primary is) instead, which is non-empty.
    /// New in schema v14: old graphs deserialize to empty and renderers
    /// fall back to the repo-search URL, so the contract stays backward
    /// compatible. Set at ingestion (`Graph::new`, backfilled on
    /// `from_json`); stripped with private nodes (same rule as
    /// `languages`). Downstream consumers read these links instead of
    /// rebuilding them (and re-discovering the empty-search heuristics).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub language_search_urls: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    /// Tier-0 magnet signals: free in enumerate/get (+ tree for has_*).
    /// Display/classification only, never scored. Stripped with private nodes.
    #[serde(default)]
    pub stars: u32,
    #[serde(default)]
    pub forks_count: u32,
    #[serde(default)]
    pub open_issues: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub archived: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
    #[serde(default)]
    pub size_kb: u32,
    /// Agent-parseability audit from the default-branch tree (free).
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_readme: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_llms_txt: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_agents_md: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_license_file: bool,
    /// Commit velocity: 1d/5d/15d/30d commit counts summed across
    /// in-scope branches in one GraphQL call; fail-open 0. Owner-authored
    /// when `Graph::velocity_owner` is set, all authors otherwise.
    /// `commit_heat()` means the three sub-window pro-rata heats against
    /// the 30d baseline, so a flat repo reads 1.0 in every window.
    #[serde(default)]
    pub commits_1d: u32,
    #[serde(default)]
    pub commits_5d: u32,
    #[serde(default)]
    pub commits_15d: u32,
    #[serde(default)]
    pub commits_30d: u32,
    /// Issue touches: open/closed thread updates per window, repo-level
    /// (same GraphQL call as velocity, no new requests). Open vs closed
    /// ride separately — resolution traffic never hides as backlog
    /// attention. Owner-authored when `Graph::velocity_owner` is set only
    /// insofar as the sweep owner works the threads; bots that only bump
    /// PRs never land here (`issues` excludes pull requests).
    #[serde(default)]
    pub issues_open_1d: u32,
    #[serde(default)]
    pub issues_open_5d: u32,
    #[serde(default)]
    pub issues_open_15d: u32,
    #[serde(default)]
    pub issues_open_30d: u32,
    #[serde(default)]
    pub issues_closed_1d: u32,
    #[serde(default)]
    pub issues_closed_5d: u32,
    #[serde(default)]
    pub issues_closed_15d: u32,
    #[serde(default)]
    pub issues_closed_30d: u32,
    /// Owner-authored issue comments per window (counted in the pipeline
    /// from the sampled threads; caps in the query). This is the volume
    /// the issue score reads — opening an issue plus commenting on it is
    /// focus; an untouched thread is just backlog.
    #[serde(default)]
    pub issue_comments_1d: u32,
    #[serde(default)]
    pub issue_comments_5d: u32,
    #[serde(default)]
    pub issue_comments_15d: u32,
    #[serde(default)]
    pub issue_comments_30d: u32,
    /// Label census over the sampled open threads (`enhancement: 3`).
    /// Logged so scheduling mix (bugs vs features vs research) is minable
    /// from the JSON; never scored, never weighted. Closed threads are
    /// resolved work, not backlog, so they never count.
    #[serde(default)]
    pub issue_labels: BTreeMap<String, u32>,
    /// GitHub's own hex color per label name (`enhancement: "0e8a16"`),
    /// repo-scoped — the same name may differ across repos, so this
    /// rides the node, never a global table. Display only: census
    /// chips paint themselves with the stored color instead of an
    /// inferred one. Absent for labels the sweep never saw a color
    /// for (old graphs, colorless API replies); renderers fall back
    /// to grey.
    #[serde(default)]
    pub issue_label_colors: BTreeMap<String, String>,
    /// Captured issue heat as of `generated_at` (same pro-rata shape as
    /// `commit_heat`, over open+closed touches). Stored so the JSON
    /// carries the gauge directly; frozen at collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_heat: Option<f32>,
    /// Captured commit heat as of `generated_at` (same formula as
    /// `commit_heat()`). Stored so the JSON carries the gauge directly;
    /// frozen at collection — recompute live for today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_heat: Option<f32>,
    /// Captured focus as of `generated_at` (same formula as `focus()`).
    /// Frozen at collection; the offline `--format focus` path recomputes
    /// it live from the inputs above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<f32>,
    /// Latest commit date under the sweep's authorship rule (newest 30d
    /// date, else the overall newest). Idle and focus measure from here —
    /// feature work counts, so a live branch keeps the repo warm while
    /// main sits still. A bot-only push never warms an owner-filtered repo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_commit_at: Option<DateTime<Utc>>,
    /// Per-branch velocity, hottest first. The headline gauges below sum
    /// across branches (feature work counts — a weeks-long branch is real
    /// velocity); this breakdown shows where it landed and flags the
    /// default branch. Replaces the old branch-name list. Sums double-count
    /// merged commits (reachable from two refs); it reads activity, not
    /// unique work.
    #[serde(default)]
    pub branch_heat: Vec<BranchHeat>,
    /// Recent PRs (GraphQL, updated-desc, capped). Branch association
    /// rides `branch` (head ref); titles are work descriptions.
    /// Display only, never scored.
    #[serde(default)]
    pub recent_prs: Vec<RecentPr>,
    /// Total releases on the repo (GraphQL `releases.totalCount`).
    /// Display only, never scored.
    #[serde(default)]
    pub releases_total: u32,
    /// Sampled releases (GraphQL, created-desc, capped at 10) with
    /// their attached artifacts (capped at 20 each). What shipped and
    /// as what downloads — display plus agent distribution signal,
    /// never scored.
    #[serde(default)]
    pub recent_releases: Vec<RecentRelease>,
    /// CI usage over the trailing 30d (sampled completed runs, per-label
    /// wall-clock minutes). Display only, never scored.
    #[serde(default)]
    pub ci_usage_30d: CiUsage,
    /// Sampled planning threads (GraphQL, updated-desc, capped at 10).
    /// Titles plus labels plus state say what is being planned, prepped,
    /// or scheduled outside the code — bugs vs enhancements vs research
    /// at a glance. Display plus agent roadmap signal, never scored.
    #[serde(default)]
    pub recent_issues: Vec<RecentIssue>,
    /// Whether the repo has a default binary: explicit bin/script targets
    /// in a manifest, or Cargo autobin layout (`src/main.rs`, `src/bin/`),
    /// or a Go `package main`. Helper-only binaries (name matches neither
    /// the package nor `default-run`) do NOT count. Set at ingestion from
    /// manifest text plus the default tree (no extra calls except
    /// tree-gated Go candidates); unioned across workspace members.
    /// Independent application tag: rendered with the layer cell
    /// (`· application`) — it never moves the positional word.
    #[serde(default)]
    pub has_default_binary: bool,
    /// Structural tags, set once at ingestion by `apply_layers` on the
    /// true graph (private transit included) and preserved verbatim by
    /// `public_subgraph` — so the values are identical in the briefing
    /// lane and the committed file, regardless of render. Persisted so
    /// tags are minable straight from the JSON (`jq` on `.layer[]`).
    /// Stated cost: a public tag can reflect a private dependent
    /// (never which one, no counts).
    #[serde(default)]
    pub layer: BTreeSet<Layer>,
    /// Computed visibility: renderers filter blindly on this, never re-decide.
    pub visible: bool,
    /// Why visible / hidden — machine-readable for the briefing digest.
    pub visible_reason: Option<String>,
}

/// Pro-rata heat from raw window counts: mean of the 1d/5d/15d heats
/// against the 30d baseline. Single formula — `Node::commit_heat` and the
/// collect path both call this, never a copy.
pub fn commit_heat_from_windows(c1: u32, c5: u32, c15: u32, c30: u32) -> Option<f32> {
    if c30 == 0 {
        return None;
    }
    let base = c30 as f32 / 30.0;
    let h = |c: u32, w: f32| c as f32 / (w * base);
    Some((h(c1, 1.0) + h(c5, 5.0) + h(c15, 15.0)) / 3.0)
}

impl Node {
    /// Commit heat (self-normalized, never scored): mean of the 1d/5d/15d
    /// pro-rata heats against the trailing-30d baseline (a flat repo puts
    /// ~w/30 of its 30d commits in any w-day slice, so every window reads
    /// 1.0 and the mean stays 1.0). Above 1.5 heating, ~1.0 steady, below
    /// 0.5 cooling. None means no 30d baseline — dormant when the windows
    /// are also 0, fresh otherwise.
    pub fn commit_heat(&self) -> Option<f32> {
        commit_heat_from_windows(
            self.commits_1d,
            self.commits_5d,
            self.commits_15d,
            self.commits_30d,
        )
    }

    /// Issue heat (same pro-rata shape, over owner-authored comment
    /// volume per window). None means no 30d comment baseline — an
    /// untouched backlog never scores, no matter how many threads it holds.
    pub fn issue_heat(&self) -> Option<f32> {
        commit_heat_from_windows(
            self.issue_comments_1d,
            self.issue_comments_5d,
            self.issue_comments_15d,
            self.issue_comments_30d,
        )
    }

    /// Whole days since the default branch last moved, if known.
    /// Prefers `last_commit_at`, falls back to repo-level `pushed_at`
    /// (pre-recency JSON), unknown when both are missing.
    pub fn idle_days(&self, now: &chrono::DateTime<chrono::Utc>) -> Option<i64> {
        let t = self.last_commit_at.or(self.pushed_at)?;
        Some((*now - t).num_days().max(0))
    }

    /// Focus gauge (transparent heuristic, never scored): what I'm
    /// working on now. Mean of the available heats (commits, issues) minus
    /// one point per idle month, so dormancy depth counts — a repo quiet
    /// for 8 months sinks below one quiet for a week, even when both read
    /// heat 0. A signal with no 30d baseline sits out (triage-free repos
    /// score on commits alone, and vice versa). None only when the last
    /// push is unknown.
    pub fn focus(&self, now: &chrono::DateTime<chrono::Utc>) -> Option<f32> {
        let idle = self.idle_days(now)? as f32;
        let heats: Vec<f32> = [self.commit_heat(), self.issue_heat()]
            .into_iter()
            .flatten()
            .collect();
        let base = if heats.is_empty() {
            0.0
        } else {
            heats.iter().sum::<f32>() / heats.len() as f32
        };
        Some(base - idle / 30.0)
    }

    /// Display languages, hottest first: the collected per-language byte
    /// breakdown sorted by bytes desc, name asc on ties. Backward
    /// compatible: pre-v13 graphs (and failed breakdown fetches) carry an
    /// empty map, which falls back to the single primary `language` —
    /// so old JSON renders exactly one pill, as before.
    pub fn display_languages(&self) -> Vec<String> {
        if self.languages.is_empty() {
            return self.language.clone().into_iter().collect();
        }
        let mut ranked: Vec<(&String, &u64)> = self.languages.iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        ranked.into_iter().map(|(l, _)| l.clone()).collect()
    }
}

/// Query value for a `language:` search qualifier: bare when the name is
/// URL-safe (`C++`/`C#` keep their symbols), double-quoted when it
/// carries spaces or other search syntax (`Go Template`, `Vim script`),
/// which is what GitHub search expects. Quoting matters: an unquoted
/// `language:Go Template` parses as `language:Go` plus free text and
/// misses the intended repos.
fn language_query_value(lang: &str) -> String {
    if lang
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '+' | '#' | '.' | '_'))
    {
        lang.to_string()
    } else {
        format!("\"{lang}\"")
    }
}

/// Percent-encode a search query value: alphanumerics plus `-_.~` ride
/// through, everything else becomes `%XX` (`C++` keeps its `+` in the
/// value, then encodes it here — same bytes the charts renderer emits).
fn encode_search_value(quoted: &str) -> String {
    let mut enc = String::with_capacity(quoted.len());
    for b in quoted.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            enc.push(b as char);
        } else {
            enc.push_str(&format!("%{b:02X}"));
        }
    }
    enc
}

fn language_search_url_with_type(owner: &str, lang: &str, search_type: &str) -> String {
    let enc = encode_search_value(&language_query_value(lang));
    format!("https://github.com/search?q=user%3A{owner}+language%3A{enc}&type={search_type}")
}

/// Repo search for a language: every repo under it, user-scoped. This
/// is the common place the pills link to — but it only indexes the
/// *primary* language, so it is empty for languages that are never
/// primary (use [`language_code_search_url`] for those).
pub fn language_repo_search_url(owner: &str, lang: &str) -> String {
    language_search_url_with_type(owner, lang, "repositories")
}

/// Code search for a language: every file under it, user-scoped. The
/// working link for secondary languages (Makefile, Batchfile, Go
/// Template secondaries): `language:` matches files whatever the repo
/// primary is, so this is non-empty where repo search is empty.
/// Verified against the API (`user:jzombie language:Makefile` returns
/// zero repos, while the code-search form does not).
pub fn language_code_search_url(owner: &str, lang: &str) -> String {
    language_search_url_with_type(owner, lang, "code")
}

/// Fill `language_search_urls` for every node from the sweep's own
/// primary-language inventory: a language that is some node's primary
/// gets the repo-search URL (non-empty by construction — that node
/// itself matches); a language that is never primary gets the
/// code-search URL (repo search would be empty). Data-driven, no
/// hardcoded language list: the graph's own primaries decide. One URL
/// per (owner, language), so the pill is the common place per language.
fn populate_language_search_urls(nodes: &mut [Node]) {
    let primaries: BTreeSet<String> = nodes.iter().filter_map(|n| n.language.clone()).collect();
    for n in nodes.iter_mut() {
        let display = n.display_languages();
        let owner = n.owner.clone();
        let mut urls = BTreeMap::new();
        for lang in &display {
            let url = if primaries.contains(lang.as_str()) {
                language_repo_search_url(&owner, lang)
            } else {
                language_code_search_url(&owner, lang)
            };
            urls.insert(lang.clone(), url);
        }
        n.language_search_urls = urls;
    }
}

/// Split markdown at its top-level headings, parsed with
/// pulldown-cmark (the same CommonMark parser the rest of the
/// portfolio uses). Top level means the shallowest heading level
/// in the text; deeper headings stay in the body they fall under,
/// and `#` lines inside code fences are code, not headings. The
/// parser decides both. Bodies are slices of the original text,
/// trimmed. Text before the first top-level heading becomes a
/// section with no heading, unless it is blank. Text with no
/// headings at all is one headless section; blank text is none.
pub fn split_markdown_sections(text: &str) -> Vec<MarkdownSection> {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

    // Every heading as (source range, level, plain text). The plain
    // text is the words between the heading tags, so inline markup
    // (code spans, emphasis, links) reads as its words.
    let mut headings: Vec<(std::ops::Range<usize>, usize, String)> = vec![];
    let mut open: Option<(std::ops::Range<usize>, usize, String)> = None;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                open = Some((range, level as usize, String::new()));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(heading) = open.take() {
                    headings.push(heading);
                }
            }
            Event::Text(t) | Event::Code(t) if open.is_some() => {
                if let Some((_, _, plain)) = &mut open {
                    plain.push_str(&t);
                }
            }
            _ => {}
        }
    }

    let Some(split_level) = headings.iter().map(|h| h.1).min() else {
        let body = text.trim();
        return if body.is_empty() {
            vec![]
        } else {
            vec![MarkdownSection {
                heading: None,
                body: body.to_string(),
            }]
        };
    };

    // Cut the source at the top-level headings: each body is the
    // text between one heading's end and the next heading's start.
    let cuts: Vec<&(std::ops::Range<usize>, usize, String)> =
        headings.iter().filter(|h| h.1 == split_level).collect();
    let mut sections = Vec::new();
    let preamble = text[..cuts[0].0.start].trim();
    if !preamble.is_empty() {
        sections.push(MarkdownSection {
            heading: None,
            body: preamble.to_string(),
        });
    }
    for (i, heading) in cuts.iter().enumerate() {
        let end = cuts
            .get(i + 1)
            .map(|next| next.0.start)
            .unwrap_or(text.len());
        sections.push(MarkdownSection {
            heading: Some(heading.2.clone()),
            body: text[heading.0.end..end].trim().to_string(),
        });
    }
    sections
}

/// Fill `description_sections` from `description` wherever it is
/// still empty. Same backfill-on-read rule as the language links:
/// older graph files gain the split without a new sweep.
fn populate_release_sections(nodes: &mut [Node]) {
    for node in nodes.iter_mut() {
        for release in node.recent_releases.iter_mut() {
            if release.description_sections.is_empty()
                && let Some(description) = &release.description
            {
                release.description_sections = split_markdown_sections(description);
            }
        }
    }
}

/// OS × arch tokens naming a binary asset's platform leg, as
/// display words (`Linux`, `ARM64`). `None` for anything that is
/// not a binary archive naming both — installers, checksums,
/// build-info and docs never become a leg, and an archive naming
/// neither token is left unmapped rather than guessed at.
fn asset_leg_tokens(name: &str) -> Option<(&'static str, &'static str)> {
    let lower = name.to_lowercase();
    let binary = [".tar.gz", ".tar.xz", ".tgz", ".tar", ".zip", ".7z"]
        .iter()
        .any(|ext| lower.ends_with(ext));
    if !binary {
        return None;
    }
    let arch =
        if lower.contains("aarch64") || lower.contains("arm64") || lower.contains("clangarm64") {
            "ARM64"
        } else if lower.contains("x86_64") || lower.contains("x64") || lower.contains("amd64") {
            "x64"
        } else {
            return None;
        };
    let os = if lower.contains("linux") {
        "Linux"
    } else if lower.contains("macos") || lower.contains("apple-darwin") || lower.contains("darwin")
    {
        "macOS"
    } else if lower.contains("windows") || lower.contains("-win-") || lower.starts_with("win-") {
        "Windows"
    } else {
        return None;
    };
    Some((os, arch))
}

/// Platform leg label for a binary asset name (`Linux x64`,
/// `macOS ARM64`, …). The graph carries this so renderers group
/// by a stored fact instead of re-parsing file names.
pub fn release_asset_platform(name: &str) -> Option<String> {
    let (os, arch) = asset_leg_tokens(name)?;
    Some(format!("{os} {arch}"))
}

/// Product a binary asset belongs to: the file name cut at the
/// first platform-leg separator after stripping the archive
/// extension. `None` for non-binary assets.
pub fn release_asset_product(name: &str) -> Option<String> {
    asset_leg_tokens(name)?;
    let lower = name.to_lowercase();
    let stem = [".tar.gz", ".tar.xz", ".tgz", ".tar", ".zip", ".7z"]
        .iter()
        .find_map(|ext| lower.strip_suffix(ext))
        .unwrap_or(&lower);
    const SEPARATORS: [&str; 10] = [
        "-linux",
        "-macos",
        "-apple-darwin",
        "-darwin",
        "-windows",
        "-win-",
        "-aarch64",
        "-x86_64",
        "-arm64",
        "-x64",
    ];
    let cut = SEPARATORS
        .iter()
        .filter_map(|sep| stem.find(sep))
        .min()
        .filter(|at| *at > 0)?;
    Some(name[..cut].to_string())
}

/// License as an SPDX expression: GitHub's API names a single
/// license, but repos shipping both `LICENSE-MIT` and
/// `LICENSE-APACHE` are dual-licensed — the tree filenames (seen
/// at ingestion) carry that fact, so the stored `license` becomes
/// `MIT OR Apache-2.0`. Single-license repos keep the API value.
pub fn license_expression(
    api_license: Option<&str>,
    license_file_names: &[String],
) -> Option<String> {
    let has = |want: &str| {
        license_file_names
            .iter()
            .any(|name| name.eq_ignore_ascii_case(want))
    };
    if has("LICENSE-MIT") && has("LICENSE-APACHE") {
        return Some("MIT OR Apache-2.0".to_string());
    }
    api_license
        .map(str::to_string)
        .filter(|s| !s.is_empty() && s != "NOASSERTION")
}

/// Fill per-asset product/platform facts and per-release
/// `products` / `primary_product` wherever missing. Same
/// backfill-on-read rule as the language links and release
/// sections: older graph files gain the facts without a sweep,
/// and ingestion (`Graph::new`) stores them from the start.
fn populate_release_asset_facts(nodes: &mut [Node]) {
    for node in nodes.iter_mut() {
        for release in node.recent_releases.iter_mut() {
            for asset in release.assets.iter_mut() {
                if asset.product.is_none() {
                    asset.product = release_asset_product(&asset.name);
                }
                if asset.platform.is_none() {
                    asset.platform = release_asset_platform(&asset.name);
                }
            }
            if release.products.is_empty() {
                let mut products: Vec<String> = vec![];
                if let Some(declared) = release
                    .installers_json
                    .as_ref()
                    .and_then(|json| json.get("products"))
                    .and_then(|v| v.as_array())
                {
                    for entry in declared {
                        if let Some(name) = entry.as_str()
                            && !products.iter().any(|p| p == name)
                        {
                            products.push(name.to_string());
                        }
                    }
                }
                let mut derived: Vec<String> = release
                    .assets
                    .iter()
                    .filter_map(|a| a.product.clone())
                    .collect();
                derived.sort();
                derived.dedup();
                for product in derived {
                    if !products.contains(&product) {
                        products.push(product);
                    }
                }
                release.products = products;
            }
            if release.primary_product.is_none()
                && let Some(primary) = release
                    .installers_json
                    .as_ref()
                    .and_then(|json| json.get("product"))
                    .and_then(|v| v.as_str())
                    .filter(|declared| release.products.iter().any(|p| p == declared))
                    .map(str::to_string)
                    .or_else(|| {
                        release
                            .products
                            .iter()
                            .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
                            .cloned()
                    })
            {
                release.primary_product = Some(primary);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub source: String,
    pub target: String,
    pub kind: EdgeKind,
    /// Every branch whose manifest (or equivalent) declares this edge.
    pub declaring_branches: Vec<String>,
    /// Recency of the most recent declaring branch (RFC3339), if known.
    pub recency: Option<DateTime<Utc>>,
    /// Resolved version as briefing fact (lockfile), never scored.
    pub version: Option<String>,
}

// schema-seal description of the whole `Graph` JSON (see
// `Graph::table_schema`). Each field below matches one JSON field.
// `nullable: true` means the JSON field may be missing or null. That
// matches Rust fields that are `Option`, or are left out when empty/false.

fn spec_column(name: &'static str, logical_type: LogicalType, nullable: bool) -> ColumnSpec {
    ColumnSpec::new_without_description(name, logical_type, nullable)
}

fn spec_table(fields: Vec<ColumnSpec>) -> LogicalType {
    LogicalType::Table { fields }
}

fn spec_list(element: LogicalType) -> LogicalType {
    LogicalType::List {
        element: Box::new(element),
    }
}

/// A map with required values: values may not be null.
fn spec_map(value: LogicalType) -> LogicalType {
    LogicalType::Map {
        value: Box::new(value),
        nullable: false,
    }
}

/// Timestamps are written as RFC3339 strings (for example
/// "2026-12-24T18:00:00Z"). The validator only checks that the value is
/// a string or a number, so any timestamp type would pass; millis is
/// used here.
const SPEC_TIMESTAMP: LogicalType = LogicalType::TimestampMillisUtc;

fn branch_heat_fields() -> Vec<ColumnSpec> {
    use LogicalType::{Boolean, UInt32, Utf8};
    vec![
        spec_column("branch", Utf8, false),
        spec_column("is_default", Boolean, false),
        spec_column("commits_1d", UInt32, false),
        spec_column("commits_5d", UInt32, false),
        spec_column("commits_15d", UInt32, false),
        spec_column("commits_30d", UInt32, false),
    ]
}

fn recent_pr_fields() -> Vec<ColumnSpec> {
    use LogicalType::Utf8;
    vec![
        spec_column("title", Utf8, false),
        spec_column("branch", Utf8, false),
        spec_column("base", Utf8, false),
        spec_column("state", Utf8, false),
    ]
}

fn recent_issue_fields() -> Vec<ColumnSpec> {
    use LogicalType::{UInt32, UInt64, Utf8};
    vec![
        spec_column("number", UInt64, false),
        spec_column("title", Utf8, false),
        spec_column("state", Utf8, false),
        spec_column("status", Utf8, true),
        spec_column("status_category", Utf8, true),
        spec_column("labels", spec_list(Utf8), false),
        spec_column("comments", UInt32, false),
    ]
}

fn release_asset_fields() -> Vec<ColumnSpec> {
    use LogicalType::{UInt32, UInt64, Utf8};
    vec![
        spec_column("name", Utf8, false),
        spec_column("size", UInt64, false),
        spec_column("content_type", Utf8, true),
        spec_column("download_url", Utf8, true),
        spec_column("download_count", UInt32, false),
        // Left out for non-binary assets, so optional here.
        spec_column("product", Utf8, true),
        spec_column("platform", Utf8, true),
    ]
}

/// The known shape of the producer's `installers.json` (version 1).
/// This does not change how `pipeline` splices the file in; it only
/// lists the fields version 1 is known to have.
/// `version` and `tag` can be null. Unix commands have `shell` fields
/// and Windows commands have `powershell` fields, so those four fields
/// are optional: a command may be missing the other family's fields.
fn installers_json_fields() -> Vec<ColumnSpec> {
    use LogicalType::{UInt32, Utf8};
    vec![
        spec_column("schema", UInt32, false),
        spec_column("product", Utf8, false),
        spec_column("variant", Utf8, false),
        spec_column("version", Utf8, true),
        spec_column("tag", Utf8, true),
        spec_column(
            "generator",
            spec_table(vec![
                spec_column("name", Utf8, false),
                spec_column("version", Utf8, false),
            ]),
            false,
        ),
        spec_column("products", spec_list(Utf8), false),
        spec_column(
            "installers",
            spec_list(spec_table(vec![
                spec_column("file", Utf8, false),
                spec_column("platforms", spec_list(Utf8), false),
                spec_column("url", Utf8, false),
                spec_column("latest_url", Utf8, false),
            ])),
            false,
        ),
        spec_column(
            "commands",
            spec_list(spec_table(vec![
                spec_column("product", Utf8, false),
                spec_column("family", Utf8, false),
                spec_column("platforms", spec_list(Utf8), false),
                spec_column("shell", Utf8, true),
                spec_column("latest_shell", Utf8, true),
                spec_column("powershell", Utf8, true),
                spec_column("latest_powershell", Utf8, true),
            ])),
            false,
        ),
        spec_column("instructions", Utf8, false),
        spec_column("checksums", Utf8, false),
    ]
}

fn markdown_section_fields() -> Vec<ColumnSpec> {
    use LogicalType::Utf8;
    vec![
        // Left out for the headless opening section, so optional here.
        spec_column("heading", Utf8, true),
        spec_column("body", Utf8, false),
    ]
}

fn recent_release_fields() -> Vec<ColumnSpec> {
    use LogicalType::{Boolean, UInt32, Utf8};
    vec![
        spec_column("tag_name", Utf8, false),
        spec_column("name", Utf8, true),
        spec_column("description", Utf8, true),
        // Left out of the JSON when empty, so optional here.
        spec_column(
            "description_sections",
            spec_list(spec_table(markdown_section_fields())),
            true,
        ),
        spec_column("published_at", SPEC_TIMESTAMP, true),
        spec_column("is_draft", Boolean, true),
        spec_column("is_prerelease", Boolean, true),
        spec_column("url", Utf8, true),
        spec_column(
            "assets",
            spec_list(spec_table(release_asset_fields())),
            false,
        ),
        spec_column("assets_total", UInt32, false),
        spec_column("upstream_release_notes", Utf8, true),
        spec_column("install_md", Utf8, true),
        spec_column(
            "installers_json",
            spec_table(installers_json_fields()),
            true,
        ),
        // Left out when the release ships no legible binary, so
        // optional here.
        spec_column("products", spec_list(Utf8), true),
        spec_column("primary_product", Utf8, true),
    ]
}

fn node_fields() -> Vec<ColumnSpec> {
    use LogicalType::{Boolean, Float32, UInt32, UInt64, Utf8};
    vec![
        spec_column("id", Utf8, false),
        spec_column("owner", Utf8, false),
        spec_column("name", Utf8, false),
        spec_column("fork", Boolean, false),
        spec_column("private", Boolean, false),
        spec_column("upstream", Utf8, true),
        spec_column("ahead_by", UInt32, true),
        spec_column("pushed_at", SPEC_TIMESTAMP, true),
        spec_column("description", Utf8, true),
        spec_column("topics", spec_list(Utf8), false),
        spec_column("language", Utf8, true),
        // Left out of the JSON when empty, so optional here.
        spec_column("languages", spec_map(UInt64), true),
        spec_column("language_search_urls", spec_map(Utf8), true),
        spec_column("homepage", Utf8, true),
        spec_column("stars", UInt32, false),
        spec_column("forks_count", UInt32, false),
        spec_column("open_issues", UInt32, false),
        spec_column("license", Utf8, true),
        // Left out of the JSON when false, so optional here.
        spec_column("archived", Boolean, true),
        spec_column("disabled", Boolean, true),
        spec_column("size_kb", UInt32, false),
        spec_column("has_readme", Boolean, true),
        spec_column("has_llms_txt", Boolean, true),
        spec_column("has_agents_md", Boolean, true),
        spec_column("has_license_file", Boolean, true),
        spec_column("commits_1d", UInt32, false),
        spec_column("commits_5d", UInt32, false),
        spec_column("commits_15d", UInt32, false),
        spec_column("commits_30d", UInt32, false),
        spec_column("issues_open_1d", UInt32, false),
        spec_column("issues_open_5d", UInt32, false),
        spec_column("issues_open_15d", UInt32, false),
        spec_column("issues_open_30d", UInt32, false),
        spec_column("issues_closed_1d", UInt32, false),
        spec_column("issues_closed_5d", UInt32, false),
        spec_column("issues_closed_15d", UInt32, false),
        spec_column("issues_closed_30d", UInt32, false),
        spec_column("issue_comments_1d", UInt32, false),
        spec_column("issue_comments_5d", UInt32, false),
        spec_column("issue_comments_15d", UInt32, false),
        spec_column("issue_comments_30d", UInt32, false),
        spec_column("issue_labels", spec_map(UInt32), false),
        spec_column("issue_label_colors", spec_map(Utf8), false),
        spec_column("issue_heat", Float32, true),
        spec_column("commit_heat", Float32, true),
        spec_column("focus", Float32, true),
        spec_column("last_commit_at", SPEC_TIMESTAMP, true),
        spec_column(
            "branch_heat",
            spec_list(spec_table(branch_heat_fields())),
            false,
        ),
        spec_column(
            "recent_prs",
            spec_list(spec_table(recent_pr_fields())),
            false,
        ),
        spec_column("releases_total", UInt32, false),
        spec_column(
            "recent_releases",
            spec_list(spec_table(recent_release_fields())),
            false,
        ),
        // Uses the `CiUsage` description above.
        spec_column(
            "ci_usage_30d",
            spec_table(CiUsage::table_schema().columns),
            false,
        ),
        spec_column(
            "recent_issues",
            spec_list(spec_table(recent_issue_fields())),
            false,
        ),
        spec_column("has_default_binary", Boolean, false),
        // `layer` is written as an array of strings.
        spec_column("layer", spec_list(Utf8), false),
        spec_column("visible", Boolean, false),
        spec_column("visible_reason", Utf8, true),
    ]
}

fn edge_fields() -> Vec<ColumnSpec> {
    use LogicalType::Utf8;
    vec![
        spec_column("source", Utf8, false),
        spec_column("target", Utf8, false),
        // `kind` is written as a lowercase string.
        spec_column("kind", Utf8, false),
        spec_column("declaring_branches", spec_list(Utf8), false),
        spec_column("recency", SPEC_TIMESTAMP, true),
        spec_column("version", Utf8, true),
    ]
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub schema_version: u32,
    pub generated_at: DateTime<Utc>,
    /// Gauge scope the headlines were summed under. Always recorded so
    /// audits know whether `commits_*` cover all branches or the default.
    #[serde(default)]
    pub velocity_scope: VelocityScope,
    /// Whose authorship the velocity gauges count. `Some(login)` when the
    /// sweep resolved the owner's user id and filtered every `history`
    /// call by it; `None` means all authors counted (org scope or an
    /// unresolvable id — the briefing digest names which).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub velocity_owner: Option<String>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl Graph {
    /// schema-seal description of the whole graph JSON document.
    /// `nodes` and `edges` are lists of objects. The per-node maps
    /// (`languages`, `issue_labels`, `issue_label_colors`,
    /// `language_search_urls`, and `ci_usage_30d.minutes_by_label`) use
    /// `Map`, because their keys are data (language names, labels), not
    /// fixed fields. `installers_json` uses the known version-1 shape
    /// from `installers_json_fields`.
    ///
    /// Enum fields (`layer`, `kind`, `velocity_scope`) are plain strings
    /// in JSON, so they are described as strings here; validation does
    /// not check that the string is a known enum value.
    ///
    /// Strict validation rejects new fields inside `installers_json`.
    /// Open validation allows them, matching how `pipeline` splices
    /// future producer fields through. If a caller validates a `Graph`
    /// with `validate_struct`, a new or renamed field that shows up in
    /// the JSON fails until this description is updated.
    pub fn table_schema() -> TableSchema {
        use LogicalType::{UInt32, Utf8};
        TableSchema {
            id: "portfolio-graph".to_string(),
            version: SCHEMA_VERSION.to_string(),
            description: Some(
                "Visibility-flagged portfolio graph: nodes/edges JSON (schema v19).".to_string(),
            ),
            order_significant: false,
            columns: vec![
                spec_column("schema_version", UInt32, false),
                spec_column("generated_at", SPEC_TIMESTAMP, false),
                spec_column("velocity_scope", Utf8, false),
                spec_column("velocity_owner", Utf8, true),
                spec_column("nodes", spec_list(spec_table(node_fields())), false),
                spec_column("edges", spec_list(spec_table(edge_fields())), false),
            ],
        }
    }

    /// Check this graph against the schema-seal description above.
    /// `from_json` calls this on every read, and `render_json` calls it
    /// on every write, so a graph that does not match the description
    /// fails instead of being read or written.
    pub fn validate_seal(&self) -> anyhow::Result<()> {
        let spec = Self::table_schema();
        let validator = schema_seal::Validator::strict(&spec)?;
        validator.validate_struct(self)?;
        Ok(())
    }

    /// Parse JSON metrics back into a `Graph` (downstream crates use this;
    /// same shape `render_json` emits). Older schemas load: every field
    /// added since carries `#[serde(default)]`, so missing keys fill in
    /// and renderers fall back (e.g. empty `languages` reads the primary
    /// `language`). Newer-than-crate schemas still fail explicitly, so
    /// drift surfaces as an error, not silent misread.
    pub fn from_json(s: &str) -> anyhow::Result<Self> {
        let mut g: Self = serde_json::from_str(s)?;
        anyhow::ensure!(
            g.schema_version <= SCHEMA_VERSION,
            "schema v{} newer than crate v{SCHEMA_VERSION} (update the crate)",
            g.schema_version
        );
        // Backfill pre-v14 graphs (no stored links): same rule as `new`,
        // so old JSON renders working pills without a re-sweep. Nodes
        // with no display languages legitimately carry no links.
        if g.nodes
            .iter()
            .any(|n| n.language_search_urls.is_empty() && !n.display_languages().is_empty())
        {
            populate_language_search_urls(&mut g.nodes);
        }
        // Backfill pre-v18 graphs (no stored release sections): the
        // split is derived from `description`, so old JSON gains it
        // here without a re-sweep.
        populate_release_sections(&mut g.nodes);
        // Backfill pre-v19 graphs (no stored asset facts): derived
        // from the asset names themselves, so old files gain them
        // without a new sweep.
        populate_release_asset_facts(&mut g.nodes);
        g.validate_seal()?;
        Ok(g)
    }

    pub fn new(nodes: Vec<Node>, mut edges: Vec<Edge>) -> Self {
        // Deterministic output: sort nodes by id, edges by (source, target, kind).
        let mut nodes = nodes;
        nodes.sort_by(|a, b| a.id.cmp(&b.id));
        edges.sort_by(|a, b| (&a.source, &a.target, a.kind).cmp(&(&b.source, &b.target, b.kind)));
        populate_language_search_urls(&mut nodes);
        populate_release_sections(&mut nodes);
        populate_release_asset_facts(&mut nodes);
        Self {
            schema_version: SCHEMA_VERSION,
            generated_at: Utc::now(),
            velocity_scope: VelocityScope::All,
            velocity_owner: None,
            nodes,
            edges,
        }
    }

    /// One rule for every layer call site: position earns its tag, and a
    /// default binary independently earns `Application` — nothing else
    /// does. Both directions is middleware; depended-upon is foundation;
    /// the edgeless are isolated. A consuming endpoint with no default
    /// binary and no dependents here claims no evidence either way, so
    /// it falls back to middleware (assumed transit — the private graph
    /// may depend on it where this data cannot see).
    pub fn classify_layers(fan_in: u32, fan_out: u32, has_default_binary: bool) -> BTreeSet<Layer> {
        let mut out = BTreeSet::new();
        if fan_in > 0 && fan_out > 0 {
            out.insert(Layer::Middleware);
        } else if fan_in > 0 {
            out.insert(Layer::Foundation);
        } else if fan_out == 0 {
            out.insert(Layer::Isolated);
        }
        if has_default_binary {
            out.insert(Layer::Application);
        }
        if out.is_empty() {
            out.insert(Layer::Middleware);
        }
        out
    }

    /// Joined tag display (`middleware · application`), enum order.
    pub fn layer_string(layer: &BTreeSet<Layer>) -> String {
        layer
            .iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join(" · ")
    }
    /// Node fan-in: count of incoming *dependence* edges (how many portfolio
    /// repos depend on this node). Associations never contribute.
    /// This is the "most depended-upon" ranking — no scope, no counting
    /// declaration sites.
    pub fn node_fan_in(&self) -> BTreeMap<String, u32> {
        let mut counts: BTreeMap<String, u32> = BTreeMap::new();
        for n in &self.nodes {
            counts.entry(n.id.clone()).or_insert(0);
        }
        for e in &self.edges {
            if e.kind.is_dependence() {
                *counts.entry(e.target.clone()).or_insert(0) += 1;
            }
        }
        counts
    }

    /// Node fan-out: count of outgoing *dependence* edges (how many
    /// portfolio repos this node depends on). Mirror of `node_fan_in`;
    /// associations never contribute.
    pub fn node_fan_out(&self) -> BTreeMap<String, u32> {
        let mut counts: BTreeMap<String, u32> = BTreeMap::new();
        for n in &self.nodes {
            counts.entry(n.id.clone()).or_insert(0);
        }
        for e in &self.edges {
            if e.kind.is_dependence() {
                *counts.entry(e.source.clone()).or_insert(0) += 1;
            }
        }
        counts
    }

    /// Ad-hoc layer recompute over `self`'s edges (same rule as
    /// `apply_layers`). The stored `Node.layer` tag set is the contract;
    /// this is for one-off queries on graphs that never went through
    /// ingestion.
    pub fn node_layers(&self) -> BTreeMap<String, BTreeSet<Layer>> {
        let fan_in = self.node_fan_in();
        let fan_out = self.node_fan_out();
        self.nodes
            .iter()
            .map(|n| {
                let i = fan_in.get(&n.id).copied().unwrap_or(0);
                let o = fan_out.get(&n.id).copied().unwrap_or(0);
                (
                    n.id.clone(),
                    Self::classify_layers(i, o, n.has_default_binary),
                )
            })
            .collect()
    }

    /// Single-node layer tags (same rule as `node_layers`).
    pub fn node_layer(&self, id: &str) -> BTreeSet<Layer> {
        let fan_in = self
            .edges
            .iter()
            .filter(|e| e.kind.is_dependence() && e.target == id)
            .count();
        let fan_out = self
            .edges
            .iter()
            .filter(|e| e.kind.is_dependence() && e.source == id)
            .count();
        let bin = self
            .nodes
            .iter()
            .find(|n| n.id == id)
            .is_some_and(|n| n.has_default_binary);
        Self::classify_layers(fan_in as u32, fan_out as u32, bin)
    }

    /// Ordering: fan-in desc, stability tiebreak (id asc). Pure helper for renderers.
    pub fn nodes_by_fan_in(&self) -> Vec<(&Node, u32)> {
        let counts = self.node_fan_in();
        let mut out: Vec<(&Node, u32)> = self
            .nodes
            .iter()
            .map(|n| (n, *counts.get(&n.id).unwrap_or(&0)))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.id.cmp(&b.0.id)));
        out
    }
}

/// Own-work repos: everything you actually contributed to. Non-forks always
/// count; forks count only when diverged (`ahead_by > 0` own commits) or
/// renamed from the parent (name differs from the upstream repo name).
/// Pristine forks never count. This is the workspace-wide filter for "did I
/// work on this repo" — renderers use it instead of re-deciding. (The
/// `visible` flag answers a different question: what the map draws, where
/// isolation and staleness also apply.)
pub fn is_own_work(node: &Node) -> bool {
    if !node.fork {
        return true;
    }
    if node.ahead_by.unwrap_or(0) > 0 {
        return true;
    }
    let Some(up) = node.upstream.as_deref() else {
        return false;
    };
    let parent = up.split('/').nth(1).unwrap_or(up);
    !parent.eq_ignore_ascii_case(&node.name)
}

/// Compute `visible` for every node per the locked rules:
///
/// - Private repos: `visible = false` always (they compute as transit nodes,
///   stripped before render — no nodes, stubs, links, counts, or deltas).
/// - Forks: excluded by default; re-admitted by (a) divergence (own ahead
///   commits > 0) or (b) load-bearing fan-in (a portfolio repo depends on the fork).
/// - Tier 3 isolation: >= 1 portfolio edge (in or out, dependence *or*
///   association) or omit. Study-forks pointing at other people's repos
///   self-omit here because their only edges leave the portfolio.
pub fn apply_visibility(nodes: &mut [Node], edges: &[Edge]) {
    let portfolio: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();

    // Portfolio-internal edges only (both endpoints in the collected set).
    // Private nodes still count as transit for fan-in purposes.
    let mut has_portfolio_edge: BTreeSet<String> = BTreeSet::new();
    let mut has_fanin: BTreeSet<String> = BTreeSet::new();
    for e in edges {
        let internal =
            portfolio.contains(e.source.as_str()) && portfolio.contains(e.target.as_str());
        if !internal {
            continue;
        }
        has_portfolio_edge.insert(e.source.clone());
        has_portfolio_edge.insert(e.target.clone());
        // Fan-in: someone in the portfolio depends *on* this node.
        // Any edge kind counts as structural fan-in for the fork rule;
        // the fan-in *count* (scoring) uses dependence edges only.
        has_fanin.insert(e.target.clone());
    }

    for n in nodes.iter_mut() {
        if n.private {
            n.visible = false;
            n.visible_reason = Some("private-transit: computes, stripped before render".into());
            continue;
        }
        if n.fork {
            let diverged = n.ahead_by.unwrap_or(0) > 0;
            let load_bearing = has_fanin.contains(n.id.as_str());
            if !diverged && !load_bearing {
                // Forks without divergence or fan-in are hidden even if they
                // would otherwise pass Tier 3 (e.g. a study fork whose only
                // portfolio edge is its upstream link out — not own work).
                // They still need a reason string for the digest.
                n.visible = false;
                n.visible_reason = Some("fork: neither diverged nor load-bearing".into());
                continue;
            }
            // Re-admitted forks still pass through Tier 3 below (labeled fork).
        }
        if has_portfolio_edge.contains(n.id.as_str()) {
            n.visible = true;
            n.visible_reason = Some(if n.fork {
                if n.ahead_by.unwrap_or(0) > 0 {
                    "fork: diverged (ahead of upstream), has portfolio edge".into()
                } else {
                    "fork: load-bearing fan-in, has portfolio edge".into()
                }
            } else {
                "tier3: >=1 portfolio edge".into()
            });
        } else {
            n.visible = false;
            n.visible_reason = Some("tier3: isolated, no portfolio edge".into());
        }
    }
}

/// Set `node.layer` for every node from *dependence* fan-in/fan-out
/// (`EdgeKind::is_dependence` only — workflow/docs/xrefs never count).
/// Call once on the true graph (private included) before `select_output`;
/// `public_subgraph` preserves the values verbatim, so the stored layer
/// is render-stable by construction. Re-running it on an already-stripped
/// public graph would give public-only values — don't; set once upstream.
pub fn apply_layers(nodes: &mut [Node], edges: &[Edge]) {
    use std::collections::BTreeMap;
    let mut fan_in: BTreeMap<&str, u32> = BTreeMap::new();
    let mut fan_out: BTreeMap<&str, u32> = BTreeMap::new();
    for e in edges.iter().filter(|e| e.kind.is_dependence()) {
        *fan_in.entry(e.target.as_str()).or_default() += 1;
        *fan_out.entry(e.source.as_str()).or_default() += 1;
    }
    for n in nodes.iter_mut() {
        let i = fan_in.get(n.id.as_str()).copied().unwrap_or(0);
        let o = fan_out.get(n.id.as_str()).copied().unwrap_or(0);
        n.layer = Graph::classify_layers(i, o, n.has_default_binary);
    }
}

/// Public subgraph: both endpoints public. Scoring sees the true graph;
/// all surfaces show this. Private nodes vanish entirely (no stubs).
pub fn public_subgraph(graph: &Graph) -> Graph {
    let public: BTreeSet<&str> = graph
        .nodes
        .iter()
        .filter(|n| !n.private)
        .map(|n| n.id.as_str())
        .collect();
    let nodes: Vec<Node> = graph.nodes.iter().filter(|n| !n.private).cloned().collect();
    let edges: Vec<Edge> = graph
        .edges
        .iter()
        .filter(|e| public.contains(e.source.as_str()) && public.contains(e.target.as_str()))
        .cloned()
        .collect();
    let mut out = Graph::new(nodes, edges);
    // `new` recomputes links over the public nodes only; restore the
    // true-graph verdicts instead (a language primary only on a private
    // node keeps its repo-search URL) — same verbatim-preservation rule
    // as `layer`.
    let urls: BTreeMap<&str, &BTreeMap<String, String>> = graph
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), &n.language_search_urls))
        .collect();
    for n in out.nodes.iter_mut() {
        if let Some(u) = urls.get(n.id.as_str()) {
            n.language_search_urls = (*u).clone();
        }
    }
    // Audit fields survive the strip: the public file must say what its
    // gauges summed and whose authorship they count.
    out.velocity_scope = graph.velocity_scope;
    out.velocity_owner = graph.velocity_owner.clone();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, fork: bool, private: bool, ahead_by: Option<u32>) -> Node {
        let (owner, name) = id.split_once('/').unwrap();
        Node {
            id: id.into(),
            owner: owner.into(),
            name: name.into(),
            fork,
            private,
            upstream: None,
            ahead_by,
            pushed_at: None,
            description: None,
            topics: vec![],
            language: None,
            languages: Default::default(),
            language_search_urls: Default::default(),
            homepage: None,
            stars: 0,
            forks_count: 0,
            open_issues: 0,
            license: None,
            archived: false,
            disabled: false,
            size_kb: 0,
            has_readme: false,
            has_llms_txt: false,
            has_agents_md: false,
            has_license_file: false,
            branch_heat: vec![],
            recent_prs: vec![],
            releases_total: 0,
            recent_releases: vec![],
            ci_usage_30d: Default::default(),
            visible: false,
            visible_reason: None,
            layer: std::collections::BTreeSet::from([Layer::Isolated]),
            has_default_binary: false,
            commits_1d: 0,
            commits_5d: 0,
            commits_15d: 0,
            commits_30d: 0,
            issues_open_1d: 0,
            issues_open_5d: 0,
            issues_open_15d: 0,
            issues_open_30d: 0,
            issues_closed_1d: 0,
            issues_closed_5d: 0,
            issues_closed_15d: 0,
            issues_closed_30d: 0,
            issue_comments_1d: 0,
            issue_comments_5d: 0,
            issue_comments_15d: 0,
            issue_comments_30d: 0,
            issue_labels: Default::default(),
            issue_label_colors: Default::default(),
            recent_issues: vec![],
            issue_heat: None,
            commit_heat: None,
            focus: None,
            last_commit_at: None,
        }
    }

    fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
        Edge {
            source: source.into(),
            target: target.into(),
            kind,
            declaring_branches: vec!["main".into()],
            recency: None,
            version: None,
        }
    }

    #[test]
    fn fork_excluded_by_default_diverged_readmitted() {
        let mut nodes = vec![
            node("me/a", false, false, None),
            node("me/study-fork", true, false, Some(0)),
            node("me/diverged-fork", true, false, Some(7)),
        ];
        let edges = vec![
            edge("me/a", "me/diverged-fork", EdgeKind::Manifest),
            // study-fork points at someone else's repo: no portfolio edge.
        ];
        apply_visibility(&mut nodes, &edges);
        let v: BTreeMap<_, _> = nodes.iter().map(|n| (n.id.as_str(), n.visible)).collect();
        assert!(v["me/a"]);
        assert!(!v["me/study-fork"]);
        // diverged fork with a portfolio edge (fan-in from me/a) is visible.
        assert!(v["me/diverged-fork"]);
    }

    #[test]
    fn load_bearing_fork_admitted_without_divergence() {
        let mut nodes = vec![
            node("me/app", false, false, None),
            node("me/load-bearing-fork", true, false, Some(0)),
        ];
        let edges = vec![edge("me/app", "me/load-bearing-fork", EdgeKind::Manifest)];
        apply_visibility(&mut nodes, &edges);
        assert!(
            nodes
                .iter()
                .find(|n| n.id == "me/load-bearing-fork")
                .unwrap()
                .visible
        );
    }

    #[test]
    fn tier3_isolates_edgeless_nodes() {
        let mut nodes = vec![
            node("me/a", false, false, None),
            node("me/lonely", false, false, None),
        ];
        let edges = vec![];
        apply_visibility(&mut nodes, &edges);
        assert!(!nodes.iter().find(|n| n.id == "me/lonely").unwrap().visible);
        assert!(!nodes.iter().find(|n| n.id == "me/a").unwrap().visible);
    }

    #[test]
    fn private_nodes_are_transit_but_stripped() {
        let mut nodes = vec![
            node("me/pub", false, false, None),
            node("me/secret", false, true, None),
        ];
        let edges = vec![edge("me/pub", "me/secret", EdgeKind::Manifest)];
        apply_visibility(&mut nodes, &edges);
        // Private computes (edge exists in the true graph) but is never visible.
        assert!(!nodes.iter().find(|n| n.id == "me/secret").unwrap().visible);
        let g = Graph::new(nodes, edges);
        let pub_g = public_subgraph(&g);
        assert!(pub_g.nodes.iter().all(|n| !n.private));
        assert!(pub_g.edges.is_empty(), "edge to private node must vanish");
    }

    #[test]
    fn fan_in_counts_dependence_only() {
        let g = Graph::new(
            vec![
                node("me/a", false, false, None),
                node("me/b", false, false, None),
            ],
            vec![
                edge("me/a", "me/b", EdgeKind::Manifest),
                edge("me/a", "me/b", EdgeKind::Workflow),
                edge("me/a", "me/b", EdgeKind::Docs),
            ],
        );
        assert_eq!(g.node_fan_in()["me/b"], 1);
    }

    #[test]
    fn layers_classify_position_plus_default_binary_tags() {
        // lib <- mid <- app, plus a loner with no dependence edges.
        // Position earns its tag; a binary-less chain top with no
        // dependents falls back to middleware (assumed transit).
        let g = Graph::new(
            vec![
                node("me/lib", false, false, None),
                node("me/mid", false, false, None),
                node("me/app", false, false, None),
                node("me/loner", false, false, None),
            ],
            vec![
                edge("me/mid", "me/lib", EdgeKind::Manifest),
                edge("me/app", "me/mid", EdgeKind::Manifest),
            ],
        );
        let layers = g.node_layers();
        assert_eq!(layers["me/lib"], BTreeSet::from([Layer::Foundation]));
        assert_eq!(layers["me/mid"], BTreeSet::from([Layer::Middleware]));
        assert_eq!(layers["me/app"], BTreeSet::from([Layer::Middleware]));
        assert_eq!(layers["me/loner"], BTreeSet::from([Layer::Isolated]));
        assert_eq!(g.node_layer("me/app"), BTreeSet::from([Layer::Middleware]));
    }

    #[test]
    fn layers_default_binary_adds_application_tag() {
        // Same shape, every node with a default binary: position tags
        // don't move, application joins them — including the loner.
        let bin = |id: &str| Node {
            has_default_binary: true,
            ..node(id, false, false, None)
        };
        let g = Graph::new(
            vec![bin("me/lib"), bin("me/mid"), bin("me/app"), bin("me/loner")],
            vec![
                edge("me/mid", "me/lib", EdgeKind::Manifest),
                edge("me/app", "me/mid", EdgeKind::Manifest),
            ],
        );
        let layers = g.node_layers();
        assert_eq!(
            layers["me/lib"],
            BTreeSet::from([Layer::Foundation, Layer::Application])
        );
        // term-wm case: transit positionally, default binary in hand —
        // both tags, which is the whole point of the set.
        assert_eq!(
            layers["me/mid"],
            BTreeSet::from([Layer::Middleware, Layer::Application])
        );
        assert_eq!(layers["me/app"], BTreeSet::from([Layer::Application]));
        assert_eq!(
            layers["me/loner"],
            BTreeSet::from([Layer::Isolated, Layer::Application])
        );
        assert_eq!(
            g.node_layer("me/loner"),
            BTreeSet::from([Layer::Isolated, Layer::Application])
        );
    }

    #[test]
    fn layers_ignore_association_kinds() {
        // A docs-only link must not promote either endpoint.
        let g = Graph::new(
            vec![
                node("me/a", false, false, None),
                node("me/b", false, false, None),
            ],
            vec![edge("me/a", "me/b", EdgeKind::Docs)],
        );
        assert_eq!(g.node_layer("me/a"), BTreeSet::from([Layer::Isolated]));
        assert_eq!(g.node_layer("me/b"), BTreeSet::from([Layer::Isolated]));
    }

    #[test]
    fn stored_layer_survives_public_strip_verbatim() {
        // Determinism contract: `apply_layers` runs once on the true graph
        // (private transit included); `public_subgraph` preserves the stored
        // value, so both lanes report the same layer. Here `me/app` is
        // middleware because the private `me/secret` uses it — that verdict
        // is identical before and after stripping.
        let mut nodes = vec![
            node("me/app", false, false, None),
            node("me/lib", false, false, None),
            node("me/secret", false, true, None),
        ];
        let edges = vec![
            edge("me/app", "me/lib", EdgeKind::Manifest),
            edge("me/secret", "me/app", EdgeKind::Manifest),
        ];
        apply_visibility(&mut nodes, &edges);
        apply_layers(&mut nodes, &edges);
        let g = Graph::new(nodes, edges);
        let stored =
            |gr: &Graph, id: &str| gr.nodes.iter().find(|n| n.id == id).unwrap().layer.clone();
        assert_eq!(stored(&g, "me/app"), BTreeSet::from([Layer::Middleware]));
        let pub_g = public_subgraph(&g);
        assert_eq!(
            stored(&pub_g, "me/app"),
            BTreeSet::from([Layer::Middleware])
        );
        assert_eq!(
            stored(&pub_g, "me/lib"),
            BTreeSet::from([Layer::Foundation])
        );
    }

    #[test]
    fn commit_heat_compares_5d_against_own_30d_baseline() {
        let mut n = node("me/a", false, false, None);
        // Recent-heavy: 2/1d, 10/5d, 20/15d vs 30/30d — heating.
        n.commits_1d = 2;
        n.commits_5d = 10;
        n.commits_15d = 20;
        n.commits_30d = 30;
        assert!((n.commit_heat().unwrap() - 1.7778).abs() < 1e-4);
        // Flat: every window at its pro-rata share — steady 1.0.
        n.commits_1d = 1;
        n.commits_5d = 5;
        n.commits_15d = 15;
        assert!((n.commit_heat().unwrap() - 1.0).abs() < 1e-6);
        // No 30d baseline: no ratio (dormant when windows are 0 too).
        n.commits_1d = 0;
        n.commits_5d = 0;
        n.commits_15d = 0;
        n.commits_30d = 0;
        assert_eq!(n.commit_heat(), None);
        // Fresh (activity, no baseline): still None — check commits_5d.
        n.commits_5d = 3;
        assert_eq!(n.commit_heat(), None);
    }

    #[test]
    fn ci_usage_labels_and_total() {
        let mut u = CiUsage::default();
        assert!(u.label_sets().is_empty());
        assert_eq!(u.total_minutes(), 0.0);
        u.runs_sampled = 3;
        u.jobs = 5;
        u.minutes_by_label.insert("ubuntu-latest".into(), 12.5);
        u.minutes_by_label.insert("macos-14".into(), 4.0);
        u.minutes_by_label
            .insert("Linux+self-hosted+X64".into(), 0.0);
        assert_eq!(
            u.label_sets(),
            vec![
                "Linux+self-hosted+X64".to_string(),
                "macos-14".to_string(),
                "ubuntu-latest".to_string()
            ]
        );
        assert!((u.total_minutes() - 16.5).abs() < 1e-6);
    }

    #[test]
    fn display_languages_prefers_breakdown_hottest_first() {
        // Breakdown present: bytes desc, name asc on ties.
        let mut n = node("me/a", false, false, None);
        n.languages = BTreeMap::from([
            ("Python".to_string(), 300u64),
            ("Rust".to_string(), 700u64),
            ("Shell".to_string(), 700u64),
        ]);
        n.language = Some("Rust".into());
        assert_eq!(n.display_languages(), vec!["Rust", "Shell", "Python"]);
        // Empty map (pre-v13 JSON, failed fetch): falls back to primary.
        let mut m = node("me/b", false, false, None);
        m.language = Some("Go".into());
        assert_eq!(m.display_languages(), vec!["Go"]);
        // Neither: no pills, same rule as the strip.
        assert!(
            node("me/c", false, false, None)
                .display_languages()
                .is_empty()
        );
        // Old JSON without the field still parses (backward compatible).
        let old: Node = serde_json::from_str(
            r#"{"id":"me/o","owner":"me","name":"o","fork":false,"private":false,"visible":true}"#,
        )
        .unwrap();
        assert!(old.languages.is_empty());
        assert!(old.display_languages().is_empty());
    }

    #[test]
    fn language_search_urls_repo_when_primary_code_when_never_primary() {
        // Rust is primary somewhere: repo search (non-empty by
        // construction). Makefile is breakdown-only: code search (repo
        // search would be empty — the API returns zero repos for
        // `user:jzombie language:Makefile`).
        let mut a = node("me/a", false, false, None);
        a.language = Some("Rust".into());
        a.languages = BTreeMap::from([
            ("Rust".to_string(), 900u64),
            ("Makefile".to_string(), 100u64),
        ]);
        let mut b = node("me/b", false, false, None);
        b.language = Some("Rust".into());
        b.languages = BTreeMap::from([("Rust".to_string(), 500u64)]);
        let g = Graph::new(vec![a, b], vec![]);
        let urls = &g
            .nodes
            .iter()
            .find(|n| n.id == "me/a")
            .unwrap()
            .language_search_urls;
        assert_eq!(
            urls["Rust"],
            "https://github.com/search?q=user%3Ame+language%3ARust&type=repositories"
        );
        assert_eq!(
            urls["Makefile"],
            "https://github.com/search?q=user%3Ame+language%3AMakefile&type=code"
        );
    }

    #[test]
    fn language_search_urls_quote_spaced_names() {
        // `Go Template` quoted: an unquoted `language:Go Template`
        // parses as `language:Go` plus free text and misses.
        let mut a = node("me/a", false, false, None);
        a.language = Some("Go Template".into());
        let g = Graph::new(vec![a], vec![]);
        let urls = &g.nodes[0].language_search_urls;
        assert_eq!(
            urls["Go Template"],
            "https://github.com/search?q=user%3Ame+language%3A%22Go%20Template%22&type=repositories"
        );
        assert_eq!(
            language_code_search_url("me", "C++"),
            "https://github.com/search?q=user%3Ame+language%3AC%2B%2B&type=code"
        );
    }

    #[test]
    fn language_search_urls_backfilled_on_old_json() {
        // Pre-v14 JSON carries no links: `from_json` fills them with the
        // same rule as `new`, so old graphs render working pills.
        let mut a = node("me/a", false, false, None);
        a.language = Some("Rust".into());
        a.languages = BTreeMap::from([
            ("Rust".to_string(), 900u64),
            ("Makefile".to_string(), 100u64),
        ]);
        let mut g = Graph::new(vec![a], vec![]);
        for n in g.nodes.iter_mut() {
            n.language_search_urls.clear();
        }
        g.schema_version = 13;
        let text = serde_json::to_string(&g).unwrap();
        let back = Graph::from_json(&text).unwrap();
        let urls = &back.nodes[0].language_search_urls;
        assert!(urls["Rust"].ends_with("&type=repositories"));
        assert!(urls["Makefile"].ends_with("&type=code"));
    }

    #[test]
    fn public_subgraph_preserves_true_graph_links() {
        // A language primary only on the private node keeps its
        // repo-search URL after stripping (same rule as `layer`).
        let mut pub_n = node("me/pub", false, false, None);
        pub_n.languages = BTreeMap::from([("Makefile".to_string(), 50u64)]);
        let mut sec = node("me/secret", false, true, None);
        sec.language = Some("Makefile".into());
        let edges = vec![edge("me/pub", "me/secret", EdgeKind::Manifest)];
        let g = Graph::new(vec![pub_n, sec], edges);
        let pub_g = public_subgraph(&g);
        let urls = &pub_g
            .nodes
            .iter()
            .find(|n| n.id == "me/pub")
            .unwrap()
            .language_search_urls;
        assert!(
            urls["Makefile"].ends_with("&type=repositories"),
            "true-graph verdict preserved: {urls:?}"
        );
    }

    #[test]
    fn focus_penalizes_idle_months() {
        use chrono::TimeZone;
        let now = chrono::Utc.with_ymd_and_hms(2026, 11, 8, 12, 0, 0).unwrap();
        let mut n = node("me/a", false, false, None);
        // Flat baseline, pushed today: 1.0 - 0 = 1.0.
        n.commits_1d = 1;
        n.commits_5d = 5;
        n.commits_15d = 15;
        n.commits_30d = 30;
        n.pushed_at = Some(now);
        assert!((n.focus(&now).unwrap() - 1.0).abs() < 1e-6);
        // Same velocity, quiet 60 days: 0.0 - 2.0 = -2.0.
        n.commits_1d = 0;
        n.commits_5d = 0;
        n.commits_15d = 0;
        n.commits_30d = 4;
        n.pushed_at = Some(now - chrono::Duration::days(60));
        assert!((n.focus(&now).unwrap() + 2.0).abs() < 1e-6);
        // Dormant 250 days, no baseline: 0.0 - 8.33 sinks deep.
        n.commits_5d = 0;
        n.commits_30d = 0;
        n.pushed_at = Some(now - chrono::Duration::days(250));
        assert!(n.focus(&now).unwrap() < -8.0);
        // Unknown push: no focus.
        n.pushed_at = None;
        assert_eq!(n.focus(&now), None);
    }

    #[test]
    fn focus_averages_commit_and_issue_heats() {
        use chrono::TimeZone;
        let now = chrono::Utc.with_ymd_and_hms(2026, 11, 8, 12, 0, 0).unwrap();
        // Commits-only repo: unchanged behavior — triage-free scores on
        // commits alone (flat 1.0, pushed today).
        let mut n = node("me/a", false, false, None);
        n.commits_1d = 1;
        n.commits_5d = 5;
        n.commits_15d = 15;
        n.commits_30d = 30;
        n.pushed_at = Some(now);
        assert!((n.focus(&now).unwrap() - 1.0).abs() < 1e-6);
        // Triage-only week (no commits, hot comment volume): scores on
        // issues alone — more comments, more focus.
        n.commits_1d = 0;
        n.commits_5d = 0;
        n.commits_15d = 0;
        n.commits_30d = 0;
        n.issue_comments_1d = 2;
        n.issue_comments_5d = 6;
        n.issue_comments_15d = 9;
        n.issue_comments_30d = 9;
        let ih = n.issue_heat().unwrap();
        assert!((n.focus(&now).unwrap() - ih).abs() < 1e-6);
        assert!(ih > 1.0, "recent-heavy commenting reads hot");
        // Open threads without comments log but never score: untouched
        // backlog is not focus.
        n.issue_comments_1d = 0;
        n.issue_comments_5d = 0;
        n.issue_comments_15d = 0;
        n.issue_comments_30d = 0;
        n.issues_open_30d = 9;
        assert_eq!(n.issue_heat(), None);
        assert!(n.focus(&now).unwrap().abs() < 1e-6);
        // Both hot: the mean, never the sum — no double-counted spike.
        n.commits_1d = 1;
        n.commits_5d = 5;
        n.commits_15d = 15;
        n.commits_30d = 30;
        n.issue_comments_1d = 2;
        n.issue_comments_5d = 6;
        n.issue_comments_15d = 9;
        n.issue_comments_30d = 9;
        let ch = n.commit_heat().unwrap();
        let ih = n.issue_heat().unwrap();
        assert!((n.focus(&now).unwrap() - (ch + ih) / 2.0).abs() < 1e-6);
    }

    #[test]
    fn markdown_sections_split_at_top_level_headings() {
        // The shape the autorelease notes actually ship: an install
        // section with deeper sub-headings, then the changelog
        // section. Both stay, in order, sub-headings in the body.
        let text = "## Install demo v1\n\nSupported platforms: Linux.\n\n### Linux and macOS\n\n```\ncurl demo | bash\n```\n\n## [1.0.0] - 2026-12-24\n\n### Added\n\n- A thing.\n";
        let sections = split_markdown_sections(text);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].heading.as_deref(), Some("Install demo v1"));
        assert!(sections[0].body.starts_with("Supported platforms: Linux."));
        assert!(sections[0].body.contains("### Linux and macOS"));
        assert!(sections[0].body.contains("curl demo | bash"));
        assert_eq!(sections[1].heading.as_deref(), Some("[1.0.0] - 2026-12-24"));
        assert_eq!(sections[1].body, "### Added\n\n- A thing.");
    }

    #[test]
    fn markdown_sections_keep_preamble_and_fenced_hash_lines() {
        // Text before the first heading is a headless section, and
        // a `#` line inside a code fence is code, not a heading:
        // pulldown-cmark decides both, no line scanning of our own.
        let text = "intro words here\n\n```\n## not a heading\n```\n\n# Title\n\nbody text\n";
        let sections = split_markdown_sections(text);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].heading, None);
        assert!(sections[0].body.contains("## not a heading"));
        assert_eq!(sections[1].heading.as_deref(), Some("Title"));
        assert_eq!(sections[1].body, "body text");
    }

    #[test]
    fn markdown_sections_without_headings_is_one_headless_section() {
        let sections = split_markdown_sections("just some notes\n");
        assert_eq!(
            sections,
            vec![MarkdownSection {
                heading: None,
                body: "just some notes".into(),
            }]
        );
        assert!(split_markdown_sections("  \n\n").is_empty());
        assert!(split_markdown_sections("").is_empty());
    }

    #[test]
    fn release_sections_backfilled_on_old_json() {
        // Pre-v18 JSON carries no sections: `from_json` derives them
        // from `description`, same rule as `new`.
        let mut a = node("me/a", false, false, None);
        a.recent_releases = vec![RecentRelease {
            tag_name: "v1".into(),
            name: None,
            description: Some("## Install demo v1\n\ninstall words here\n\n## [1.0.0] - 2026-12-24\n\n- A thing.\n".into()),
            description_sections: vec![],
            published_at: None,
            is_draft: false,
            is_prerelease: false,
            url: None,
            assets: vec![],
            assets_total: 0,
            upstream_release_notes: None,
            install_md: None,
            installers_json: None,
            products: vec![],
            primary_product: None,
        }];
        let mut g = Graph::new(vec![a], vec![]);
        for n in g.nodes.iter_mut() {
            for r in n.recent_releases.iter_mut() {
                assert_eq!(r.description_sections.len(), 2, "new() fills sections");
                r.description_sections.clear();
            }
        }
        g.schema_version = 17;
        let text = serde_json::to_string(&g).unwrap();
        assert!(!text.contains("description_sections"), "old shape: {text}");
        let back = Graph::from_json(&text).unwrap();
        let sections = &back.nodes[0].recent_releases[0].description_sections;
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[1].heading.as_deref(), Some("[1.0.0] - 2026-12-24"));
        assert_eq!(sections[1].body, "- A thing.");
        // And the sections pass the seal on the way back out.
        back.validate_seal().unwrap();
    }

    #[test]
    fn release_asset_facts_derive_from_names() {
        assert_eq!(
            release_asset_platform("oxdock-render-aarch64-apple-darwin.tar.gz").as_deref(),
            Some("macOS ARM64")
        );
        assert_eq!(
            release_asset_product("oxdock-render-aarch64-apple-darwin.tar.gz").as_deref(),
            Some("oxdock-render")
        );
        assert_eq!(
            release_asset_product("docker-embed-chat-example-x86_64-pc-windows-msvc.tar.gz")
                .as_deref(),
            Some("docker-embed-chat-example")
        );
        assert_eq!(
            release_asset_platform("qemu-portable-win-x64-UCRT64-11.2.0.zip").as_deref(),
            Some("Windows x64")
        );
        assert_eq!(
            release_asset_product("qemu-portable-win-arm64-CLANGARM64-11.2.0.zip").as_deref(),
            Some("qemu-portable")
        );
        assert_eq!(release_asset_product("install.sh"), None);
        assert_eq!(release_asset_platform("SHA256SUMS"), None);
        assert_eq!(release_asset_product("tool.tar.gz"), None);
    }

    fn release_with_assets(
        names: &[&str],
        installers_json: Option<serde_json::Value>,
    ) -> RecentRelease {
        RecentRelease {
            tag_name: "v1".into(),
            name: None,
            description: None,
            description_sections: vec![],
            published_at: None,
            is_draft: false,
            is_prerelease: false,
            url: None,
            assets: names
                .iter()
                .map(|name| ReleaseAsset {
                    name: (*name).into(),
                    size: 1,
                    content_type: None,
                    download_url: None,
                    download_count: 0,
                    product: None,
                    platform: None,
                })
                .collect(),
            assets_total: names.len() as u32,
            upstream_release_notes: None,
            install_md: None,
            installers_json,
            products: vec![],
            primary_product: None,
        }
    }

    #[test]
    fn license_expression_dual_only_with_both_files() {
        let dual = ["LICENSE-MIT".to_string(), "LICENSE-APACHE".to_string()];
        assert_eq!(
            license_expression(Some("Apache-2.0"), &dual).as_deref(),
            Some("MIT OR Apache-2.0")
        );
        // Both files win even when the API detected neither.
        assert_eq!(
            license_expression(None, &dual).as_deref(),
            Some("MIT OR Apache-2.0")
        );
        // Single LICENSE file (simd/oxdock shape): API value stands.
        assert_eq!(
            license_expression(Some("Apache-2.0"), &["LICENSE".to_string()]).as_deref(),
            Some("Apache-2.0")
        );
        // One of the pair alone is not dual.
        assert_eq!(
            license_expression(Some("MIT"), &["LICENSE-MIT".to_string()]).as_deref(),
            Some("MIT")
        );
        assert_eq!(license_expression(Some("NOASSERTION"), &[]), None);
        assert_eq!(license_expression(None, &[]), None);
    }

    #[test]
    fn release_asset_facts_backfilled_on_new_and_old_json() {
        // No installers_json (docker-embed shape): products come
        // from the asset names alone, primary is the shortest.
        let mut a = node("me/rust-docker-embed", false, false, None);
        a.recent_releases = vec![release_with_assets(
            &[
                "docker-embed-aarch64-unknown-linux-musl.tar.gz",
                "docker-embed-chat-example-aarch64-unknown-linux-musl.tar.gz",
                "SHA256SUMS",
            ],
            None,
        )];
        let mut g = Graph::new(vec![a], vec![]);
        let release = &g.nodes[0].recent_releases[0];
        assert_eq!(release.assets[0].product.as_deref(), Some("docker-embed"));
        assert_eq!(release.assets[0].platform.as_deref(), Some("Linux ARM64"));
        assert_eq!(release.assets[2].product, None);
        assert_eq!(
            release.products,
            vec![
                "docker-embed".to_string(),
                "docker-embed-chat-example".to_string()
            ]
        );
        assert_eq!(release.primary_product.as_deref(), Some("docker-embed"));

        // Declared products keep declared order and win primary.
        let declared = serde_json::json!({
            "schema": 1,
            "product": "oxdock",
            "variant": "generic",
            "version": "0.62.0-alpha",
            "tag": "v0.62.0-alpha",
            "generator": {"name": "fixture", "version": "0"},
            "products": ["oxdock", "oxdock-render"],
            "installers": [],
            "commands": [],
            "instructions": "INSTALL.md",
            "checksums": "SHA256SUMS",
        });
        let mut b = node("me/rust-oxdock", false, false, None);
        b.recent_releases = vec![release_with_assets(
            &[
                "oxdock-render-x86_64-unknown-linux-musl.tar.gz",
                "oxdock-x86_64-unknown-linux-musl.tar.gz",
            ],
            Some(declared),
        )];
        g.nodes.push(b);
        let mut g2 = Graph::new(g.nodes, vec![]);
        // Old-shape JSON (no stored facts, schema 18) backfills on read.
        for n in g2.nodes.iter_mut() {
            for r in n.recent_releases.iter_mut() {
                r.products.clear();
                r.primary_product = None;
                for a in r.assets.iter_mut() {
                    a.product = None;
                    a.platform = None;
                }
            }
        }
        g2.schema_version = 18;
        let text = serde_json::to_string(&g2).unwrap();
        assert!(
            !text.contains("primary_product") && !text.contains("\"platform\""),
            "old shape: {text}"
        );
        let back = Graph::from_json(&text).unwrap();
        let ox = back
            .nodes
            .iter()
            .find(|n| n.name == "rust-oxdock")
            .expect("oxdock node");
        let release = &ox.recent_releases[0];
        assert_eq!(
            release.products,
            vec!["oxdock".to_string(), "oxdock-render".to_string()]
        );
        assert_eq!(release.primary_product.as_deref(), Some("oxdock"));
        assert_eq!(release.assets[0].product.as_deref(), Some("oxdock-render"));
        back.validate_seal().unwrap();
    }
}
