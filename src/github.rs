use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT};
use reqwest_drive::{ClientBuilder, ClientWithMiddleware, DriveThrottleBackoff, ThrottlePolicy};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

/// Single User-Agent for every HTTP client in this crate.
pub const USER_AGENT_STR: &str = "jzombie-graph/0.1";

/// Hard cap for release-asset text downloads (`upstream-release-notes.md`,
/// `INSTALL.md`, `installers.json`): fail-open to `None` above this.
/// Bounds memory per asset and committed JSON size
/// (`portfolio-graph.json` must stay committable).
pub const RELEASE_ASSET_TEXT_MAX_BYTES: u64 = 64 * 1024;

/// Back-compat name for the release-asset text cap (schema v15 named it
/// for its then-only asset); same value, kept for existing readers.
pub const UPSTREAM_NOTES_MAX_BYTES: u64 = RELEASE_ASSET_TEXT_MAX_BYTES;

/// Release asset carrying the upstream project's own release notes.
pub const UPSTREAM_RELEASE_NOTES_ASSET: &str = "upstream-release-notes.md";
/// Release asset carrying the release's installation instructions.
/// Matched case-insensitively (`INSTALL.md`, `install.md`, …).
pub const INSTALL_MD_ASSET: &str = "INSTALL.md";
/// Release asset carrying the installers index: absolute
/// installer URLs and per-product commands, spliced into the
/// graph verbatim as JSON. Matched case-insensitively.
pub const INSTALLERS_JSON_ASSET: &str = "installers.json";

/// Minimal repo metadata from the REST API. `fork` rides along as fact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoMeta {
    pub full_name: String,
    pub owner: String,
    pub name: String,
    pub fork: bool,
    pub private: bool,
    pub default_branch: String,
    pub parent_full_name: Option<String>,
    /// Last push to the repo (API `pushed_at`). Display fact only, never scored.
    /// Free in the enumerate/get responses — zero extra calls.
    pub pushed_at: Option<DateTime<Utc>>,
    /// Repo-about facts (API-native, free in the same responses).
    /// Display only, never scored. Stripped with private nodes.
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    // Tier-0 magnet signals: free in enumerate/get, display only, never scored.
    #[serde(default)]
    pub stars: u32,
    #[serde(default)]
    pub forks_count: u32,
    #[serde(default)]
    pub open_issues: u32,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub size_kb: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Branch {
    pub name: String,
    pub sha: String,
}

