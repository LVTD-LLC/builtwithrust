//! Repository facts from the GitHub API: stars, forks, the date of the latest
//! commit on the default branch and bytes of code per language.
//!
//! This never runs on the request path. `run` is a background task started by
//! `serve`; the admin API can also refresh one listing on demand. Only the
//! configured API origin is contacted, with an `owner/name` that passed
//! `repo_path`, so nothing an editor types can point the server elsewhere.
//!
//! Without `GITHUB_API_TOKEN` GitHub allows 60 requests an hour per address.
//! A repository costs one request, or three when it has new pushes, so the loop
//! follows the rate-limit headers instead of a fixed pace.

use crate::SharedState;
use crate::db::{self, Project};
use serde_json::Value;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// How long a synced listing is considered fresh.
pub const REFRESH_HOURS: i64 = 24;
/// Purge rendered pages after this many changed listings during a long run.
const PURGE_EVERY: usize = 25;
const IDLE: Duration = Duration::from_secs(300);

pub struct Github {
    http: reqwest::Client,
    api_url: String,
    token: Option<String>,
    /// Unix time before which no request should be sent (rate limit).
    resume_at: AtomicI64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Facts {
    pub stars: i64,
    pub forks: i64,
    pub pushed_at: Option<String>,
    pub last_commit_at: Option<String>,
    /// JSON array of `[name, bytes]`, largest first.
    pub languages: Option<String>,
}

/// What the database already holds for a repository.
#[derive(Debug, Default, Clone, Copy)]
pub struct Known<'a> {
    pub pushed_at: Option<&'a str>,
    pub last_commit_at: Option<&'a str>,
    pub languages: Option<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Facts were stored; `true` when a visible value changed.
    Synced(bool),
    /// Not a GitHub repository, or GitHub no longer has it. Old values are kept.
    Skipped(&'static str),
    /// Rate limited or GitHub is unwell: nothing was recorded, try again later.
    Later,
}

/// GitHub could not answer right now (rate limit, outage, network).
#[derive(Debug, PartialEq, Eq)]
pub struct Unavailable;

enum Fetch {
    Json(Value),
    Missing,
    Later,
}

/// `owner/name` from a GitHub repository URL. Deeper paths (`/tree/main/x`)
/// resolve to their repository; profile and organisation URLs do not qualify.
pub fn repo_path(url: &str) -> Option<String> {
    let rest = url.trim().strip_prefix("https://").or_else(|| url.trim().strip_prefix("http://"))?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest).strip_prefix("github.com/")?;
    let mut parts = rest.split(['/', '?', '#']);
    let owner = parts.next()?;
    let name = parts.next()?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    let valid = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s != "."
            && s != ".."
            && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    // Site sections that look like an owner but never hold a repository.
    let reserved = ["orgs", "sponsors", "topics", "marketplace", "apps", "features", "collections"];
    (valid(owner) && valid(name) && !reserved.contains(&owner)).then(|| format!("{owner}/{name}"))
}

/// GitHub timestamps normalised to the database format (`2026-10-01T12:00:00Z`).
fn utc(value: Option<&str>) -> Option<String> {
    let parsed = OffsetDateTime::parse(value?, &Rfc3339).ok()?;
    parsed.to_offset(time::UtcOffset::UTC).replace_nanosecond(0).ok()?.format(&Rfc3339).ok()
}

/// GitHub's `{"Rust": 1234, "Shell": 5}` as `[["Rust",1234],["Shell",5]]`.
fn languages(value: &Value) -> Option<String> {
    let mut bytes: Vec<(&str, i64)> =
        value.as_object()?.iter().filter_map(|(name, n)| Some((name.as_str(), n.as_i64()?))).collect();
    bytes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    serde_json::to_string(&bytes).ok()
}

impl Github {
    pub fn new(http: reqwest::Client, api_url: &str, token: Option<String>) -> Self {
        Self { http, api_url: api_url.trim_end_matches('/').to_string(), token, resume_at: AtomicI64::new(0) }
    }

    pub fn has_token(&self) -> bool {
        self.token.is_some()
    }

    /// Time left before the rate limit allows another request.
    pub fn cooldown(&self) -> Option<Duration> {
        let wait = self.resume_at.load(Ordering::Relaxed) - OffsetDateTime::now_utc().unix_timestamp();
        (wait > 0).then(|| Duration::from_secs(wait as u64))
    }

