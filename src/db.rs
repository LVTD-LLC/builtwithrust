//! Database access. All SQL lives here and is checked at compile time by
//! `sqlx::query!` against the committed `.sqlx` metadata (see AGENTS.md for
//! how to regenerate it after changing a query or migration).

use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

pub type Pool = SqlitePool;

/// Current UTC time as an RFC3339 string with second precision, e.g.
/// `2026-10-01T12:34:56Z`. All timestamps in the database use this format so
/// they sort and compare correctly as plain strings.
pub fn now() -> String {
    let t = OffsetDateTime::now_utc().replace_nanosecond(0).unwrap();
    t.format(&Rfc3339).unwrap()
}

pub fn now_plus_days(days: i64) -> String {
    now_plus_hours(days * 24)
}

pub fn now_plus_hours(hours: i64) -> String {
    let t = OffsetDateTime::now_utc().replace_nanosecond(0).unwrap() + time::Duration::hours(hours);
    t.format(&Rfc3339).unwrap()
}

pub async fn connect(database_url: &str) -> anyhow::Result<Pool> {
    let opts = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(std::time::Duration::from_secs(5))
        .pragma("cache_size", "-64000")
        .pragma("temp_store", "memory")
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new().max_connections(8).connect_with(opts).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

// ---------------------------------------------------------------------------
// Models
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Category {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CategoryCount {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Project {
    pub likes: i64,
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub website_url: String,
    pub repo_url: Option<String>,
    pub logo_url: Option<String>,
    pub stars: Option<i64>,
    /// Refreshed from GitHub together with `stars`; see `github.rs`.
    pub forks: Option<i64>,
    /// Latest commit on the repository's default branch, RFC3339 UTC.
    pub last_commit_at: Option<String>,
    /// Bytes of code per language on GitHub, largest first: `[["Rust",1234],…]`.
    #[serde(serialize_with = "serialize_languages")]
    pub languages: Option<String>,
    #[serde(skip)]
    pub github_pushed_at: Option<String>,
    pub github_synced_at: Option<String>,
    pub github_sync_error: Option<String>,
    pub license: Option<String>,
    pub stack: String,
    pub category_id: Option<i64>,
    pub verified: i64,
    pub published: i64,
    pub permanently_featured: bool,
    pub featured_until: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub category_slug: Option<String>,
    pub category_name: Option<String>,
}

impl Project {
    pub fn stack_list(&self) -> Vec<String> {
        serde_json::from_str(&self.stack).unwrap_or_default()
    }

    pub fn is_featured(&self) -> bool {
        self.permanently_featured || self.featured_until.as_deref().is_some_and(|until| until > now().as_str())
    }

    pub fn is_verified(&self) -> bool {
        self.verified != 0
    }

    /// Latest default-branch commit as a calendar date, e.g. `Dec 20, 2026`.
    pub fn last_commit_date(&self) -> Option<String> {
        calendar_date(self.last_commit_at.as_deref()?)
    }

    /// Language shares of the GitHub repository in percent, largest first.
    /// Empty when GitHub has not been read or reports no code.
    pub fn language_shares(&self) -> Vec<(String, f64)> {
        let bytes: Vec<(String, i64)> =
            self.languages.as_deref().and_then(|raw| serde_json::from_str(raw).ok()).unwrap_or_default();
        let total: i64 = bytes.iter().map(|(_, n)| n).sum();
        if total <= 0 {
            return Vec::new();
        }
        bytes.into_iter().map(|(name, n)| (name, n as f64 * 100.0 / total as f64)).collect()
    }

    /// When GitHub was last read, as a calendar date.
    pub fn github_synced_date(&self) -> Option<String> {
        calendar_date(self.github_synced_at.as_deref()?)
    }

    pub fn domain(&self) -> String {
        self.website_url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.")
            .split('/')
            .next()
            .unwrap_or_default()
            .to_string()
    }

    /// Logo to display: explicit `logo_url`, else the site's favicon via
    /// DuckDuckGo's icon service (no key, generous caching).
    pub fn logo(&self) -> String {
        self.logo_url.clone().unwrap_or_else(|| format!("https://icons.duckduckgo.com/ip3/{}.ico", self.domain()))
    }

    /// Outbound link with UTM so the listed site can see where traffic came from.
    pub fn outbound_url(&self) -> String {
        let sep = if self.website_url.contains('?') { '&' } else { '?' };
        format!("{}{sep}ref=builtwithrust.com", self.website_url)
    }
}

fn calendar_date(at: &str) -> Option<String> {
    let at = OffsetDateTime::parse(at, &Rfc3339).ok()?;
    at.format(time::macros::format_description!("[month repr:short] [day padding:none], [year]")).ok()
}

/// Real JSON in admin responses instead of JSON inside a string.
fn serialize_languages<S: serde::Serializer>(raw: &Option<String>, s: S) -> Result<S::Ok, S::Error> {
    raw.as_deref().and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok()).serialize(s)
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Submission {
    pub feature_requested: bool,
    pub repo_url: Option<String>,
    pub twitter_url: Option<String>,
    pub id: i64,
    pub url: String,
    pub email: Option<String>,
    pub note: Option<String>,
    pub status: String,
    pub project_id: Option<i64>,
    pub created_at: String,
    pub reviewed_at: Option<String>,
}

/// Payload accepted by the admin API and the seed file to create or update a
/// project. Only `name`, `tagline` and `website_url` are required.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProjectInput {
    pub name: String,
    pub tagline: String,
    pub website_url: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub repo_url: Option<String>,
    #[serde(default)]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub stars: Option<i64>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub stack: Vec<String>,
    /// Category slug. Created on the fly if it does not exist.
    #[serde(default)]
    pub category: Option<String>,
    /// Display name used only when the category is created by this call.
    #[serde(default)]
    pub category_name: Option<String>,
    #[serde(default)]
    pub verified: bool,
    #[serde(default = "default_true")]
    pub published: bool,
}

fn default_true() -> bool {
    true
}

/// A job-board entry as returned by the admin API. `tags` is a real array so
/// callers never have to parse JSON inside JSON.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Job {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub company: String,
    pub description: String,
    pub url: String,
    pub location: Option<String>,
    pub workplace: String,
    pub seniority: Option<String>,
    pub salary_min: Option<i64>,
    pub salary_max: Option<i64>,
    pub salary_currency: String,
    pub salary_period: String,
    #[serde(serialize_with = "serialize_tags")]
    pub tags: String,
    pub source_url: Option<String>,
    pub source_name: Option<String>,
    pub employment_type: Option<String>,
    pub eligible_region: Option<String>,
    pub visa_sponsorship: Option<String>,
    pub contact_name: Option<String>,
    pub contact_email: Option<String>,
    pub logo_url: Option<String>,

    pub published: i64,
    pub featured: i64,
    pub paid_until: Option<String>,
    pub posted_at: String,
    pub expires_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Job {
    pub fn tags_list(&self) -> Vec<String> {
        serde_json::from_str(&self.tags).unwrap_or_default()
    }

    /// Visible to visitors: published and not past its expiry.
    pub fn is_live(&self) -> bool {
        self.published != 0
            && (self.created_at > now_plus_days(-30) || self.paid_until.as_deref().is_some_and(|e| e > now().as_str()))
            && self.expires_at.as_deref().is_none_or(|e| e > now().as_str())
    }
}

/// Payload accepted by the admin API to create or update a job.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JobInput {
    pub title: String,
    pub company: String,
    pub url: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default = "default_workplace")]
    pub workplace: String,
    #[serde(default)]
    pub seniority: Option<String>,
    #[serde(default)]
    pub salary_min: Option<i64>,
    #[serde(default)]
    pub salary_max: Option<i64>,
    #[serde(default = "default_currency")]
    pub salary_currency: String,
    #[serde(default = "default_period")]
    pub salary_period: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub source_name: Option<String>,
    pub employment_type: Option<String>,
    pub eligible_region: Option<String>,
    pub visa_sponsorship: Option<String>,
    pub contact_name: Option<String>,
    pub contact_email: Option<String>,
    pub logo_url: Option<String>,

    #[serde(default = "default_true")]
    pub published: bool,
    #[serde(default)]
    pub featured: bool,
    /// Posting date as RFC3339 UTC. Defaults to now.
    #[serde(default)]
    pub posted_at: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