/// Recursive tree listing plus the API `truncated` flag.
#[derive(Debug, Clone)]
pub struct TreeListing {
    pub paths: Vec<String>,
    /// blob path -> git oid (only for `type == "blob"` entries).
    /// Lets `blob_batch` fetch by oid in one GraphQL call, no per-file REST.
    pub oids: BTreeMap<String, String>,
    /// blob path -> byte size from the tree (0 when unknown).
    /// Lets packing exclude >128 KiB blobs up front.
    pub sizes: BTreeMap<String, u64>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiRepo {
    full_name: String,
    name: String,
    owner: ApiOwner,
    fork: bool,
    private: bool,
    default_branch: Option<String>,
    parent: Option<ApiParent>,
    pushed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    topics: Option<Vec<String>>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    homepage: Option<String>,
    // Tier-0 magnet signals: free in the same responses, display only.
    #[serde(default)]
    stargazers_count: u32,
    #[serde(default)]
    forks_count: u32,
    #[serde(default)]
    open_issues_count: u32,
    #[serde(default)]
    license: Option<ApiLicense>,
    #[serde(default)]
    archived: bool,
    #[serde(default)]
    disabled: bool,
    #[serde(default)]
    size: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiLicense {
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    spdx_id: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiParent {
    full_name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiOwner {
    login: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiBranch {
    name: String,
    commit: ApiCommit,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiCommit {
    sha: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiContents {
    encoding: Option<String>,
    content: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiCompare {
    ahead_by: Option<u32>,
    #[serde(default)]
    total_commits: u32,
    #[serde(default)]
    commits: Vec<ApiCompareCommit>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiCompareCommit {
    sha: String,
    author: Option<ApiSimpleUser>,
    committer: Option<ApiSimpleUser>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiSimpleUser {
    login: Option<String>,
}

/// Own-ahead commits: ahead commits authored (or committed) by the repo
/// owner. Pure function over one compare page — unit-tested directly.
fn own_ahead_commits<'a>(
    commits: impl IntoIterator<Item = &'a ApiCompareCommit>,
    owner: &str,
) -> usize {
    commits
        .into_iter()
        .filter(|c| is_owner_commit(c, owner))
        .count()
}

fn is_owner_commit(c: &ApiCompareCommit, owner: &str) -> bool {
    c.author
        .as_ref()
        .and_then(|a| a.login.as_deref())
        .or_else(|| c.committer.as_ref().and_then(|a| a.login.as_deref()))
        .is_some_and(|login| login.eq_ignore_ascii_case(owner))
}

/// Own-ahead divergence for forks: `(raw_ahead, owner_authored)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AheadBy {
    pub raw: u32,
    pub own: u32,
}

/// OID-addressed blob fetch outcome: binary blobs skip the REST fallback,
/// only `Missing` (truncated / null-text / errored alias) retries via `git_blob`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlobFetch {
    Text(String),
    /// Known binary (`isBinary`) — never a manifest/source; skip `git_blob`.
    Binary,
    /// Retryable miss: truncated, null text, or errored alias.
    Missing,
}

#[derive(Debug, Clone)]
pub struct GitHubClient {
    http: ClientWithMiddleware,
    /// No-retry client for fail-open existence probes (`file_content`
    /// fallback). The drive middleware retries every non-2xx including
    /// 404s, so routing missing-manifest probes through it costs
    /// `1 + max_retries` per miss. `raw` makes a 404 cost exactly 1 call.
    raw: reqwest::Client,
    /// Unauthenticated client for release-asset downloads (`downloadUrl`
    /// is a `github.com` web URL, never an API endpoint). Carries
    /// `USER_AGENT_STR` only — no `Authorization`, so the PAT cannot ride
    /// to download hosts or redirects. Reused across calls, never rebuilt
    /// per asset.
    asset_http: reqwest::Client,
    token: String,
    api_base: String,
}

fn repo_meta_from_api(r: ApiRepo) -> RepoMeta {
    let license = r.license.as_ref().and_then(|l| {
        l.spdx_id
            .clone()
            .or_else(|| l.key.clone())
            .or_else(|| l.name.clone())
            .filter(|s| !s.is_empty() && s != "NOASSERTION")
    });
    RepoMeta {
        full_name: r.full_name,
        owner: r.owner.login,
        name: r.name,
        fork: r.fork,
        private: r.private,
        default_branch: r.default_branch.unwrap_or_else(|| "main".into()),
        parent_full_name: r.parent.map(|p| p.full_name),
        pushed_at: r.pushed_at,
        description: r.description,
        topics: r.topics.unwrap_or_default(),
        language: r.language,
        homepage: r.homepage.filter(|h| !h.is_empty()),
        stars: r.stargazers_count,
        forks_count: r.forks_count,
        open_issues: r.open_issues_count,
        license,
        archived: r.archived,
        disabled: r.disabled,
        size_kb: r.size,
    }
}

impl GitHubClient {
    pub fn new(token: String) -> Result<Self> {
        Self::with_base(token, "https://api.github.com".into())
    }

    pub fn with_base(token: String, api_base: String) -> Result<Self> {
        anyhow::ensure!(
            !token.is_empty(),
            "GitHub token is empty (set JZOMBIE_GRAPH_TOKEN or pass --allow-unauthenticated explicitly)"
        );
        Self::with_base_optional(token, api_base, false)
    }

    /// Empty token only when the caller explicitly opts in
    /// (`--allow-unauthenticated`). Never silent: default path still bails.
    pub fn with_base_optional(
        token: String,
        api_base: String,
        allow_unauthenticated: bool,
    ) -> Result<Self> {
        anyhow::ensure!(
            !token.is_empty() || allow_unauthenticated,
            "GitHub token is empty (set JZOMBIE_GRAPH_TOKEN or pass --allow-unauthenticated explicitly)"
        );
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/vnd.github+json"),
        );
        if !token.is_empty() {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {token}"))
                    .context("token is not a valid header value")?,
            );
        }
        headers.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT_STR));
        let raw = reqwest::Client::builder()
            .default_headers(headers.clone())
            .timeout(Duration::from_secs(30))
            .build()
            .context("building HTTP client")?;
        let inner = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .build()
            .context("building HTTP client")?;
        // Reuse `rust-reqwest-drive` for retries, backoff, and concurrency
        // limiting (spec: no new client logic). Throttle-only mode — no cache
        // file; the store/privacy rule keeps all cache state out of this repo.
        // `http` retries (velocity/tree/CI); `raw` never retries (fail-open probes).
        let throttle = DriveThrottleBackoff::without_cache(ThrottlePolicy {
            base_delay_ms: 200,
            adaptive_jitter_ms: 100,
            max_concurrent: 5,
            max_retries: 3,
        });
        let http = ClientBuilder::new(inner).with(throttle).build();
        let asset_http = reqwest::Client::builder()
            .user_agent(USER_AGENT_STR)
            // Production enforces HTTPS on initial + redirect hops. Unit
            // tests override this client (see `test_client_for`) to allow
            // loopback HTTP.
            .https_only(true)
            .timeout(Duration::from_secs(30))
            .build()
            .context("building asset client")?;
        Ok(Self {
            http,
            raw,
            asset_http,
            token: token.clone(),
            api_base: api_base.trim_end_matches('/').to_string(),
        })
    }

    /// GET via the drive middleware (retries + exponential backoff on
    /// failures, concurrency-limited). Used for real data (enumerate / tree /
    /// velocity / CI) where a retry can save the sweep. Never used for
    /// fail-open existence probes — those go through `raw` so a 404 costs
    /// exactly 1 call instead of `1 + max_retries`.
    async fn get_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T> {
        let resp = self.http.get(url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            anyhow::bail!("{url}: HTTP {status}");
        }
        resp.json::<T>()
            .await
            .with_context(|| format!("decoding {url}"))
    }

    /// Enumerate everything owned by the user/org, forks included.
    /// Paginates (`per_page=100`) until a short page.
    pub async fn enumerate_repos(
        &self,
        user: Option<&str>,
        org: Option<&str>,
        include_forks: bool,
    ) -> Result<Vec<RepoMeta>> {
        let (kind, login) = match (user, org) {
            (Some(u), None) => ("users", u),
            (None, Some(o)) => ("orgs", o),
            _ => anyhow::bail!("enumerate needs exactly one of user/org"),
        };
        let mut out = vec![];
        let mut page = 1u32;
        loop {
            let url = format!(
                "{}/{}/{}/repos?per_page=100&page={page}&type=all&sort=full_name",
                self.api_base, kind, login
            );
            let batch: Vec<ApiRepo> = self.get_json(&url).await?;
            let n = batch.len();
            for r in batch {
                if r.fork && !include_forks {
                    continue;
                }
                out.push(repo_meta_from_api(r));
            }
            if n < 100 {
                break;
            }
            page += 1;
        }
        out.sort_by(|a, b| a.full_name.cmp(&b.full_name));
        Ok(out)
    }

    pub async fn get_repo(&self, full_name: &str) -> Result<RepoMeta> {
        let url = format!("{}/repos/{full_name}", self.api_base);
        let r: ApiRepo = self.get_json(&url).await?;
        Ok(repo_meta_from_api(r))
    }

    /// Recursive git tree (paths + blob oids + sizes). Used for workspace members
    /// (`crates/` subdirs collapse to the repo node) and use-site file discovery.
    /// Returns paths plus the API `truncated` flag — callers log truncation
    /// to the briefing digest (silent truncation hid workspace members).
    /// `oids` feeds `blob_batch` so file bodies cost 1 GraphQL call, not N REST.
    /// `sizes` feeds size-aware packing (large lockfiles excluded up front).
    pub async fn tree_paths(&self, full_name: &str, sha: &str) -> Result<TreeListing> {
        #[derive(Deserialize)]
        struct Tree {
            tree: Vec<TreeEntry>,
            #[serde(default)]
            truncated: bool,
        }
        #[derive(Deserialize)]
        struct TreeEntry {
            path: String,
            #[serde(rename = "type")]
            entry_type: String,
            sha: String,
            size: Option<u64>,
        }
        let url = format!(
            "{}/repos/{full_name}/git/trees/{sha}?recursive=1",
            self.api_base
        );
        let t: Tree = self.get_json(&url).await?;
        let mut paths = Vec::with_capacity(t.tree.len());
        let mut oids = BTreeMap::new();
        let mut sizes = BTreeMap::new();
        for e in t.tree {
            if e.entry_type == "blob" {
                oids.insert(e.path.clone(), e.sha.clone());
                sizes.insert(e.path.clone(), e.size.unwrap_or(0));
            }
            paths.push(e.path);
        }
        Ok(TreeListing {
            paths,
            oids,
            sizes,
            truncated: t.truncated,
        })
    }

    /// OID-addressed blob batch: one GraphQL call fetches small file bodies
    /// for a single repo (`repository.object(oid)` per alias).
    /// Callers pack by `<= 25` blobs AND `<= 512 KiB` aggregate tree size and
    /// exclude `> 128 KiB` blobs up front (those go straight to `git_blob`).
    /// Returns per-oid `BlobFetch` (`Binary` skips REST; `Missing` retries).
    /// Whole-query failure is `Err` so the caller can fall back per-file.
    pub async fn blob_batch(
        &self,
        owner: &str,
        name: &str,
        oids: &[String],
    ) -> Result<Vec<BlobFetch>> {
        if oids.is_empty() {
            return Ok(vec![]);
        }
        anyhow::ensure!(oids.len() <= 25, "blob_batch capped at 25 oids/call");
        let mut q = String::from(
            "query($owner: String!, $name: String!) { repository(owner: $owner, name: $name) {",
        );
        for (i, oid) in oids.iter().enumerate() {
            q.push_str(&format!(
                "b{i}: object(oid: {oid:?}) {{ ... on Blob {{ isBinary isTruncated text }} }} "
            ));
        }
        q.push_str("} }");
        let body = serde_json::json!({
            "query": q,
            "variables": { "owner": owner, "name": name },
        });
        let url = format!("{}/graphql", self.api_base);
        let resp = self.http.post(&url).json(&body).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("{url}: HTTP {}", resp.status());
        }
        let v: serde_json::Value = resp.json().await?;
        if v.get("data").is_none_or(|d| d.is_null()) && v.get("errors").is_some() {
            anyhow::bail!("blob_batch graphql errors: {}", v["errors"]);
        }
        let mut out = Vec::with_capacity(oids.len());
        for i in 0..oids.len() {
            let base = format!("/data/repository/b{i}");
            let binary = v
                .pointer(&format!("{base}/isBinary"))
                .and_then(|b| b.as_bool())
                .unwrap_or(false);
            if binary {
                out.push(BlobFetch::Binary);
                continue;
            }
            let truncated = v
                .pointer(&format!("{base}/isTruncated"))
                .and_then(|b| b.as_bool())
                .unwrap_or(false);
            let text = if truncated {
                None
            } else {
                v.pointer(&format!("{base}/text"))
                    .and_then(|t| t.as_str())
                    .map(|s| s.to_string())
            };
            match text {
                Some(t) => out.push(BlobFetch::Text(t)),
                None => out.push(BlobFetch::Missing),
            }
        }
        Ok(out)
    }

    /// Resolve one branch name to its head SHA. Rare fallback only: the happy
    /// path takes the SHA from velocity GraphQL (0 calls). Called when
    /// `velocity.branches` omits the default branch (velocity failure or
    /// >100-branch repos where refs(first:100) misses it). Fail-open to Err.
    pub async fn branch_sha(&self, full_name: &str, branch: &str) -> Result<String> {
        let url = format!("{}/repos/{full_name}/branches/{branch}", self.api_base);
        let b: ApiBranch = self.get_json(&url).await?;
        Ok(b.commit.sha)
    }

    /// Single blob by oid via REST `GET /repos/{owner}/{repo}/git/blobs/{oid}`.
    /// Base64-decoded; supports up to ~100 MB (unlike `/contents/` 1 MB cap).
    /// OIDs come from a live `tree_paths` listing so 404 is unexpected, but
    /// still maps to `Ok(None)`; transient 429/5xx keep `DriveThrottleBackoff`
    /// retries via `self.http`. Base64 decode failure is `Ok(None)` (fail
    /// closed — never `Some("")`). Used as the per-`Missing`-blob fallback
    /// after `blob_batch` (whole-query Err, partial alias None, isTruncated,
    /// or `>128 KiB` pre-split).
    pub async fn git_blob(&self, full_name: &str, oid: &str) -> Result<Option<String>> {
        #[derive(Deserialize)]
        struct BlobResp {
            #[serde(default)]
            encoding: String,
            #[serde(default)]
            content: String,
            #[serde(default)]
            truncated: bool,
        }
        let url = format!("{}/repos/{full_name}/git/blobs/{oid}", self.api_base);
        let resp = self.http.get(&url).send().await?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            anyhow::bail!("{url}: HTTP {}", resp.status());
        }
        let body: BlobResp = resp
            .json()
            .await
            .with_context(|| format!("decoding {url}"))?;
        if body.truncated {
            return Ok(None);
        }
        if body.encoding != "base64" || body.content.is_empty() {
            return Ok(None);
        }
        let cleaned: String = body
            .content
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
        let Ok(bytes) = B64.decode(&cleaned) else {
            return Ok(None);
        };
        Ok(String::from_utf8(bytes).ok())
    }

    /// Pure allowlist check for release-asset downloads. Parses
    /// `download_url`, requires `https`, rejects embedded credentials, and
    /// compares the parsed `url.origin()` against the parsed origins of
    /// `https://github.com` and `self.api_base` (so explicit default ports
    /// and case variants normalize identically). Returns the parsed `Url`
    /// for the fetch, `None` to skip. No I/O — unit-tested on accept and
    /// reject inputs.
    fn is_allowed_asset_url(&self, download_url: &str) -> Option<reqwest::Url> {
        let url = reqwest::Url::parse(download_url).ok()?;
        if url.scheme() != "https" {
            return None;
        }
        if !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        let github = reqwest::Url::parse("https://github.com").ok()?;
        let api = reqwest::Url::parse(&self.api_base).ok()?;
        if url.origin() == github.origin() || url.origin() == api.origin() {
            Some(url)
        } else {
            None
        }
    }

    /// Download a release asset by its `download_url` (e.g.
    /// `upstream-release-notes.md`, `INSTALL.md`). Fail-open `Ok(None)` on 404,
    /// non-success, untrusted host, `text/html` (login/error pages),
    /// oversize, or non-UTF8 — only transport errors are `Err` (callers
    /// treat those fail-open too). Sends NO credentials: the reused
    /// `asset_http` client (no `Authorization`), never `self.http` (whose
    /// `default_headers` carry the PAT). Only `https://github.com/` and
    /// `self.api_base` origins are fetched (exact origin boundary, so
    /// lookalike hosts like `api.github.com.evil.com` never pass).
    /// Callers invoke only when the asset is known present from the
    /// velocity `releaseAssets` list, so this costs 0 calls for repos
    /// without the file.
    pub async fn release_asset_text(&self, download_url: &str) -> Result<Option<String>> {
        let Some(url) = self.is_allowed_asset_url(download_url) else {
            return Ok(None);
        };
        self.fetch_asset_text(url).await
    }

    /// Unauthenticated fetch core, called exclusively from
    /// `release_asset_text` in production (https + origin already
    /// enforced). Unit tests reach the core through the `#[cfg(test)]`
    /// `fetch_asset_text_for_test` entry below with loopback URLs.
    async fn fetch_asset_text(&self, url: reqwest::Url) -> Result<Option<String>> {
        let resp = self.asset_http.get(url).send().await?;
        if !resp.status().is_success() {
            return Ok(None);
        }
        if resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|ct| ct.trim().to_ascii_lowercase().starts_with("text/html"))
        {
            return Ok(None);
        }
        if resp
            .content_length()
            .is_some_and(|n| n > RELEASE_ASSET_TEXT_MAX_BYTES)
        {
            return Ok(None);
        }
        let mut total: u64 = 0;
        let mut buf: Vec<u8> = vec![];
        let mut stream = resp;
        while let Some(chunk) = stream.chunk().await? {
            total += chunk.len() as u64;
            if total > RELEASE_ASSET_TEXT_MAX_BYTES {
                return Ok(None);
            }
            buf.extend_from_slice(&chunk);
        }
        let Ok(text) = String::from_utf8(buf) else {
            return Ok(None);
        };
        if text.trim().is_empty() {
            return Ok(None);
        }
        Ok(Some(text))
    }