    fn pause_until(&self, unix: i64) {
        // Never trust a far-future reset: an hour is the longest GitHub window.
        let now = OffsetDateTime::now_utc().unix_timestamp();
        self.resume_at.store(unix.clamp(now + 30, now + 3600), Ordering::Relaxed);
    }

    async fn get(&self, path: &str) -> Fetch {
        let mut request = self
            .http
            .get(format!("{}{path}", self.api_url))
            .header("accept", "application/vnd.github+json")
            .header("x-github-api-version", "2022-11-28")
            .timeout(Duration::from_secs(10));
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let Ok(response) = request.send().await else { return Fetch::Later };
        let header = |name: &str| response.headers().get(name).and_then(|v| v.to_str().ok()?.parse::<i64>().ok());
        let now = OffsetDateTime::now_utc().unix_timestamp();
        let reset = header("x-ratelimit-reset").or_else(|| header("retry-after").map(|s| now + s));
        let status = response.status().as_u16();
        if matches!(status, 403 | 429) {
            self.pause_until(reset.unwrap_or(now + 900));
            return Fetch::Later;
        }
        // Keep a small reserve so an on-demand admin refresh still works.
        if header("x-ratelimit-remaining").is_some_and(|left| left <= 2) {
            self.pause_until(reset.unwrap_or(now + 900));
        }
        match status {
            200..=299 => response.json().await.map_or(Fetch::Later, Fetch::Json),
            // 409 is an empty repository when listing commits.
            404 | 409 | 410 | 451 => Fetch::Missing,
            _ => Fetch::Later,
        }
    }

    /// Read one repository. When nothing was pushed since the `known` facts were
    /// stored, the commit and language lookups are skipped.
    pub async fn facts(&self, repo: &str, known: Known<'_>) -> Result<Option<Facts>, Unavailable> {
        let r = match self.get(&format!("/repos/{repo}")).await {
            Fetch::Json(r) => r,
            Fetch::Missing => return Ok(None),
            Fetch::Later => return Err(Unavailable),
        };
        let count = |key: &str| r.get(key).and_then(Value::as_i64).filter(|n| *n >= 0);
        let (Some(stars), Some(forks)) = (count("stargazers_count"), count("forks_count")) else {
            return Err(Unavailable);
        };
        let pushed_at = utc(r.get("pushed_at").and_then(Value::as_str));
        let unchanged = pushed_at.is_some() && pushed_at.as_deref() == known.pushed_at;
        // A renamed repository redirects, so ask for the rest under its current name.
        let name =
            r.get("full_name").and_then(Value::as_str).and_then(|n| repo_path(&format!("https://github.com/{n}")));
        let name = name.as_deref().unwrap_or(repo);
        let last_commit_at = if unchanged && known.last_commit_at.is_some() {
            known.last_commit_at.map(String::from)
        } else {
            match self.get(&format!("/repos/{name}/commits?per_page=1")).await {
                Fetch::Json(commits) => utc(commits.pointer("/0/commit/committer/date").and_then(Value::as_str)),
                Fetch::Missing => None,
                Fetch::Later => return Err(Unavailable),
            }
        };
        let languages = if unchanged && known.languages.is_some() {
            known.languages.map(String::from)
        } else {
            match self.get(&format!("/repos/{name}/languages")).await {
                Fetch::Json(value) => languages(&value),
                Fetch::Missing => None,
                Fetch::Later => return Err(Unavailable),
            }
        };
        Ok(Some(Facts { stars, forks, pushed_at, last_commit_at, languages }))
    }

    /// Refresh one listing and store the result. The caller purges the cache.
    pub async fn sync_project(&self, pool: &db::Pool, p: &Project) -> sqlx::Result<Outcome> {
        let Some(repo) = p.repo_url.as_deref().and_then(repo_path) else {
            db::mark_github_skipped(pool, p.id, "not a GitHub repository URL").await?;
            return Ok(Outcome::Skipped("not a GitHub repository URL"));
        };
        let known = Known {
            pushed_at: p.github_pushed_at.as_deref(),
            last_commit_at: p.last_commit_at.as_deref(),
            languages: p.languages.as_deref(),
        };
        match self.facts(&repo, known).await {
            Ok(Some(facts)) => {
                let changed = p.stars != Some(facts.stars)
                    || p.forks != Some(facts.forks)
                    || p.last_commit_at != facts.last_commit_at
                    || p.languages != facts.languages
                    || p.github_synced_at.is_none();
                db::save_github_facts(pool, p.id, &facts).await?;
                Ok(Outcome::Synced(changed))
            }
            Ok(None) => {
                db::mark_github_skipped(pool, p.id, "repository not found").await?;
                Ok(Outcome::Skipped("repository not found"))
            }
            Err(Unavailable) => Ok(Outcome::Later),
        }
    }
}