fn default_workplace() -> String {
    "remote".into()
}

fn default_currency() -> String {
    "USD".into()
}

fn default_period() -> String {
    "year".into()
}

pub fn slugify(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_dash = true;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

fn humanize(slug: &str) -> String {
    slug.split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------------------
// Categories
// ---------------------------------------------------------------------------

pub async fn categories_with_counts(pool: &Pool) -> sqlx::Result<Vec<CategoryCount>> {
    sqlx::query_as!(
        CategoryCount,
        r#"SELECT c.id AS "id!", c.slug AS "slug!", c.name AS "name!",
                  COUNT(p.id) AS "count!: i64"
           FROM categories c
           LEFT JOIN projects p ON p.category_id = c.id AND p.published = 1
           GROUP BY c.id
           HAVING COUNT(p.id) > 0
           ORDER BY c.name"#
    )
    .fetch_all(pool)
    .await
}

pub async fn category_by_slug(pool: &Pool, slug: &str) -> sqlx::Result<Option<Category>> {
    sqlx::query_as!(Category, r#"SELECT id, slug, name FROM categories WHERE slug = ?"#, slug)
        .fetch_optional(pool)
        .await
}

async fn ensure_category(pool: &Pool, slug: &str, name: Option<&str>) -> sqlx::Result<i64> {
    let slug = slugify(slug);
    let name = name.map(str::trim).filter(|n| !n.is_empty()).map(String::from);
    if let Some(c) = category_by_slug(pool, &slug).await? {
        // An explicit display name wins over whatever the category was created with.
        if let Some(name) = name.filter(|n| *n != c.name) {
            sqlx::query!(r#"UPDATE categories SET name = ? WHERE id = ?"#, name, c.id).execute(pool).await?;
        }
        return Ok(c.id);
    }
    let name = name.unwrap_or_else(|| humanize(&slug));
    let rec = sqlx::query!(r#"INSERT INTO categories (slug, name) VALUES (?, ?) RETURNING id"#, slug, name)
        .fetch_one(pool)
        .await?;
    Ok(rec.id)
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

/// Build a `&'static str` SELECT over projects joined with categories, so
/// `sqlx::query_as` gets a literal (sqlx refuses runtime-built SQL strings).
macro_rules! project_select {
    ($tail:literal) => {
        concat!(
            "SELECT p.id, p.slug, p.name, p.tagline, p.description, p.website_url, p.repo_url, ",
            "(SELECT count(*) FROM project_likes l WHERE l.project_id = p.id) AS likes, ",
            "p.logo_url, p.stars, p.forks, p.last_commit_at, p.languages, p.github_pushed_at, p.github_synced_at, p.github_sync_error, p.license, p.stack, p.category_id, p.verified, p.published, ",
            "(pf.project_slug IS NOT NULL) AS permanently_featured, p.featured_until, p.created_at, p.updated_at, c.slug AS category_slug, c.name AS category_name ",
            "FROM projects p LEFT JOIN categories c ON c.id = p.category_id ",
            "LEFT JOIN permanent_features pf ON pf.project_slug = p.slug ",
            $tail
        )
    };
}

/// Published projects, optionally filtered by category and a search string.
/// Featured projects sort first, then by stars.
pub async fn list_projects(pool: &Pool, category_id: Option<i64>, q: Option<&str>) -> sqlx::Result<Vec<Project>> {
    let now = now();
    let like = q.map(|q| format!("%{}%", q.trim()));
    sqlx::query_as::<_, Project>(project_select!(
        "WHERE p.published = 1 \
           AND (?1 IS NULL OR p.category_id = ?1) \
           AND (?2 IS NULL OR p.name LIKE ?2 OR p.tagline LIKE ?2 OR p.description LIKE ?2 OR p.stack LIKE ?2) \
         ORDER BY (pf.project_slug IS NOT NULL OR (p.featured_until IS NOT NULL AND p.featured_until > ?3)) DESC, \
                  p.stars IS NULL, p.stars DESC, p.name"
    ))
    .bind(category_id)
    .bind(like)
    .bind(now)
    .fetch_all(pool)
    .await
}

pub async fn featured_projects(pool: &Pool) -> sqlx::Result<Vec<Project>> {
    let now = now();
    sqlx::query_as::<_, Project>(project_select!(
        "WHERE p.published = 1 AND (pf.project_slug IS NOT NULL OR p.featured_until > ?1) ORDER BY p.featured_until DESC LIMIT 6"
    ))
    .bind(now)
    .fetch_all(pool)
    .await
}

pub async fn project_by_slug(pool: &Pool, slug: &str) -> sqlx::Result<Option<Project>> {
    sqlx::query_as::<_, Project>(project_select!("WHERE p.slug = ?1")).bind(slug).fetch_optional(pool).await
}

pub async fn related_projects(pool: &Pool, project: &Project) -> sqlx::Result<Vec<Project>> {
    sqlx::query_as::<_, Project>(project_select!(
        "WHERE p.published = 1 AND p.id != ?1 AND (?2 IS NULL OR p.category_id = ?2) \
         ORDER BY p.stars IS NULL, p.stars DESC LIMIT 6"
    ))
    .bind(project.id)
    .bind(project.category_id)
    .fetch_all(pool)
    .await
}

pub async fn all_projects(pool: &Pool) -> sqlx::Result<Vec<Project>> {
    sqlx::query_as::<_, Project>(project_select!("ORDER BY p.updated_at DESC")).fetch_all(pool).await
}

/// Every published project in slug order (sitemap).
pub async fn published_projects(pool: &Pool) -> sqlx::Result<Vec<Project>> {
    sqlx::query_as::<_, Project>(project_select!("WHERE p.published = 1 ORDER BY p.slug")).fetch_all(pool).await
}

pub async fn project_count(pool: &Pool) -> sqlx::Result<i64> {
    let rec =
        sqlx::query!(r#"SELECT COUNT(*) AS "count!: i64" FROM projects WHERE published = 1"#).fetch_one(pool).await?;
    Ok(rec.count)
}

/// Insert or update a project keyed by slug. Returns the stored project.
///
/// Once GitHub has synced a listing its star count belongs to the sync, so an
/// editor re-posting an older snapshot cannot move it backwards. Changing
/// `repo_url` drops every synced fact and puts the listing first in the queue.
pub async fn upsert_project(pool: &Pool, input: &ProjectInput) -> anyhow::Result<Project> {
    let slug = input.slug.as_deref().map(slugify).filter(|s| !s.is_empty()).unwrap_or_else(|| slugify(&input.name));
    anyhow::ensure!(!slug.is_empty(), "slug cannot be empty");
    anyhow::ensure!(
        input.website_url.starts_with("http://") || input.website_url.starts_with("https://"),
        "website_url must start with http:// or https://"
    );
    let category_id = match &input.category {
        Some(c) if !c.trim().is_empty() => Some(ensure_category(pool, c, input.category_name.as_deref()).await?),
        _ => None,
    };
    let stack = serde_json::to_string(&input.stack)?;
    let verified = input.verified as i64;
    let published = input.published as i64;
    let now = now();
    sqlx::query!(
        r#"INSERT INTO projects
             (slug, name, tagline, description, website_url, repo_url, logo_url, stars, license,
              stack, category_id, verified, published, created_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
           ON CONFLICT(slug) DO UPDATE SET
             name = excluded.name, tagline = excluded.tagline, description = excluded.description,
             website_url = excluded.website_url, repo_url = excluded.repo_url,
             logo_url = excluded.logo_url, license = excluded.license,
             stars = CASE WHEN projects.github_synced_at IS NOT NULL AND projects.github_sync_error IS NULL
                           AND projects.repo_url IS excluded.repo_url
                          THEN projects.stars ELSE excluded.stars END,
             forks = CASE WHEN projects.repo_url IS excluded.repo_url THEN projects.forks END,
             last_commit_at = CASE WHEN projects.repo_url IS excluded.repo_url THEN projects.last_commit_at END,
             languages = CASE WHEN projects.repo_url IS excluded.repo_url THEN projects.languages END,
             github_pushed_at = CASE WHEN projects.repo_url IS excluded.repo_url THEN projects.github_pushed_at END,
             github_synced_at = CASE WHEN projects.repo_url IS excluded.repo_url THEN projects.github_synced_at END,
             github_sync_error = CASE WHEN projects.repo_url IS excluded.repo_url THEN projects.github_sync_error END,
             stack = excluded.stack, category_id = excluded.category_id,
             verified = excluded.verified, published = excluded.published,
             updated_at = excluded.updated_at"#,
        slug,
        input.name,
        input.tagline,
        input.description,
        input.website_url,
        input.repo_url,
        input.logo_url,
        input.stars,
        input.license,
        stack,
        category_id,
        verified,
        published,
        now,
        now,
    )
    .execute(pool)
    .await?;
    project_by_slug(pool, &slug).await?.ok_or_else(|| anyhow::anyhow!("project vanished after upsert"))
}

pub async fn delete_project(pool: &Pool, slug: &str) -> sqlx::Result<bool> {
    let res = sqlx::query!(r#"DELETE FROM projects WHERE slug = ?"#, slug).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

// ---------------------------------------------------------------------------
// GitHub repository facts (written only by `github.rs`)
// ---------------------------------------------------------------------------

/// The listing whose GitHub facts are oldest and due: never synced first, then
/// anything last attempted before `cutoff`. Unpublished listings are included
/// so they have real numbers the moment they go live.
pub async fn next_github_due(pool: &Pool, cutoff: &str) -> sqlx::Result<Option<Project>> {
    sqlx::query_as::<_, Project>(project_select!(
        "WHERE p.repo_url LIKE '%github.com/%' AND (p.github_synced_at IS NULL OR p.github_synced_at < ?1) \
         ORDER BY p.github_synced_at IS NOT NULL, p.github_synced_at, p.id LIMIT 1"
    ))
    .bind(cutoff)
    .fetch_optional(pool)
    .await
}

/// Store fresh facts. `updated_at` is left alone on purpose: it feeds sitemap
/// `lastmod`, and a daily star count is not a content change.
pub async fn save_github_facts(pool: &Pool, id: i64, facts: &crate::github::Facts) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE projects SET stars = ?, forks = ?, last_commit_at = ?, languages = ?, github_pushed_at = ?, \
         github_synced_at = ?, github_sync_error = NULL WHERE id = ?",
    )
    .bind(facts.stars)
    .bind(facts.forks)
    .bind(&facts.last_commit_at)
    .bind(&facts.languages)
    .bind(&facts.pushed_at)
    .bind(now())
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Record an attempt that could not read the repository, keeping the last known values.
pub async fn mark_github_skipped(pool: &Pool, id: i64, reason: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE projects SET github_synced_at = ?, github_sync_error = ? WHERE id = ?")
        .bind(now())
        .bind(reason)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Put every GitHub-backed listing back in the queue. Returns how many.
pub async fn requeue_github(pool: &Pool) -> sqlx::Result<u64> {
    let res = sqlx::query("UPDATE projects SET github_synced_at = NULL WHERE repo_url LIKE '%github.com/%'")
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

/// `(GitHub-backed listings, synced without error, due before cutoff, failing)`.
pub async fn github_sync_counts(pool: &Pool, cutoff: &str) -> sqlx::Result<(i64, i64, i64, i64)> {
    sqlx::query_as(
        "SELECT COUNT(*), \
                COALESCE(SUM(github_synced_at IS NOT NULL AND github_sync_error IS NULL), 0), \
                COALESCE(SUM(github_synced_at IS NULL OR github_synced_at < ?1), 0), \
                COALESCE(SUM(github_sync_error IS NOT NULL), 0) \
         FROM projects WHERE repo_url LIKE '%github.com/%'",
    )
    .bind(cutoff)
    .fetch_one(pool)
    .await
}

pub async fn extend_featured(pool: &Pool, project_id: i64, days: i64) -> sqlx::Result<()> {
    // Extend from the current expiry if still active, otherwise from now.
    let now = now();
    let until_from_now = now_plus_days(days);
    let days_str = format!("+{days} days");
    sqlx::query!(
        r#"UPDATE projects
           SET featured_until = CASE
                 WHEN featured_until IS NOT NULL AND featured_until > ?1
                   THEN strftime('%Y-%m-%dT%H:%M:%SZ', featured_until, ?2)
                 ELSE ?3 END,
               updated_at = ?1
           WHERE id = ?4"#,
        now,
        days_str,
        until_from_now,
        project_id
    )
    .execute(pool)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Submissions
// ---------------------------------------------------------------------------

pub async fn create_submission(
    pool: &Pool,
    url: &str,
    email: Option<&str>,
    note: Option<&str>,
    ip_hash: Option<&str>,
    links: (Option<&str>, Option<&str>),
    feature_requested: bool,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "INSERT INTO submissions(url,email,note,ip_hash,repo_url,twitter_url,feature_requested) VALUES(?,?,?,?,?,?,?) RETURNING id",
    )
    .bind(url)
    .bind(email)
    .bind(note)
    .bind(ip_hash)
    .bind(links.0)
    .bind(links.1)
    .bind(feature_requested)
    .fetch_one(pool)
    .await
}

pub async fn approved_twitter_url(pool: &Pool, id: i64) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT twitter_url FROM submissions WHERE project_id=? AND status='approved' AND twitter_url IS NOT NULL ORDER BY id DESC LIMIT 1")
        .bind(id).fetch_optional(pool).await
}

pub async fn register_submission_checkout(pool: &Pool, id: i64, session: &str) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO payments(stripe_session_id,submission_id,project_id,email) SELECT ?,id,project_id,email FROM submissions WHERE id=?")
        .bind(session).bind(id).execute(pool).await?;
    Ok(())
}

pub async fn rejected_payment(
    pool: &Pool,
    submission: Option<i64>,
    session: Option<&str>,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT stripe_payment_intent FROM payments p JOIN submissions s ON p.submission_id=s.id WHERE s.status='rejected' AND p.status='paid' AND (s.id=? OR p.stripe_session_id=?) AND stripe_payment_intent IS NOT NULL")
        .bind(submission).bind(session).fetch_optional(pool).await
}

/// Count of submissions from one hashed IP in the last 24h, for rate limiting.
pub async fn recent_submissions_from(pool: &Pool, ip_hash: &str) -> sqlx::Result<i64> {
    let rec = sqlx::query!(
        r#"SELECT COUNT(*) AS "count!: i64" FROM submissions
           WHERE ip_hash = ? AND created_at > strftime('%Y-%m-%dT%H:%M:%SZ','now','-1 day')"#,
        ip_hash
    )
    .fetch_one(pool)
    .await?;
    Ok(rec.count)
}

pub async fn list_submissions(pool: &Pool, status: Option<&str>) -> sqlx::Result<Vec<Submission>> {
    sqlx::query_as("SELECT * FROM submissions WHERE (?1 IS NULL OR status=?1) ORDER BY created_at DESC LIMIT 500")
        .bind(status)
        .fetch_all(pool)
        .await
}

pub async fn get_submission(pool: &Pool, id: i64) -> sqlx::Result<Option<Submission>> {
    sqlx::query_as("SELECT * FROM submissions WHERE id=?").bind(id).fetch_optional(pool).await
}

pub async fn review_submission(pool: &Pool, id: i64, status: &str, project_id: Option<i64>) -> sqlx::Result<bool> {
    let now = now();
    let res = sqlx::query!(
        r#"UPDATE submissions SET status = ?, project_id = ?, reviewed_at = ? WHERE id = ?"#,
        status,
        project_id,
        now,
        id
    )
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

// ---------------------------------------------------------------------------
// Jobs
// ---------------------------------------------------------------------------

macro_rules! job_select {
    ($tail:literal) => {
        concat!(
            "SELECT id, slug, title, company, description, url, location, workplace, seniority, ",
            "salary_min, salary_max, salary_currency, salary_period, tags, source_url, source_name, employment_type, eligible_region, visa_sponsorship, contact_name, contact_email, logo_url, ",
            "published, (featured OR coalesce(paid_until > strftime('%Y-%m-%dT%H:%M:%SZ','now'),0)) AS featured, paid_until, posted_at, expires_at, created_at, updated_at FROM jobs ",
            $tail
        )
    };
}

/// Jobs a visitor may see: published and not past expiry. Featured first, then newest.
pub async fn list_jobs(pool: &Pool) -> sqlx::Result<Vec<Job>> {
    let now = now();
    sqlx::query_as::<_, Job>(job_select!(
        "WHERE published = 1 AND (created_at > ?2 OR paid_until > ?1) AND (expires_at IS NULL OR expires_at > ?1) ORDER BY (CASE WHEN paid_until > strftime('%Y-%m-%dT%H:%M:%SZ','now') THEN promoted_at END) DESC, featured DESC, posted_at DESC, id DESC"
    ))
    .bind(now).bind(now_plus_days(-30))
    .fetch_all(pool)
    .await
}

/// Every job, published or not, for the admin API.
pub async fn all_jobs(pool: &Pool) -> sqlx::Result<Vec<Job>> {
    sqlx::query_as::<_, Job>(job_select!("ORDER BY posted_at DESC, id DESC")).fetch_all(pool).await
}

pub async fn job_by_slug(pool: &Pool, slug: &str) -> sqlx::Result<Option<Job>> {
    sqlx::query_as::<_, Job>(job_select!("WHERE slug = ?1")).bind(slug).fetch_optional(pool).await
}

/// Live jobs other than the given one, newest first.
pub async fn related_jobs(pool: &Pool, job: &Job) -> sqlx::Result<Vec<Job>> {
    let now = now();
    sqlx::query_as::<_, Job>(job_select!(
        "WHERE published = 1 AND (created_at > ?3 OR paid_until > ?2) AND id != ?1 AND (expires_at IS NULL OR expires_at > ?2) ORDER BY (CASE WHEN paid_until > strftime('%Y-%m-%dT%H:%M:%SZ','now') THEN promoted_at END) DESC, featured DESC, posted_at DESC, id DESC LIMIT 3"
    ))
    .bind(job.id)
    .bind(now).bind(now_plus_days(-30))
    .fetch_all(pool)
    .await
}

fn serialize_tags<S: serde::Serializer>(tags: &str, s: S) -> Result<S::Ok, S::Error> {
    serde_json::from_str::<Vec<String>>(tags).unwrap_or_default().serialize(s)
}

/// Insert or update a job keyed by slug. Returns the stored job.
pub const EMPLOYMENT_TYPES: &[&str] =
    &["full-time", "part-time", "contract", "temporary", "internship", "volunteer", "per-diem", "other"];

pub async fn upsert_job(pool: &Pool, input: &JobInput) -> anyhow::Result<Job> {
    let slug = input.slug.as_deref().map(slugify).filter(|s| !s.is_empty()).unwrap_or_else(|| {
        let base = slugify(&format!("{} {}", input.company, input.title));
        // Keep distinct postings with the same title and company apart.
        match input.posted_at.as_deref().and_then(|p| p.get(..10)) {
            Some(day) => format!("{base}-{day}"),
            None => base,
        }
    });
    anyhow::ensure!(!slug.is_empty(), "slug cannot be empty");
    anyhow::ensure!(
        input.url.starts_with("http://") || input.url.starts_with("https://"),
        "url must start with http:// or https://"
    );
    anyhow::ensure!(
        matches!(input.workplace.as_str(), "remote" | "hybrid" | "onsite"),
        "workplace must be remote, hybrid or onsite"
    );
    anyhow::ensure!(
        input.salary_currency.len() == 3 && input.salary_currency.chars().all(|c| c.is_ascii_alphabetic()),
        "salary_currency must be a 3-letter code such as USD or EUR"
    );
    anyhow::ensure!(
        matches!(input.salary_period.as_str(), "year" | "month" | "hour"),
        "salary_period must be year, month or hour"
    );
    anyhow::ensure!(
        input.salary_min.is_none_or(|min| min >= 0) && input.salary_max.is_none_or(|max| max >= 0),
        "salary_min and salary_max must be zero or more"
    );
    anyhow::ensure!(
        !matches!((input.salary_min, input.salary_max), (Some(min), Some(max)) if min > max),
        "salary_min must not exceed salary_max"
    );
    for url in [&input.source_url, &input.logo_url].into_iter().flatten() {
        anyhow::ensure!(
            url.starts_with("https://") || url.starts_with("http://"),
            "source and logo must be HTTP(S) URLs"
        );
    }
    anyhow::ensure!(
        input.employment_type.as_deref().is_none_or(|v| EMPLOYMENT_TYPES.contains(&v)),
        "invalid employment_type"
    );
    anyhow::ensure!(
        input.visa_sponsorship.as_deref().is_none_or(|v| matches!(v, "available" | "unavailable")),
        "invalid visa_sponsorship"
    );
    let posted_at =
        input.posted_at.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(String::from).unwrap_or_else(now);
    anyhow::ensure!(
        time::OffsetDateTime::parse(&posted_at, &Rfc3339).is_ok(),
        "posted_at must be an RFC3339 UTC timestamp such as 2026-12-11T00:00:00Z"
    );
    let expires_at = input.expires_at.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(String::from);
    anyhow::ensure!(
        expires_at.as_deref().is_none_or(|e| time::OffsetDateTime::parse(e, &Rfc3339).is_ok()),
        "expires_at must be an RFC3339 UTC timestamp such as 2027-03-01T00:00:00Z"
    );
    let tags: Vec<String> = input.tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
    let tags = serde_json::to_string(&tags)?;
    let now = now();
    sqlx::query!(
        r#"INSERT INTO jobs
             (slug, title, company, description, url, location, workplace, seniority, salary_min, salary_max,
              salary_currency, salary_period, tags, source_url, source_name, employment_type, eligible_region, visa_sponsorship, contact_name, contact_email, logo_url, published, featured, posted_at,
              expires_at, created_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
           ON CONFLICT(slug) DO UPDATE SET
             title = excluded.title, company = excluded.company, description = excluded.description,
             url = excluded.url, location = excluded.location, workplace = excluded.workplace,
             seniority = excluded.seniority, salary_min = excluded.salary_min, salary_max = excluded.salary_max,
             salary_currency = excluded.salary_currency, salary_period = excluded.salary_period,
             tags = excluded.tags, source_url = excluded.source_url, source_name = excluded.source_name, employment_type = excluded.employment_type,eligible_region = excluded.eligible_region,visa_sponsorship = excluded.visa_sponsorship, contact_name = excluded.contact_name, contact_email = excluded.contact_email, logo_url = excluded.logo_url,
             published = excluded.published, featured = excluded.featured, posted_at = excluded.posted_at,
             expires_at = excluded.expires_at, updated_at = excluded.updated_at"#,
        slug,
        input.title.trim(),
        input.company.trim(),
        input.description.trim(),
        input.url.trim(),
        input.location.as_deref().map(str::trim).filter(|l| !l.is_empty()),
        input.workplace,
        input.seniority.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        input.salary_min,
        input.salary_max,
        input.salary_currency.to_ascii_uppercase(),
        input.salary_period,
        tags,
        input.source_url.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        input.source_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        input.employment_type,input.eligible_region.as_deref().map(str::trim).filter(|s|!s.is_empty()),input.visa_sponsorship, input.contact_name, input.contact_email, input.logo_url,
        input.published as i64,
        input.featured as i64,
        posted_at,
        expires_at,
        now,
        now,
    )
    .execute(pool)
    .await?;
    job_by_slug(pool, &slug).await?.ok_or_else(|| anyhow::anyhow!("job vanished after upsert"))
}

pub async fn delete_job(pool: &Pool, slug: &str) -> sqlx::Result<bool> {
    let res = sqlx::query!(r#"DELETE FROM jobs WHERE slug = ?"#, slug).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

// ---------------------------------------------------------------------------
// Payments
// ---------------------------------------------------------------------------

pub async fn create_payment(pool: &Pool, session_id: &str, project_id: i64, email: Option<&str>) -> sqlx::Result<()> {
    sqlx::query!(
        r#"INSERT INTO payments (stripe_session_id, project_id, email) VALUES (?, ?, ?)"#,
        session_id,
        project_id,
        email
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Mark a payment paid. Returns the project id it was for, if the session is
/// known and was not already paid.
pub async fn mark_payment_paid(
    pool: &Pool,
    session_id: &str,
    payment_intent: Option<&str>,
    amount_cents: Option<i64>,
    currency: Option<&str>,
) -> sqlx::Result<Option<i64>> {
    let now = now();
    let rec = sqlx::query!(
        r#"UPDATE payments
           SET status = 'paid', stripe_payment_intent = ?, amount_cents = ?, currency = ?, paid_at = ?
           WHERE stripe_session_id = ? AND status != 'paid'
           RETURNING project_id"#,
        payment_intent,
        amount_cents,
        currency,
        now,
        session_id
    )
    .fetch_optional(pool)
    .await?;
    Ok(rec.and_then(|r| r.project_id))
}

/// Record a Stripe event id. Returns `false` if it was already processed.
pub async fn record_stripe_event(pool: &Pool, id: &str, kind: &str) -> sqlx::Result<bool> {
    let res =
        sqlx::query!(r#"INSERT OR IGNORE INTO stripe_events (id, type) VALUES (?, ?)"#, id, kind).execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn payment_project_slug(pool: &Pool, session_id: &str) -> sqlx::Result<Option<String>> {
    let rec = sqlx::query!(
        r#"SELECT p.slug AS "slug?" FROM payments pay LEFT JOIN projects p ON p.id = pay.project_id
           WHERE pay.stripe_session_id = ?"#,
        session_id
    )
    .fetch_optional(pool)
    .await?;
    Ok(rec.and_then(|r| r.slug))
}

/// Payment IDs are internal fulfillment references; never expose buyer email.
pub async fn pending_newsletter_features(pool: &Pool) -> sqlx::Result<Vec<(i64, String)>> {
    sqlx::query_as(
        "SELECT payment_id, project_slug FROM newsletter_features WHERE fulfilled_issue IS NULL ORDER BY payment_id",
    )
    .fetch_all(pool)
    .await
}

pub async fn record_newsletter_issue(pool: &Pool, payment: i64, issue: &str) -> sqlx::Result<bool> {
    let res = sqlx::query("UPDATE newsletter_features SET fulfilled_issue = ? WHERE payment_id = ? AND (fulfilled_issue IS NULL OR fulfilled_issue = ?)")
        .bind(issue).bind(payment).bind(issue).execute(pool).await?;
    Ok(res.rows_affected() == 1)
}

// A cached job surface must not outlive the earliest visible listing.
pub async fn next_job_deadline(pool: &Pool) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar("SELECT min(deadline) FROM (SELECT min(unixepoch(created_at) + 2592000, coalesce(unixepoch(expires_at), 9223372036854775807)) AS deadline FROM jobs WHERE published=1 UNION ALL SELECT unixepoch(paid_until) FROM jobs WHERE published=1 UNION ALL SELECT unixepoch(expires_at) FROM jobs WHERE published=1) WHERE deadline > unixepoch()").fetch_one(pool).await
}

pub async fn register_job_checkout(pool: &Pool, session: &str, job: i64) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO job_checkouts(session_id,job_id) VALUES(?,?)")
        .bind(session)
        .bind(job)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn fulfill_job_checkout(pool: &Pool, session: &str) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;
    let job: Option<i64> =
        sqlx::query_scalar("UPDATE job_checkouts SET fulfilled=1 WHERE session_id=? AND fulfilled=0 RETURNING job_id")
            .bind(session)
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(id) = job {
        sqlx::query("UPDATE jobs SET promoted_at=strftime('%Y-%m-%dT%H:%M:%fZ','now'), paid_until=strftime('%Y-%m-%dT%H:%M:%SZ',max(coalesce(paid_until,''),?),'+7 days') WHERE id=?").bind(now()).bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(job.is_some())
}

pub async fn set_like(pool: &Pool, slug: &str, hash: &[u8], liked: bool) -> sqlx::Result<Option<(i64, bool)>> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let Some(id) = sqlx::query_scalar!("SELECT id FROM projects WHERE slug = ? AND published = 1", slug)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let result = if liked {
        sqlx::query!("INSERT INTO project_likes(project_id, token_hash) VALUES (?, ?) ON CONFLICT DO NOTHING", id, hash)
            .execute(&mut *tx)
            .await?
    } else {
        sqlx::query!("DELETE FROM project_likes WHERE project_id = ? AND token_hash = ?", id, hash)
            .execute(&mut *tx)
            .await?
    };
    let count = sqlx::query_scalar!(r#"SELECT count(*) AS "count!: i64" FROM project_likes WHERE project_id = ?"#, id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Some((count, result.rows_affected() != 0)))
}

pub async fn liked_projects(pool: &Pool, slugs: &[String]) -> sqlx::Result<Vec<Project>> {
    sqlx::query_as::<_, Project>(project_select!(
        "JOIN json_each(?) saved ON p.slug = saved.value WHERE p.published = 1 ORDER BY saved.key"
    ))
    .bind(serde_json::to_string(slugs).expect("string list"))
    .fetch_all(pool)
    .await
}