    /// Test-only entry to the fetch core with loopback URLs. Production
    /// code always goes through `release_asset_text` (https + origin
    /// allowlist); this bypass exists solely for unit tests and is
    /// compiled out of non-test builds.
    #[cfg(test)]
    pub(crate) async fn fetch_asset_text_for_test(
        &self,
        url: reqwest::Url,
    ) -> Result<Option<String>> {
        self.fetch_asset_text(url).await
    }

    pub async fn list_branches(&self, full_name: &str, max: usize) -> Result<Vec<Branch>> {
        let url = format!("{}/repos/{full_name}/branches?per_page=100", self.api_base);
        let mut branches: Vec<ApiBranch> = self.get_json(&url).await?;
        branches.truncate(max.max(1));
        Ok(branches
            .into_iter()
            .map(|b| Branch {
                name: b.name,
                sha: b.commit.sha,
            })
            .collect())
    }

    /// Fetch a file at a branch via the contents API. Returns None on 404
    /// (missing manifest/lockfile/doc — the normal fail-open case).
    /// Other errors propagate; callers treat them per-file, never fatal.
    /// Uses the no-retry `raw` client: a 404 costs 1 call, not `1 + retries`.
    /// Hot path is `blob_batch`; this is fallback only.
    pub async fn file_content(
        &self,
        full_name: &str,
        path: &str,
        branch: &str,
    ) -> Result<Option<String>> {
        let url = format!(
            "{}/repos/{full_name}/contents/{path}?ref={branch}",
            self.api_base
        );
        let resp = self.raw.get(&url).send().await?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            anyhow::bail!("{url}: HTTP {}", resp.status());
        }
        let body: ApiContents = resp.json().await?;
        match (body.encoding.as_deref(), body.content) {
            (Some("base64"), Some(b)) => {
                let cleaned: String = b.chars().filter(|c| !c.is_whitespace()).collect();
                use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
                let bytes = B64
                    .decode(&cleaned)
                    .with_context(|| format!("base64 decoding {path}"))?;
                String::from_utf8(bytes)
                    .map(Some)
                    .context("file is not UTF-8")
            }
            (Some("none"), _) | (None, _) => Ok(None),
            (Some(enc), _) => anyhow::bail!("unsupported contents encoding: {enc}"),
        }
    }

    /// Own-ahead divergence for forks: how many of the fork's ahead commits
    /// were authored by the repo owner (`compare` API + authorship check).
    /// Base is the *parent default branch*, head is `owner:default_branch`.
    /// Returns None when not a fork or comparison is unavailable (fail-open:
    /// private/deleted upstream). Callers log the fail-open to the digest
    /// so diverged forks don't silently read as `ahead_by: null`.
    ///
    /// Raw `ahead_by` alone is not divergence: a fork frozen while upstream
    /// rewrote history shows ahead commits authored entirely by upstream
    /// (verified live: 46-ahead and 8-ahead forks with zero owner commits).
    /// Only owner-authored ahead commits count — anything else is a stale
    /// fork, not own work. Pages beyond the first are walked only when the
    /// compare truncates (`total_commits` exceeds the returned page);
    /// termination is by SHA-set (no new SHAs, error, empty, or a page cap),
    /// so an endpoint that ignores paging still terminates.
    pub async fn ahead_by(&self, repo: &RepoMeta) -> Result<Option<AheadBy>> {
        let Some(parent) = repo.parent_full_name.as_deref() else {
            return Ok(None);
        };
        if !repo.fork {
            return Ok(None);
        }
        // Parent default branch is required for a correct basehead;
        // the earlier URL omitted it (base was the repo, not a branch).
        let parent_default = match self.get_repo(parent).await {
            Ok(p) => p.default_branch,
            Err(_) => return Ok(None),
        };
        let base = format!(
            "{}/repos/{}/compare/{}...{}:{}",
            self.api_base, parent, parent_default, repo.owner, repo.default_branch
        );
        // First page: no paging params, same URL as before.
        let first: ApiCompare = match self.get_json(&base).await {
            Ok(c) => c,
            Err(_) => return Ok(None),
        };
        let raw = first.ahead_by.unwrap_or(0);
        if raw == 0 {
            return Ok(Some(AheadBy { raw: 0, own: 0 }));
        }
        // Walk pages until the ahead set is covered. Termination never
        // depends on paging support: empty pages, errors, repeated SHAs
        // (an endpoint ignoring ?page repeats page 1), and a page cap all
        // stop the walk. Uncovered remainder + no match yet = unknown.
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut own = 0u32;
        let mut total = first.total_commits.max(raw);
        let mut page = 1;
        let mut current = first;
        let mut complete = true;
        loop {
            let fresh: Vec<&ApiCompareCommit> = current
                .commits
                .iter()
                .filter(|c| !seen.contains(&c.sha))
                .collect();
            if fresh.is_empty() {
                complete = seen.len() as u32 >= total;
                break;
            }
            for c in &fresh {
                seen.insert(c.sha.clone());
            }
            own += own_ahead_commits(fresh, &repo.owner) as u32;
            if seen.len() as u32 >= total {
                break;
            }
            if page >= 10 {
                complete = false;
                break;
            }
            page += 1;
            let url = format!("{base}?per_page=100&page={page}");
            match self.get_json::<ApiCompare>(&url).await {
                Ok(c) => {
                    total = total.max(c.total_commits);
                    current = c;
                }
                Err(_) => {
                    complete = false;
                    break;
                }
            }
        }
        if !complete && own == 0 {
            // Truncated view, no owner commits seen: authorship unknown,
            // not proven-absent. Fail-open to hidden (same as unavailable),
            // callers log it via the digest note below.
            return Ok(None);
        }
        Ok(Some(AheadBy { raw, own }))
    }

    #[allow(dead_code)]
    pub fn token_len(&self) -> usize {
        self.token.len()
    }
}

/// Per-branch velocity from one GraphQL call: head SHA, the capped
/// 30d commit list (oid + date, newest-first), newest 30d date, newest
/// date overall. One HTTP request for up to 100 branches — the REST
/// equivalent is a call per branch per window.
/// Counts are never summed across branches here: the same commit is
/// reachable from every branch containing it (shared ancestry), so the
/// pipeline unions oids across in-scope branches instead. Per-branch
/// windows are honest alone — the lie was only ever the sum.
#[derive(Debug, Clone)]
pub struct BranchVelocity {
    pub name: String,
    pub head_sha: String,
    pub commits: Vec<BranchCommit>,
    /// The 30d list hit the 100-cap: windows undercount. The pipeline
    /// logs it, never silently.
    pub truncated: bool,
    pub latest_30d: Option<DateTime<Utc>>,
    pub latest_overall: Option<DateTime<Utc>>,
}

/// One commit in a branch's 30d list: identity for the cross-branch
/// union, date for window bucketing. Undated (unparseable date) counts
/// in 30d — the server returned it under `since: $w30` — but in no
/// smaller window, since it can't be placed.
#[derive(Debug, Clone)]
pub struct BranchCommit {
    pub oid: String,
    pub date: Option<DateTime<Utc>>,
}

/// One sampled issue thread: identity, planning labels, newest comments.
/// Caps live in the query (10 threads × 20 comments × 10 labels,
/// newest-first) — hot threads undercount old windows, documented.
#[derive(Debug, Clone, Default)]
pub struct RecentIssue {
    pub number: u64,
    pub title: String,
    pub state: String,
    /// GitHub issue status (public preview): display name, e.g. "Backlog",
    /// "In progress". `None` when the repo has no status set or the
    /// feature isn't available there.
    pub status: Option<String>,
    /// Stable category key behind `status`: `backlog`, `planned`,
    /// `started`, `completed`, `not_planned`, `duplicate` (new keys may
    /// be added). `None` when `status` is.
    pub status_category: Option<String>,
    pub labels: Vec<String>,
    pub comments: Vec<IssueComment>,
}

/// One issue comment: when it landed, who wrote it (none when the
/// account is gone). Windowing and authorship happen in the pipeline,
/// where `now` and the sweep owner live — parsing stays pure.
#[derive(Debug, Clone, Default)]
pub struct IssueComment {
    pub created_at: Option<DateTime<Utc>>,
    pub author: Option<String>,
}

/// One GraphQL call's worth: branch velocity plus recent PRs.
/// PRs carry their branch via the head ref name.
/// Issue windows are repo-level open/closed thread touches per window
/// (same call, no new requests): opened vs closed ride separately so
/// resolution traffic never hides as backlog attention.
/// `recent_issues` carries the sampled threads (labels + comments);
/// the score reads comment volume only — labels are logged, never scored.
/// `recent_releases` carries the sampled releases with their notes body
/// and attached artifacts (same call, no new requests); display only,
/// never scored.
#[derive(Debug, Clone, Default)]
pub struct RepoVelocity {
    pub branches: Vec<BranchVelocity>,
    pub prs: Vec<crate::graph::RecentPr>,
    pub releases_total: u32,
    pub releases: Vec<crate::graph::RecentRelease>,
    pub issues_open_1d: u32,
    pub issues_open_5d: u32,
    pub issues_open_15d: u32,
    pub issues_open_30d: u32,
    pub issues_closed_1d: u32,
    pub issues_closed_5d: u32,
    pub issues_closed_15d: u32,
    pub issues_closed_30d: u32,
    pub recent_issues: Vec<RecentIssue>,
    /// GitHub's own label colors over the sampled threads
    /// (`enhancement -> "0e8a16"`), first-seen wins. Repo-scoped by
    /// construction — one map per velocity call, merged per node.
    pub issue_label_colors: BTreeMap<String, String>,
    /// Per-language byte counts, folded into the same GraphQL call
    /// (was 1 extra REST `/languages` per repo). Display only, never scored.
    pub languages: BTreeMap<String, u64>,
}