/// Refresh the stalest listing, forever. New listings are picked up within
/// minutes (immediately after an admin requeue); the rest once a day. Rendered
/// pages are purged in batches so a long run does not thrash the page cache.
pub async fn run(state: SharedState) {
    let pace = if state.github.has_token() { Duration::from_millis(750) } else { Duration::from_secs(2) };
    let mut changed = 0usize;
    loop {
        let flush = |changed: &mut usize| {
            if *changed > 0 {
                state.cache.purge();
                *changed = 0;
            }
        };
        if let Some(wait) = state.github.cooldown() {
            flush(&mut changed);
            tracing::info!(seconds = wait.as_secs(), "GitHub rate limit reached, pausing repository sync");
            tokio::time::sleep(wait).await;
            continue;
        }
        let pause = match db::next_github_due(&state.pool, &db::now_plus_hours(-REFRESH_HOURS)).await {
            Ok(Some(project)) => match state.github.sync_project(&state.pool, &project).await {
                Ok(Outcome::Synced(true)) => {
                    changed += 1;
                    pace
                }
                Ok(Outcome::Synced(false)) => pace,
                Ok(Outcome::Skipped(reason)) => {
                    tracing::warn!(slug = %project.slug, reason, "GitHub sync kept the stored values");
                    pace
                }
                Ok(Outcome::Later) => state.github.cooldown().unwrap_or(IDLE),
                Err(error) => {
                    tracing::warn!(%error, slug = %project.slug, "saving GitHub repository facts failed");
                    IDLE
                }
            },
            Ok(None) => IDLE,
            Err(error) => {
                tracing::warn!(%error, "choosing a repository to refresh failed");
                IDLE
            }
        };
        if changed >= PURGE_EVERY || pause >= IDLE {
            flush(&mut changed);
        }
        tokio::select! {
            _ = tokio::time::sleep(pause) => {}
            _ = state.github_wake.notified(), if pause >= IDLE => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_github_repository_urls() {
        for (url, expected) in [
            ("https://github.com/zed-industries/zed", Some("zed-industries/zed")),
            ("https://github.com/BurntSushi/ripgrep/", Some("BurntSushi/ripgrep")),
            ("http://www.github.com/a/b.git", Some("a/b")),
            ("https://github.com/tauri-apps/tauri/tree/dev/crates", Some("tauri-apps/tauri")),
            ("https://github.com/x/y?tab=readme#top", Some("x/y")),
            ("https://github.com/zed-industries", None),
            ("https://github.com/orgs/rust-lang", None),
            ("https://github.com/a/..", None),
            ("https://github.com/a/b%2F..%2Fc", None),
            ("https://gitlab.com/a/b", None),
            ("https://github.com.evil.example/a/b", None),
            ("https://evil.example/github.com/a/b", None),
        ] {
            assert_eq!(repo_path(url).as_deref(), expected, "{url}");
        }
    }

    #[test]
    fn stores_languages_largest_first() {
        let api = serde_json::json!({ "C": 5, "Rust": 900, "CSS": 5, "Shell": 90 });
        assert_eq!(languages(&api).as_deref(), Some(r#"[["Rust",900],["Shell",90],["C",5],["CSS",5]]"#));
        assert_eq!(languages(&serde_json::json!({})).as_deref(), Some("[]"));
        assert_eq!(languages(&serde_json::json!([])), None);
    }

    #[test]
    fn normalises_timestamps_to_utc_seconds() {
        assert_eq!(utc(Some("2026-12-20T10:11:12Z")).as_deref(), Some("2026-12-20T10:11:12Z"));
        assert_eq!(utc(Some("2026-12-20T12:11:12.500+02:00")).as_deref(), Some("2026-12-20T10:11:12Z"));
        assert_eq!(utc(Some("yesterday")), None);
        assert_eq!(utc(None), None);
    }
}