/// GitTimestamp shape GitHub accepts: seconds precision, Zulu suffix.
/// `DateTime::to_rfc3339()` emits fractional seconds + `+00:00`, which the
/// API rejects — that fail-opened a whole sweep to all-zero velocity.
fn git_timestamp(dt: &DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// The per-branch velocity query, counted open/close by test below.
/// (A missing final brace once zeroed a whole sweep — the parser error
/// points at end-of-input, which reads as nothing wrong.)
/// One template for both modes: `__AUTHOR_DECL__` / `__AUTHOR_FILTER__`
/// are the only divergence points, so the variants cannot drift apart.
/// `owner_filtered` injects `author: $author` on every `history` call,
/// so counts and dates reflect the sweep owner's pushes only —
/// dependabot bumps and other committers never read as focus.
/// Same response shape either way, so the parser never branches.
const VELOCITY_QUERY_TEMPLATE: &str = r#"query($owner: String!, $name: String!__AUTHOR_DECL__, $w30: GitTimestamp!, $i1: DateTime!, $i5: DateTime!, $i15: DateTime!, $i30: DateTime!) {
  repository(owner: $owner, name: $name) {
    refs(first: 100, refPrefix: "refs/heads/") {
      nodes {
        name
        target {
          oid
          ... on Commit {
            hist: history(first: 100, since: $w30__AUTHOR_FILTER__) {
              pageInfo { hasNextPage }
              edges { node { oid committedDate } }
            }
            latest: history(first: 1__AUTHOR_FILTER__) { edges { node { committedDate } } }
          }
        }
      }
    }
    o1: issues(first: 1, filterBy: {states: OPEN, since: $i1}) { totalCount }
    o5: issues(first: 1, filterBy: {states: OPEN, since: $i5}) { totalCount }
    o15: issues(first: 1, filterBy: {states: OPEN, since: $i15}) { totalCount }
    o30: issues(first: 1, filterBy: {states: OPEN, since: $i30}) { totalCount }
    c1: issues(first: 1, filterBy: {states: CLOSED, since: $i1}) { totalCount }
    c5: issues(first: 1, filterBy: {states: CLOSED, since: $i5}) { totalCount }
    c15: issues(first: 1, filterBy: {states: CLOSED, since: $i15}) { totalCount }
    c30: issues(first: 1, filterBy: {states: CLOSED, since: $i30}) { totalCount }
    recentIssues: issues(first: 10, orderBy: {field: UPDATED_AT, direction: DESC}) {
      nodes {
        number
        title
        state
        status { name category { key } }
        labels(first: 10) { nodes { name color } }
        comments(first: 20, orderBy: {field: UPDATED_AT, direction: DESC}) {
          nodes { createdAt author { login } }
        }
      }
    }
    prs: pullRequests(first: 20, orderBy: {field: UPDATED_AT, direction: DESC}) {
      nodes {
        title
        headRefName
        baseRefName
        state
      }
    }
    releases: releases(first: 10, orderBy: {field: CREATED_AT, direction: DESC}) {
      totalCount
      nodes {
        tagName
        name
        description
        publishedAt
        isDraft
        isPrerelease
        url
        releaseAssets(first: 20) {
          totalCount
          nodes {
            name
            size
            contentType
            downloadUrl
            downloadCount
          }
        }
      }
    }
    langs: languages(first: 20, orderBy: {field: SIZE, direction: DESC}) {
      edges { size node { name } }
    }
  }
}"#;

fn velocity_query(owner_filtered: bool) -> String {
    // `__AUTHOR_FILTER__` first: it is not a prefix of `__AUTHOR_DECL__`
    // but order-explicit beats order-dependent.
    const ORDER: [&str; 2] = ["__AUTHOR_FILTER__", "__AUTHOR_DECL__"];
    let (decl, filt) = if owner_filtered {
        (", $author: CommitAuthor!", ", author: $author")
    } else {
        ("", "")
    };
    let mut q = VELOCITY_QUERY_TEMPLATE.to_string();
    for ph in ORDER {
        q = q.replace(ph, if ph == "__AUTHOR_DECL__" { decl } else { filt });
    }
    q
}

impl GitHubClient {
    /// Sweep-owner user id for the velocity author filter
    /// (`user(login:){id}`). `None` when the login isn't a user (org
    /// scope) or the lookup fails — callers fail open to unfiltered
    /// velocity and log it, never abort the sweep on this.
    pub async fn owner_user_id(&self, login: &str) -> Result<String> {
        let body = serde_json::json!({
            "query": "query($login: String!) { user(login: $login) { id } }",
            "variables": { "login": login },
        });
        let url = format!("{}/graphql", self.api_base);
        let resp = self.http.post(&url).json(&body).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("{url}: HTTP {}", resp.status());
        }
        let value: serde_json::Value = resp.json().await?;
        match value.pointer("/data/user/id").and_then(|s| s.as_str()) {
            Some(id) if !id.is_empty() => Ok(id.to_string()),
            _ => anyhow::bail!("user({login}) has no id (org scope?)"),
        }
    }

    /// Per-branch velocity plus recent PR titles in one HTTP request
    /// (GraphQL): 1d/5d/15d/30d counts + head SHA + newest dates, up to
    /// 100 branches; up to 20 PRs by recency with head-ref branch names.
    /// `author` is the sweep owner's user id: `Some` filters every
    /// `history` call to their authorship, `None` counts all authors.
    /// Errors are the caller's fail-open.
    pub async fn repo_velocity(
        &self,
        owner: &str,
        name: &str,
        now: &DateTime<Utc>,
        author: Option<&str>,
    ) -> Result<RepoVelocity> {
        let ago = |d: i64| git_timestamp(&(*now - chrono::Duration::days(d)));
        let mut variables = serde_json::json!({
            "owner": owner,
            "name": name,
            "w30": ago(30),
            // Issue `filterBy.since` takes DateTime, not GitTimestamp —
            // same instants, separate variables (one template, no drift).
            "i1": ago(1),
            "i5": ago(5),
            "i15": ago(15),
            "i30": ago(30),
        });
        if let Some(aid) = author {
            variables["author"] = serde_json::json!({"id": aid});
        }
        let body = serde_json::json!({
            "query": velocity_query(author.is_some()),
            "variables": variables,
        });
        let url = format!("{}/graphql", self.api_base);
        let resp = self.http.post(&url).json(&body).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("{url}: HTTP {}", resp.status());
        }
        let value: serde_json::Value = resp.json().await?;
        let issues = parse_issue_windows(&value);
        Ok(RepoVelocity {
            branches: parse_branch_velocities(&value)?,
            prs: parse_recent_prs(&value),
            releases_total: parse_releases_total(&value),
            releases: parse_recent_releases(&value),
            issues_open_1d: issues[0],
            issues_open_5d: issues[1],
            issues_open_15d: issues[2],
            issues_open_30d: issues[3],
            issues_closed_1d: issues[4],
            issues_closed_5d: issues[5],
            issues_closed_15d: issues[6],
            issues_closed_30d: issues[7],
            recent_issues: parse_recent_issues(&value),
            issue_label_colors: parse_issue_label_colors(&value),
            languages: parse_languages(&value),
        })
    }
}

/// Per-language byte counts folded into velocity (`langs` connection).
/// Missing block is empty — same fail-open the REST endpoint had.
fn parse_languages(value: &serde_json::Value) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    let edges = value
        .pointer("/data/repository/langs/edges")
        .and_then(|e| e.as_array());
    for e in edges.into_iter().flatten() {
        let name = e
            .pointer("/node/name")
            .and_then(|s| s.as_str())
            .unwrap_or_default();
        let size = e.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
        if !name.is_empty() && size > 0 {
            out.insert(name.to_string(), size);
        }
    }
    out
}

/// One Actions job's CI footprint: runner labels carry the platform
/// (`ubuntu-latest`, `macos-14`, `self-hosted`); the timestamps carry
/// the wall-clock cost. Undated (missing either end) still counts as
/// a job for inventory, but adds no minutes.
#[derive(Debug, Clone)]
pub struct CiJob {
    pub labels: Vec<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiRunsList {
    #[serde(default)]
    total_count: u32,
    #[serde(default)]
    workflow_runs: Vec<ApiRunEntry>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiRunEntry {
    #[serde(default)]
    id: u64,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiJobsList {
    #[serde(default)]
    jobs: Vec<ApiCiJob>,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiCiJob {
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    completed_at: Option<DateTime<Utc>>,
}

/// One job's raw label-set key: labels sorted and `+`-joined exactly
/// as the API gave them (no OS/arch parsing). Empty labels read as
/// `unlabeled`, never dropped.
pub fn ci_label_key(labels: &[String]) -> String {
    if labels.is_empty() {
        return "unlabeled".to_string();
    }
    let mut sorted = labels.to_vec();
    sorted.sort();
    sorted.join("+")
}

/// Sum wall-clock minutes per raw label-set, rounded to 1-decimal
/// (snapshot stable). Every job inserts its key — even at 0.0 when
/// timestamps are missing — so the key set is the inventory.
pub fn aggregate_ci_jobs(jobs: &[CiJob]) -> (u32, BTreeMap<String, f32>) {
    let mut minutes: BTreeMap<String, f32> = BTreeMap::new();
    for j in jobs {
        let entry = minutes.entry(ci_label_key(&j.labels)).or_insert(0.0);
        if let (Some(s), Some(c)) = (j.started_at, j.completed_at) {
            *entry += (c - s).num_seconds().max(0) as f32 / 60.0;
        }
    }
    for v in minutes.values_mut() {
        *v = (*v * 10.0).round() / 10.0;
    }
    (jobs.len() as u32, minutes)
}

impl GitHubClient {
    /// Completed workflow run ids created since `since` (newest first,
    /// capped at `per_page`), plus the window's total count for the
    /// digest's sampled-of-N note. `status=completed` keeps minutes
    /// clean — in-progress runs have no `completed_at` to sum.
    /// Repos without Actions read as empty (fail-open is the caller).
    pub async fn list_workflow_runs(
        &self,
        full_name: &str,
        since: &DateTime<Utc>,
        per_page: usize,
    ) -> Result<(Vec<u64>, u32)> {
        let day = since.format("%Y-%m-%d");
        let url = format!(
            "{}/repos/{full_name}/actions/runs?created=>{day}&status=completed&per_page={per_page}",
            self.api_base
        );
        let list: ApiRunsList = self.get_json(&url).await?;
        Ok((
            list.workflow_runs.iter().map(|r| r.id).collect(),
            list.total_count,
        ))
    }

    /// One run's jobs: labels + wall-clock windows. One page
    /// (`per_page=100`) covers every realistic matrix; overflow
    /// fail-opens per run in the caller.
    pub async fn list_run_jobs(&self, full_name: &str, run_id: u64) -> Result<Vec<CiJob>> {
        let url = format!(
            "{}/repos/{full_name}/actions/runs/{run_id}/jobs?per_page=100",
            self.api_base
        );
        let list: ApiJobsList = self.get_json(&url).await?;
        Ok(list
            .jobs
            .into_iter()
            .map(|j| CiJob {
                labels: j.labels,
                started_at: j.started_at,
                completed_at: j.completed_at,
            })
            .collect())
    }

    /// Per-language byte counts (`Rust -> 918234`) for one repo.
    /// Display only, never scored. Fail-open to empty — callers fall back
    /// to the primary `language`, so one missing endpoint never blanks a row.
    /// Kept for the `--format ci`-style lanes; the main sweep folds
    /// languages into velocity GraphQL and never calls this.
    pub async fn repo_languages(&self, full_name: &str) -> Result<BTreeMap<String, u64>> {
        let url = format!("{}/repos/{full_name}/languages", self.api_base);
        let resp = self.raw.get(&url).send().await?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(BTreeMap::new());
        }
        if !resp.status().is_success() {
            anyhow::bail!("{url}: HTTP {}", resp.status());
        }
        let map: BTreeMap<String, u64> = resp.json().await?;
        Ok(map
            .into_iter()
            .filter(|(l, b)| !l.is_empty() && *b > 0)
            .collect())
    }

    /// CI usage for one repo over the window: newest completed runs
    /// (capped), jobs summed per raw label-set. Per-run jobs fail open —
    /// one missing run never zeroes the repo. `runs_sampled` counts
    /// runs whose jobs were actually read.
    pub async fn repo_ci_usage(
        &self,
        full_name: &str,
        since: &DateTime<Utc>,
        runs_cap: usize,
    ) -> Result<crate::graph::CiUsage> {
        let (ids, _) = self
            .list_workflow_runs(full_name, since, runs_cap.max(1))
            .await?;
        let mut jobs_all = vec![];
        let mut sampled = 0u32;
        for id in ids.iter().take(runs_cap.max(1)) {
            match self.list_run_jobs(full_name, *id).await {
                Ok(j) => {
                    sampled += 1;
                    jobs_all.extend(j);
                }
                Err(_) => continue,
            }
        }
        let (jobs, minutes_by_label) = aggregate_ci_jobs(&jobs_all);
        Ok(crate::graph::CiUsage {
            runs_sampled: sampled,
            jobs,
            minutes_by_label,
        })
    }
}

/// Pure parse for the PR connection: title + head-ref branch + base +
/// state, newest first. Lenient (skips blank titles/branches) — a bad
/// PR node must not fail the velocity it rode in with.
fn parse_recent_prs(value: &serde_json::Value) -> Vec<crate::graph::RecentPr> {
    let mut out = vec![];
    let nodes = value
        .pointer("/data/repository/prs/nodes")
        .and_then(|n| n.as_array());
    for n in nodes.into_iter().flatten() {
        let (Some(title), Some(branch)) = (
            n.get("title").and_then(|s| s.as_str()),
            n.get("headRefName").and_then(|s| s.as_str()),
        ) else {
            continue;
        };
        if title.is_empty() || branch.is_empty() {
            continue;
        }
        out.push(crate::graph::RecentPr {
            title: title.to_string(),
            branch: branch.to_string(),
            base: n
                .get("baseRefName")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string(),
            state: n
                .get("state")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string(),
        });
    }
    out
}

/// Total releases on the repo (`releases.totalCount`). Missing block
/// reads 0 — old fixtures and lean responses never fail the velocity
/// they ride with.
fn parse_releases_total(value: &serde_json::Value) -> u32 {
    value
        .pointer("/data/repository/releases/totalCount")
        .and_then(|c| c.as_u64())
        .map(|c| c.min(u32::MAX as u64) as u32)
        .unwrap_or(0)
}

/// Pure parse for the releases connection: tag + name + notes body +
/// publish date + draft/prerelease flags + url + attached artifacts,
/// newest first. Lenient (skips blank tags) — a bad release node must
/// not fail the velocity it rode in with. Missing connection is no
/// releases.
fn parse_recent_releases(value: &serde_json::Value) -> Vec<crate::graph::RecentRelease> {
    let mut out = vec![];
    let nodes = value
        .pointer("/data/repository/releases/nodes")
        .and_then(|n| n.as_array());
    for n in nodes.into_iter().flatten() {
        let Some(tag) = n.get("tagName").and_then(|s| s.as_str()) else {
            continue;
        };
        if tag.is_empty() {
            continue;
        }
        let assets: Vec<crate::graph::ReleaseAsset> = n
            .pointer("/releaseAssets/nodes")
            .and_then(|a| a.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| {
                        let name = a.get("name").and_then(|s| s.as_str())?;
                        if name.is_empty() {
                            return None;
                        }
                        Some(crate::graph::ReleaseAsset {
                            name: name.to_string(),
                            size: a.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                            content_type: a
                                .get("contentType")
                                .and_then(|s| s.as_str())
                                .filter(|s| !s.is_empty())
                                .map(|s| s.to_string()),
                            download_url: a
                                .get("downloadUrl")
                                .and_then(|s| s.as_str())
                                .filter(|s| !s.is_empty())
                                .map(|s| s.to_string()),
                            download_count: a
                                .get("downloadCount")
                                .and_then(|v| v.as_u64())
                                .map(|v| v.min(u32::MAX as u64) as u32)
                                .unwrap_or(0),
                            // Filled by Graph::new's backfill.
                            product: None,
                            platform: None,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let description = n
            .get("description")
            .and_then(|s| s.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string());
        out.push(crate::graph::RecentRelease {
            tag_name: tag.to_string(),
            name: n
                .get("name")
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            description_sections: description
                .as_deref()
                .map(crate::graph::split_markdown_sections)
                .unwrap_or_default(),
            description,
            published_at: n
                .get("publishedAt")
                .and_then(|s| s.as_str())
                .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
            is_draft: n.get("isDraft").and_then(|b| b.as_bool()).unwrap_or(false),
            is_prerelease: n
                .get("isPrerelease")
                .and_then(|b| b.as_bool())
                .unwrap_or(false),
            url: n
                .get("url")
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            assets_total: n
                .pointer("/releaseAssets/totalCount")
                .and_then(|v| v.as_u64())
                .map(|v| v.min(u32::MAX as u64) as u32)
                .unwrap_or(assets.len().min(u32::MAX as usize) as u32),
            upstream_release_notes: None,
            install_md: None,
            installers_json: None,
            products: vec![],
            primary_product: None,
            assets,
        });
    }
    out
}

/// Repo-level issue windows (`o1`…`c30`): open/closed thread touches per
/// window, in alias order. Missing keys read 0 — old fixtures and lean
/// responses never fail the velocity they ride with.
fn parse_issue_windows(value: &serde_json::Value) -> [u32; 8] {
    const KEYS: [&str; 8] = ["o1", "o5", "o15", "o30", "c1", "c5", "c15", "c30"];
    let mut out = [0u32; 8];
    for (i, k) in KEYS.iter().enumerate() {
        out[i] = value
            .pointer(&format!("/data/repository/{k}/totalCount"))
            .and_then(|c| c.as_u64())
            .map(|c| c.min(u32::MAX as u64) as u32)
            .unwrap_or(0);
    }
    out
}

/// Sampled issue threads (`recentIssues`): labels plus newest comments.
/// Lenient throughout — missing connections are no threads, unparseable
/// dates are undated (excluded from windows), nameless labels dropped.
/// Caps are the query's (10 × 20 × 10); parsing never truncates further.
/// GitHub's own label colors over the sampled threads: name to hex
/// (`enhancement -> "0e8a16"`), first-seen wins. Only well-formed
/// 6-hex colors ride — anything else fails open to absent, and the
/// renderer falls back to grey. Same nodes `parse_recent_issues`
/// walks, so the two can never disagree on the set.
fn parse_issue_label_colors(value: &serde_json::Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let nodes = value
        .pointer("/data/repository/recentIssues/nodes")
        .and_then(|n| n.as_array());
    for n in nodes.into_iter().flatten() {
        let labels = n.pointer("/labels/nodes").and_then(|l| l.as_array());
        for l in labels.into_iter().flatten() {
            let name = l
                .get("name")
                .and_then(|s| s.as_str())
                .map(str::trim)
                .unwrap_or_default();
            let color = l.get("color").and_then(|s| s.as_str()).unwrap_or_default();
            if name.is_empty() || color.len() != 6 || !color.bytes().all(|b| b.is_ascii_hexdigit())
            {
                continue;
            }
            out.entry(name.to_string())
                .or_insert_with(|| color.to_ascii_lowercase());
        }
    }
    out
}

fn parse_recent_issues(value: &serde_json::Value) -> Vec<RecentIssue> {
    let mut out = Vec::new();
    let nodes = value
        .pointer("/data/repository/recentIssues/nodes")
        .and_then(|n| n.as_array());
    for n in nodes.into_iter().flatten() {
        let labels: Vec<String> = n
            .pointer("/labels/nodes")
            .and_then(|l| l.as_array())
            .map(|ls| {
                ls.iter()
                    .filter_map(|l| l.get("name").and_then(|s| s.as_str()))
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default();
        let comments: Vec<IssueComment> = n
            .pointer("/comments/nodes")
            .and_then(|c| c.as_array())
            .map(|cs| {
                cs.iter()
                    .map(|c| IssueComment {
                        created_at: c
                            .get("createdAt")
                            .and_then(|s| s.as_str())
                            .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
                        author: c
                            .pointer("/author/login")
                            .and_then(|s| s.as_str())
                            .map(|s| s.to_string()),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // Identity is lenient: blank-title threads still carry labels
        // and comments; only the plan line stays empty.
        let title = n
            .get("title")
            .and_then(|s| s.as_str())
            .unwrap_or_default()
            .to_string();
        if title.is_empty() && labels.is_empty() && comments.is_empty() {
            continue;
        }
        let status = n
            .pointer("/status/name")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        let status_category = n
            .pointer("/status/category/key")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        out.push(RecentIssue {
            number: n.get("number").and_then(|v| v.as_u64()).unwrap_or(0),
            title,
            state: n
                .get("state")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string(),
            status,
            status_category,
            labels,
            comments,
        });
    }
    out
}
/// Pure parse for `repo_velocity` branches: non-commit targets skipped,
/// GraphQL `errors` with null data is an error, empty nodes is empty.
/// One capped 30d commit list per branch (oid + date, newest-first) —
/// windowing happens in the pipeline, where `now` lives and the
/// cross-branch union kills shared-ancestry double-counts.
fn parse_branch_velocities(value: &serde_json::Value) -> Result<Vec<BranchVelocity>> {
    if value.get("data").is_none_or(|d| d.is_null()) && value.get("errors").is_some() {
        anyhow::bail!("graphql errors: {}", value["errors"]);
    }
    fn newest(n: &serde_json::Value, key: &str) -> Option<DateTime<Utc>> {
        n.pointer(&format!("/target/{key}/edges"))
            .and_then(|e| e.as_array())
            .and_then(|a| a.first())
            .and_then(|e| e.pointer("/node/committedDate"))
            .and_then(|d| d.as_str())
            .and_then(|s| s.parse::<DateTime<Utc>>().ok())
    }
    let mut out = Vec::new();
    let nodes = value
        .pointer("/data/repository/refs/nodes")
        .and_then(|n| n.as_array());
    for n in nodes.into_iter().flatten() {
        let Some(name) = n.get("name").and_then(|s| s.as_str()) else {
            continue;
        };
        // Null targets (dangling refs) carry no commits — skipped, not
        // errored, same as before.
        if n.get("target").is_none_or(|t| t.is_null()) {
            continue;
        }
        // Missing `hist` is a branch with no parseable list, not an
        // error — same leniency the old missing-window rule gave.
        let edges: &[serde_json::Value] = n
            .pointer("/target/hist/edges")
            .and_then(|e| e.as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let mut commits = Vec::with_capacity(edges.len());
        for e in edges {
            let Some(oid) = e.pointer("/node/oid").and_then(|s| s.as_str()) else {
                continue;
            };
            if oid.is_empty() {
                continue;
            }
            commits.push(BranchCommit {
                oid: oid.to_string(),
                date: e
                    .pointer("/node/committedDate")
                    .and_then(|d| d.as_str())
                    .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
            });
        }
        let truncated = n
            .pointer("/target/hist/pageInfo/hasNextPage")
            .and_then(|b| b.as_bool())
            .unwrap_or(false);
        out.push(BranchVelocity {
            name: name.to_string(),
            head_sha: n
                .pointer("/target/oid")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string(),
            commits,
            truncated,
            latest_30d: newest(n, "hist"),
            latest_overall: newest(n, "latest"),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

    #[test]
    fn base64_vectors() {
        assert_eq!(B64.decode("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(B64.decode("TQ==").unwrap(), b"M");
        assert!(B64.decode("!!!").is_err());
    }

    #[test]
    fn branch_velocities_parse_commit_lists() {
        use super::parse_branch_velocities;
        let v = serde_json::json!({
            "data": {"repository": {"refs": {"nodes": [
                {"name": "main", "target": {"oid": "aaa",
                    "hist": {"pageInfo": {"hasNextPage": false}, "edges": [
                        {"node": {"oid": "c1", "committedDate": "2026-11-07T10:00:00Z"}},
                        {"node": {"oid": "c2", "committedDate": "2026-10-20T10:00:00Z"}},
                        {"node": {"oid": "", "committedDate": "2026-11-07T10:00:00Z"}},
                        {"node": {"committedDate": "2026-11-07T10:00:00Z"}},
                        {"node": {"oid": "c3", "committedDate": "not-a-date"}},
                    ]},
                    "latest": {"edges": [{"node": {"committedDate": "2026-11-07T10:00:00Z"}}]}}},
                {"name": "quiet", "target": {"oid": "bbb",
                    "hist": {"pageInfo": {"hasNextPage": true}, "edges": []},
                    "latest": {"edges": [{"node": {"committedDate": "2026-01-01T00:00:00Z"}}]}}},
                {"name": "tag-ref", "target": null},
            ]}}}
        });
        // Non-commit targets skipped, no error. Oid-less nodes dropped;
        // undated kept (30d bucket, no smaller window — pipeline decides).
        let got = parse_branch_velocities(&v).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].name, "main");
        assert_eq!(got[0].head_sha, "aaa");
        assert!(!got[0].truncated);
        assert_eq!(got[0].commits.len(), 3);
        assert_eq!(got[0].commits[0].oid, "c1");
        assert!(got[0].commits[0].date.is_some());
        assert!(got[0].commits[2].date.is_none(), "bad date is undated");
        assert!(got[0].latest_30d.is_some() && got[0].latest_overall.is_some());
        // Empty list, capped flag rides through; overall date kept.
        assert!(got[1].commits.is_empty());
        assert!(got[1].truncated);
        assert!(got[1].latest_30d.is_none() && got[1].latest_overall.is_some());
        let empty = serde_json::json!({"data": {"repository": {"refs": {"nodes": []}}}});
        assert!(parse_branch_velocities(&empty).unwrap().is_empty());
        let err = serde_json::json!({"data": null, "errors": [{"message": "boom"}]});
        assert!(parse_branch_velocities(&err).is_err());
    }

    #[test]
    fn velocity_timestamps_are_git_timestamp_shaped() {
        // `to_rfc3339()` emits fractional seconds + `+00:00`; GitHub
        // rejects that shape, which zeroed a whole sweep (Nov 2026).
        let now = chrono::Utc::now();
        let s = super::git_timestamp(&now);
        assert!(s.ends_with('Z'), "{s}");
        assert!(!s.contains('.') && !s.contains('+'), "{s}");
    }

    #[test]
    fn recent_prs_parse_branch_associated() {
        use super::parse_recent_prs;
        let v = serde_json::json!({
            "data": {"repository": {"prs": {"nodes": [
                {"title": "Heat v2", "headRefName": "feat/heat", "baseRefName": "main", "state": "OPEN"},
                {"title": "Old bot bump", "headRefName": "dependabot/x", "baseRefName": "main", "state": "MERGED"},
                {"title": "No branch", "headRefName": null, "baseRefName": "main", "state": "OPEN"},
                {"title": "", "headRefName": "empty", "baseRefName": "main", "state": "OPEN"},
            ]}}}
        });
        let got = parse_recent_prs(&v);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].title, "Heat v2");
        assert_eq!(got[0].branch, "feat/heat");
        assert_eq!(got[0].state, "OPEN");
        assert_eq!(got[1].branch, "dependabot/x");
        // Missing prs connection is no PRs, not an error.
        let bare = serde_json::json!({"data": {"repository": {}}});
        assert!(parse_recent_prs(&bare).is_empty());
    }

    #[test]
    fn recent_releases_parse_tags_and_assets() {
        use super::{parse_recent_releases, parse_releases_total};
        let v = serde_json::json!({
            "data": {"repository": {"releases": {"totalCount": 37, "nodes": [
                {"tagName": "v0.49.0-alpha", "name": "0.49.0-alpha",
                 "description": "## [0.49.0-alpha] - 2026-12-01\n\n### Added\n\n- Key-path projections",
                 "publishedAt": "2026-12-01T19:47:43Z",
                 "isDraft": false, "isPrerelease": false,
                 "url": "https://github.com/me/a/releases/tag/v0.49.0-alpha",
                 "releaseAssets": {"totalCount": 2, "nodes": [
                     {"name": "a.tar.gz", "size": 100,
                      "contentType": "application/x-gtar",
                      "downloadUrl": "https://example.com/a.tar.gz",
                      "downloadCount": 224},
                     {"name": "", "size": 1, "contentType": "x",
                      "downloadUrl": "https://example.com/b", "downloadCount": 1},
                 ]}},
                {"tagName": "", "name": "blank", "publishedAt": null,
                 "isDraft": false, "isPrerelease": false, "url": null,
                 "releaseAssets": {"totalCount": 0, "nodes": []}},
                {"tagName": "v0.48.0-alpha", "name": null, "publishedAt": "not-a-date",
                 "isDraft": true, "isPrerelease": true, "url": null,
                 "releaseAssets": {"totalCount": 0, "nodes": []}},
            ]}}}
        });
        assert_eq!(parse_releases_total(&v), 37);
        let got = parse_recent_releases(&v);
        // Blank tag drops out; bad date reads as unpublished.
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].tag_name, "v0.49.0-alpha");
        assert_eq!(
            got[0].description.as_deref(),
            Some("## [0.49.0-alpha] - 2026-12-01\n\n### Added\n\n- Key-path projections")
        );
        assert_eq!(got[0].assets.len(), 1, "blank asset name drops");
        assert_eq!(got[0].assets[0].download_count, 224);
        assert_eq!(got[0].assets_total, 2);
        assert!(got[1].published_at.is_none());
        assert!(got[1].is_draft && got[1].is_prerelease);
        assert!(got[1].description.is_none(), "missing notes read as none");
        // Missing block is no releases and zero total, not an error.
        let bare = serde_json::json!({"data": {"repository": {}}});
        assert!(parse_recent_releases(&bare).is_empty());
        assert_eq!(parse_releases_total(&bare), 0);
        assert!(
            got.iter().all(|r| r.upstream_release_notes.is_none()),
            "asset text is fetched separately, never parsed from GraphQL"
        );
        assert!(
            got.iter().all(|r| r.install_md.is_none()),
            "INSTALL.md text is fetched separately, never parsed from GraphQL"
        );
        assert!(
            got.iter().all(|r| r.installers_json.is_none()),
            "installers.json is fetched and spliced separately, never parsed from GraphQL"
        );
    }

    #[test]
    fn recent_release_upstream_notes_serde_round_trip() {
        use crate::graph::{RecentRelease, ReleaseAsset};
        let base = RecentRelease {
            tag_name: "v1".into(),
            name: None,
            description: Some("own notes".into()),
            description_sections: vec![],
            published_at: None,
            is_draft: false,
            is_prerelease: false,
            url: None,
            assets: vec![ReleaseAsset {
                name: "upstream-release-notes.md".into(),
                size: 10,
                content_type: None,
                download_url: Some(
                    "https://github.com/o/r/releases/download/v1/upstream-release-notes.md".into(),
                ),
                download_count: 0,
                product: None,
                platform: None,
            }],
            assets_total: 1,
            upstream_release_notes: None,
            install_md: None,
            installers_json: None,
            products: vec![],
            primary_product: None,
        };
        let text = serde_json::to_string(&base).unwrap();
        assert!(
            !text.contains("upstream_release_notes"),
            "None omits the key: {text}"
        );
        assert!(!text.contains("install_md"), "None omits the key: {text}");
        assert!(
            !text.contains("\"installers_json\""),
            "None omits the key: {text}"
        );
        assert!(
            !text.contains("description_sections"),
            "empty sections omit the key: {text}"
        );
        let back: RecentRelease = serde_json::from_str(&text).unwrap();
        assert_eq!(back.upstream_release_notes, None);
        assert_eq!(back.install_md, None);
        assert_eq!(back.installers_json, None);
        let full = RecentRelease {
            upstream_release_notes: Some("upstream text".into()),
            install_md: Some("extract, then run".into()),
            installers_json: Some(serde_json::json!({
                "schema": 1,
                "product": "demo",
                "installers": [],
                "instructions": "INSTALL.md",
            })),
            ..base
        };
        let text = serde_json::to_string(&full).unwrap();
        assert!(text.contains("upstream text"));
        assert!(text.contains("install_md"));
        assert!(text.contains("\"installers_json\""));
        let back: RecentRelease = serde_json::from_str(&text).unwrap();
        assert_eq!(
            back.upstream_release_notes.as_deref(),
            Some("upstream text")
        );
        assert_eq!(back.install_md.as_deref(), Some("extract, then run"));
        assert_eq!(back.installers_json, full.installers_json);
    }

    async fn one_shot_asset_server(
        status: &'static str,
        extra_headers: &'static str,
        body: Vec<u8>,
        seen_auth: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    ) -> String {
        // NOTE: loopback-only traffic; under `#[cfg(test)]`, so release
        // builds never see these servers.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            use tokio::io::AsyncReadExt as _;
            use tokio::io::AsyncWriteExt as _;
            let mut req = vec![0u8; 8192];
            let n = sock.read(&mut req).await.unwrap_or(0);
            let req_text = String::from_utf8_lossy(&req[..n]).into_owned();
            let auth = req_text
                .lines()
                .find(|l| l.to_ascii_lowercase().starts_with("authorization:"))
                .map(|l| l.to_string());
            *seen_auth.lock().unwrap() = auth;
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n",
                body.len()
            );
            sock.write_all(head.as_bytes()).await.ok();
            sock.write_all(&body).await.ok();
        });
        // NOTE: literal keeps `127.0.0.1` inline so CodeQL's non-https-url
        // query (which exempts loopback literals) sees a loopback source,
        // not a generic `http://` source. `addr` already is 127.0.0.1
        // (bound above); only the port varies.
        let port = addr.port();
        format!("http://127.0.0.1:{port}")
    }

    async fn one_shot_asset_server_no_length(
        status: &'static str,
        extra_headers: &'static str,
        body: Vec<u8>,
        seen_auth: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    ) -> String {
        // No `Content-Length`: forces the client through the chunked
        // streaming cap (connection-close framing) instead of the
        // header pre-check.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            use tokio::io::AsyncReadExt as _;
            use tokio::io::AsyncWriteExt as _;
            let mut req = vec![0u8; 8192];
            let n = sock.read(&mut req).await.unwrap_or(0);
            let req_text = String::from_utf8_lossy(&req[..n]).into_owned();
            let auth = req_text
                .lines()
                .find(|l| l.to_ascii_lowercase().starts_with("authorization:"))
                .map(|l| l.to_string());
            *seen_auth.lock().unwrap() = auth;
            let head = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{extra_headers}\r\n");
            sock.write_all(head.as_bytes()).await.ok();
            sock.write_all(&body).await.ok();
        });
        // Same loopback-literal note as above: keep 127.0.0.1 inline.
        let port = addr.port();
        format!("http://127.0.0.1:{port}")
    }

    fn test_client_for(base: &str) -> super::GitHubClient {
        let mut c = super::GitHubClient::with_base_optional(
            "test-token".to_string(),
            base.to_string(),
            true,
        )
        .unwrap();
        // Production `asset_http` is `.https_only(true)`; loopback tests
        // need cleartext, so swap in a credential-free client that allows
        // HTTP. Production code never uses this client.
        c.asset_http = reqwest::Client::builder()
            .user_agent(super::USER_AGENT_STR)
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap();
        c
    }

    #[tokio::test]
    async fn release_asset_text_rejects_untrusted_host_without_network() {
        let c = test_client_for("https://api.github.com");
        let got = c
            .release_asset_text("https://example.com/evil.md")
            .await
            .unwrap();
        assert_eq!(got, None, "arbitrary hosts never fetched");
        // Note: non-https rejection is covered by
        // `asset_url_allowlist_accepts_and_rejects` via `is_allowed_asset_url`
        // and intentionally not exercised through `release_asset_text` here,
        // to avoid tainting the `asset_http.get(url)` sink for CodeQL's
        // non-https-url query (the allowlist returns `None` before any I/O).
        // Lookalike hosts must not pass the api_base prefix check
        // (exact origin boundary — trailing `/` matters).
        let got = c
            .release_asset_text("https://api.github.com.evil.com/x.md")
            .await
            .unwrap();
        assert_eq!(got, None, "suffix lookalike host rejected");
        let got = c
            .release_asset_text("https://api.github.com@evil.com/x.md")
            .await
            .unwrap();
        assert_eq!(got, None, "userinfo lookalike host rejected");
    }

    #[test]
    fn asset_url_allowlist_accepts_and_rejects() {
        // Positive path: allowed HTTPS origins pass (parsed-origin compare,
        // so case and explicit default ports normalize identically).
        let c = test_client_for("https://api.github.com");
        for ok in [
            "https://github.com/o/r/releases/download/v1/upstream-release-notes.md",
            "HTTPS://GITHUB.COM/o/r/releases/download/v1/upstream-release-notes.md",
            "https://github.com:443/o/r/releases/download/v1/upstream-release-notes.md",
            "https://api.github.com/repos/o/r/releases/assets/1",
        ] {
            assert!(
                c.is_allowed_asset_url(ok).is_some(),
                "allowlist must accept: {ok}"
            );
        }
        // Negative path: cleartext, lookalikes, credentials, garbage.
        for bad in [
            "http://github.com/o/r/releases/download/v1/upstream-release-notes.md",
            "https://api.github.com.evil.com/x.md",
            "https://api.github.com@evil.com/x.md",
            "https://github.com@evil.com/x.md",
            "https://evil.com/https://github.com/",
            "not a url",
            "",
        ] {
            assert!(
                c.is_allowed_asset_url(bad).is_none(),
                "allowlist must reject: {bad}"
            );
        }
    }

    #[tokio::test]
    async fn release_asset_text_success_404_html_oversize_nonutf8() {
        use std::sync::{Arc, Mutex};
        // Loopback servers exercise the fetch core through the test-only
        // entry point: the public wrapper enforces https-only, so unit
        // traffic bypasses it here (see `asset_url_allowlist_*` for the
        // allowlist itself, tested on both accept and reject inputs).
        async fn fetch(c: &super::GitHubClient, url: &str) -> Option<String> {
            let url = reqwest::Url::parse(url).unwrap();
            c.fetch_asset_text_for_test(url).await.unwrap()
        }
        // Success: text stored, no Authorization forwarded.
        let seen = Arc::new(Mutex::new(None));
        let base = one_shot_asset_server(
            "200 OK",
            "Content-Type: text/markdown\r\n",
            b"hello upstream".to_vec(),
            seen.clone(),
        )
        .await;
        let c = test_client_for(&base);
        let got = fetch(&c, &format!("{base}/upstream-release-notes.md")).await;
        assert_eq!(got.as_deref(), Some("hello upstream"));
        assert!(
            seen.lock().unwrap().is_none(),
            "PAT must not ride to download hosts"
        );
        // 404 -> None, no auth.
        let seen = Arc::new(Mutex::new(None));
        let base = one_shot_asset_server("404 Not Found", "", b"nope".to_vec(), seen.clone()).await;
        let c = test_client_for(&base);
        let got = fetch(&c, &format!("{base}/missing.md")).await;
        assert_eq!(got, None);
        assert!(seen.lock().unwrap().is_none());
        // HTML login page -> None.
        let seen = Arc::new(Mutex::new(None));
        let base = one_shot_asset_server(
            "200 OK",
            "Content-Type: text/html; charset=utf-8\r\n",
            b"<html>login</html>".to_vec(),
            seen.clone(),
        )
        .await;
        let c = test_client_for(&base);
        let got = fetch(&c, &format!("{base}/page.md")).await;
        assert_eq!(got, None, "html pages must not pollute notes");
        // Oversize via Content-Length pre-check -> None (header branch).
        let big = vec![b'a'; 70 * 1024];
        let seen = Arc::new(Mutex::new(None));
        let base = one_shot_asset_server(
            "200 OK",
            "Content-Type: text/markdown\r\n",
            big,
            seen.clone(),
        )
        .await;
        let c = test_client_for(&base);
        let got = fetch(&c, &format!("{base}/big.md")).await;
        assert_eq!(got, None, "header pre-check must reject oversize");
        assert!(seen.lock().unwrap().is_none());
        // Oversize without Content-Length -> None (streaming-cap branch).
        let big = vec![b'b'; 70 * 1024];
        let seen = Arc::new(Mutex::new(None));
        let base = one_shot_asset_server_no_length(
            "200 OK",
            "Content-Type: text/markdown\r\n",
            big,
            seen.clone(),
        )
        .await;
        let c = test_client_for(&base);
        let got = fetch(&c, &format!("{base}/big-stream.md")).await;
        assert_eq!(got, None, "streaming cap must abort oversize");
        assert!(seen.lock().unwrap().is_none());
        // Non-UTF8 -> None.
        let seen = Arc::new(Mutex::new(None));
        let base = one_shot_asset_server(
            "200 OK",
            "Content-Type: text/markdown\r\n",
            vec![0xff, 0xfe, 0x00],
            seen.clone(),
        )
        .await;
        let c = test_client_for(&base);
        let got = fetch(&c, &format!("{base}/bin.md")).await;
        assert_eq!(got, None);
    }

    #[test]
    fn recent_issues_parse_threads_labels_comments() {
        use super::{parse_issue_windows, parse_recent_issues};
        let v = serde_json::json!({
            "data": {"repository": {
                "o1": {"totalCount": 1}, "o5": {"totalCount": 2},
                "o15": {"totalCount": 3}, "o30": {"totalCount": 4},
                "c1": {"totalCount": 0}, "c5": {"totalCount": 1},
                "c15": {"totalCount": 1}, "c30": {"totalCount": 2},
                "recentIssues": {"nodes": [
                    {"number": 7, "title": "Ship labels", "state": "OPEN",
                     "status": {"name": "Backlog", "category": {"key": "backlog"}},
                     "labels": {"nodes": [{"name": "enhancement"}, {"name": ""}, {}]},
                     "comments": {"nodes": [
                         {"createdAt": "2026-11-07T10:00:00Z", "author": {"login": "JZOMBIE"}},
                         {"createdAt": "not-a-date", "author": {"login": "bot"}},
                         {"createdAt": "2026-11-06T10:00:00Z", "author": null},
                     ]}},
                    {"number": 0, "title": "", "state": "",
                     "labels": {"nodes": []}, "comments": {"nodes": []}},
                ]}}}
        });
        assert_eq!(parse_issue_windows(&v), [1, 2, 3, 4, 0, 1, 1, 2]);
        let got = parse_recent_issues(&v);
        // Blank thread (no title, labels, or comments) drops out.
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].number, 7);
        assert_eq!(got[0].title, "Ship labels");
        assert_eq!(got[0].labels, vec!["enhancement"]);
        assert_eq!(got[0].status.as_deref(), Some("Backlog"));
        assert_eq!(got[0].status_category.as_deref(), Some("backlog"));
        assert_eq!(got[0].comments.len(), 3);
        assert_eq!(got[0].comments[0].author.as_deref(), Some("JZOMBIE"));
        assert!(
            got[0].comments[1].created_at.is_none(),
            "bad date is undated"
        );
        assert!(got[0].comments[2].author.is_none());
        // Missing block is no threads and zero windows, not an error.
        let bare = serde_json::json!({"data": {"repository": {}}});
        assert!(parse_recent_issues(&bare).is_empty());
        assert_eq!(parse_issue_windows(&bare), [0; 8]);
    }

    #[test]
    fn issue_label_colors_keep_github_hex_first_seen_wins() {
        use super::parse_issue_label_colors;
        let v = serde_json::json!({
            "data": {"repository": {
                "recentIssues": {"nodes": [
                    {"number": 7, "title": "Ship labels", "state": "OPEN",
                     "labels": {"nodes": [
                        {"name": "enhancement", "color": "0E8A16"},
                        {"name": "bug", "color": "d73a4a"},
                        {"name": "enhancement", "color": "ffffff"},
                        {"name": "bogus", "color": "zzz"},
                        {"name": "short", "color": "abc"},
                        {"name": "", "color": "0e8a16"},
                        {"name": "nocolor"},
                        {},
                     ]}},
                ]}}}
        });
        let got = parse_issue_label_colors(&v);
        assert_eq!(got.get("enhancement").map(String::as_str), Some("0e8a16"));
        assert_eq!(got.get("bug").map(String::as_str), Some("d73a4a"));
        assert!(!got.contains_key("bogus"), "bad hex fails open to absent");
        assert!(!got.contains_key("short"), "short hex fails open to absent");
        assert!(!got.contains_key("nocolor"), "missing color fails open");
        assert_eq!(got.len(), 2);
        let bare = serde_json::json!({"data": {"repository": {}}});
        assert!(parse_issue_label_colors(&bare).is_empty());
    }

    #[test]
    fn velocity_query_is_balanced_and_complete() {
        // A dropped final brace zeroed a whole sweep: the parser error
        // points at end-of-input, easy to misread as a timestamp problem.
        // One template serves both modes, so equivalence is asserted, not
        // assumed: stripping the filter fragments must yield the unfiltered
        // query exactly — the variants cannot drift apart.
        let q = super::velocity_query(false);
        let o = super::velocity_query(true);
        assert_eq!(
            o.replace(", author: $author", "")
                .replace(", $author: CommitAuthor!", ""),
            q,
            "single template, no drift"
        );
        assert!(!q.contains("__AUTHOR_"), "no raw placeholders leak");
        assert!(!o.contains("__AUTHOR_"), "no raw placeholders leak");
        assert!(
            !q.contains("author: $author"),
            "unfiltered query has no author filter"
        );
        assert!(
            o.contains("$author: CommitAuthor!"),
            "author variable declared"
        );
        for qv in [&q, &o] {
            assert_eq!(qv.matches('{').count(), qv.matches('}').count());
            for want in [
                "refs(first: 100",
                "history(first: 100",
                "pageInfo",
                "hasNextPage",
                "oid",
                "GitTimestamp",
                "DateTime",
                "committedDate",
                "pullRequests",
                "headRefName",
                "recentIssues",
                "createdAt",
                "author { login }",
                "releases(first: 10",
                "releaseAssets(first: 20)",
                "langs: languages(first: 20",
                "tagName",
                "description",
                "downloadUrl",
                "downloadCount",
            ] {
                assert!(qv.contains(want), "{want}");
            }
            for alias in ["hist:", "latest:"] {
                assert!(qv.contains(alias), "{alias}");
            }
            // Open/closed thread touches ride separate per-window aliases.
            for alias in ["o1:", "o5:", "o15:", "o30:", "c1:", "c5:", "c15:", "c30:"] {
                assert!(qv.contains(alias), "{alias}");
            }
        }
        // Filter rides every history call, line by line — not just a
        // global count that could cluster on one line.
        assert_eq!(o.matches("author: $author").count(), 2, "hist/latest");
        for line in o.lines().filter(|l| l.contains("history(first:")) {
            assert!(
                line.contains("author: $author"),
                "unfiltered history call:\n{line}"
            );
        }
        assert_eq!(
            q.lines().filter(|l| l.contains("history(first:")).count(),
            2,
            "same two calls unfiltered"
        );
    }

    #[test]
    fn own_ahead_counts_only_owner_commits() {
        use super::{ApiCompareCommit, ApiSimpleUser, own_ahead_commits};
        let commit = |login: Option<&str>| ApiCompareCommit {
            sha: format!("sha-{login:?}"),
            author: login.map(|l| ApiSimpleUser {
                login: Some(l.into()),
            }),
            committer: None,
        };
        // Mixed authorship: only the owner's commits count.
        // Case-insensitive login match; unlinked (null-author) never counts.
        let commits = vec![
            commit(Some("jzombie")),
            commit(Some("JZOMBIE")),
            commit(Some("someone-else")),
            commit(None),
        ];
        assert_eq!(own_ahead_commits(&commits, "jzombie"), 2);
        assert_eq!(own_ahead_commits(&[], "jzombie"), 0);
    }

    #[test]
    fn ci_label_key_uses_raw_labels() {
        use super::ci_label_key;
        // Raw, as the API gave them: sorted + `+`-joined, no parsing.
        assert_eq!(ci_label_key(&["ubuntu-latest".into()]), "ubuntu-latest");
        assert_eq!(
            ci_label_key(&["X64".into(), "self-hosted".into(), "Linux".into()]),
            "Linux+X64+self-hosted"
        );
        assert_eq!(ci_label_key(&[]), "unlabeled");
        assert_eq!(
            ci_label_key(&["my-custom-runner".into()]),
            "my-custom-runner"
        );
    }

    #[test]
    fn ci_aggregation_sums_minutes_per_label_set() {
        use super::{CiJob, aggregate_ci_jobs};
        use chrono::TimeZone;
        let at = |m: i64| {
            chrono::Utc.with_ymd_and_hms(2026, 11, 8, 12, 0, 0).unwrap()
                - chrono::Duration::minutes(m)
        };
        let jobs = vec![
            CiJob {
                labels: vec!["ubuntu-latest".into()],
                started_at: Some(at(30)),
                completed_at: Some(at(0)),
            },
            CiJob {
                labels: vec!["ubuntu-latest".into()],
                started_at: Some(at(15)),
                completed_at: Some(at(0)),
            },
            CiJob {
                labels: vec!["macos-14".into()],
                started_at: Some(at(10)),
                completed_at: Some(at(0)),
            },
            // Undated: counts as a job (inventory), adds no minutes.
            CiJob {
                labels: vec!["windows-2022".into()],
                started_at: None,
                completed_at: None,
            },
        ];
        let (n, minutes) = aggregate_ci_jobs(&jobs);
        assert_eq!(n, 4);
        assert!((minutes["ubuntu-latest"] - 45.0).abs() < 1e-6);
        assert!((minutes["macos-14"] - 10.0).abs() < 1e-6);
        // Inventory key exists even at zero minutes.
        assert!(minutes.contains_key("windows-2022"));
        assert_eq!(minutes["windows-2022"], 0.0);
    }

    #[test]
    fn committer_login_counts_when_author_missing() {
        use super::{ApiCompareCommit, ApiSimpleUser, is_owner_commit};
        let c = ApiCompareCommit {
            sha: "abc".into(),
            author: None,
            committer: Some(ApiSimpleUser {
                login: Some("jzombie".into()),
            }),
        };
        assert!(is_owner_commit(&c, "jzombie"));
    }
}
