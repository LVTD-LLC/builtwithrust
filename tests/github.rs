//! GitHub repository sync, exercised against a local stand-in for api.github.com.
//! No network access is needed.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use builtwithrust::config::{Config, GithubConfig};
use builtwithrust::{SharedState, db};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const TOKEN: &str = "test-admin-token";

/// What the stand-in API knows about one repository.
#[derive(Clone)]
struct Repo {
    stars: i64,
    forks: i64,
    pushed_at: &'static str,
    commit_at: &'static str,
}

/// Languages the stand-in reports for a repository not listed in `Fake::languages`.
const LANGUAGES: &str = r#"{"CSS":10,"Rust":1000}"#;

#[derive(Default)]
struct Fake {
    repos: Mutex<HashMap<String, Repo>>,
    languages: Mutex<HashMap<String, Value>>,
    /// Every request path, in order.
    calls: Mutex<Vec<String>>,
    /// Authorization headers seen.
    auth: Mutex<Vec<Option<String>>>,
    rate_limited: Mutex<bool>,
}

async fn repo(
    State(fake): State<Arc<Fake>>,
    Path((owner, name)): Path<(String, String)>,
    headers: HeaderMap,
) -> axum::response::Response {
    fake.calls.lock().unwrap().push(format!("/repos/{owner}/{name}"));
    fake.auth.lock().unwrap().push(headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).map(String::from));
    if *fake.rate_limited.lock().unwrap() {
        return (StatusCode::FORBIDDEN, [("x-ratelimit-remaining", "0")], "rate limit exceeded").into_response();
    }
    match fake.repos.lock().unwrap().get(&format!("{owner}/{name}")) {
        Some(r) => Json(json!({
            "full_name": format!("{owner}/{name}"), "stargazers_count": r.stars, "forks_count": r.forks,
            "pushed_at": r.pushed_at,
        }))
        .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn commits(
    State(fake): State<Arc<Fake>>,
    Path((owner, name)): Path<(String, String)>,
) -> axum::response::Response {
    fake.calls.lock().unwrap().push(format!("/repos/{owner}/{name}/commits"));
    match fake.repos.lock().unwrap().get(&format!("{owner}/{name}")) {
        Some(r) => Json(json!([{ "sha": "abc", "commit": { "committer": { "date": r.commit_at } } }])).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn languages(
    State(fake): State<Arc<Fake>>,
    Path((owner, name)): Path<(String, String)>,
) -> axum::response::Response {
    fake.calls.lock().unwrap().push(format!("/repos/{owner}/{name}/languages"));
    let known = fake.languages.lock().unwrap().get(&format!("{owner}/{name}")).cloned();
    Json(known.unwrap_or_else(|| serde_json::from_str(LANGUAGES).unwrap())).into_response()
}

async fn app(token: Option<&str>) -> (SharedState, Router, Arc<Fake>, tempfile::TempDir) {
    let fake = Arc::new(Fake::default());
    let server = Router::new()
        .route("/repos/{owner}/{name}", get(repo))
        .route("/repos/{owner}/{name}/commits", get(commits))
        .route("/repos/{owner}/{name}/languages", get(languages))
        .with_state(fake.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });

    let dir = tempfile::tempdir().unwrap();
    let cfg = Config {
        bind_addr: "127.0.0.1:0".into(),
        site_url: "http://test.local".into(),
        database_url: format!("sqlite://{}?mode=rwc", dir.path().join("t.db").display()),
        admin_token: Some(TOKEN.into()),
        posthog: None,
        sentry_dsn: None,
        sentry_environment: "test".into(),
        stripe: None,
        feature_days: 30,
        newsletter: None,
        github: GithubConfig { sync: false, api_url, token: token.map(String::from) },
    };
    let (state, router) = builtwithrust::build(cfg).await.unwrap();
    (state, router, fake, dir)
}

async fn send(router: &Router, req: Request<Body>) -> (StatusCode, String) {
    let resp = router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

fn page(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

fn admin(method: &str, path: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn listing(slug: &str, repo: Option<&str>, stars: Option<i64>) -> Value {
    json!({
        "slug": slug, "name": slug, "tagline": "Rust catalog fixture", "website_url": "https://example.com",
        "repo_url": repo, "stars": stars, "category": "tools", "license": "MIT"
    })
}

async fn add(router: &Router, payload: Value) -> Value {
    let (status, body) = send(router, admin("POST", "/api/admin/projects", payload)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}

async fn sync(router: &Router, slug: &str) -> (StatusCode, Value) {
    let (status, body) = send(router, admin("POST", "/api/admin/github/sync", json!({ "slug": slug }))).await;
    (status, serde_json::from_str(&body).unwrap_or(Value::String(body)))
}

/// Slugs in the order their cards appear on a directory page.
fn order(body: &str) -> Vec<String> {
    body.split("class=\"card")
        .skip(1)
        .filter_map(|card| card.split("href=\"/projects/").nth(1)?.split('"').next().map(String::from))
        .collect()
}

fn days_ago(days: i64) -> &'static str {
    Box::leak(db::now_plus_days(-days).into_boxed_str())
}

#[tokio::test]
async fn sync_stores_facts_shows_them_and_purges_cached_pages() {
    let (state, router, fake, _dir) = app(Some("ghp_example")).await;
    fake.repos.lock().unwrap().insert(
        "acme/tool".into(),
        Repo { stars: 43210, forks: 1234, pushed_at: "2026-12-21T08:00:00Z", commit_at: "2026-12-20T10:11:12+02:00" },
    );
    add(&router, listing("tool", Some("https://github.com/acme/tool/"), Some(5))).await;

    // Prime the page cache with the editor's snapshot.
    let (_, before) = send(&router, page("/projects/tool")).await;
    assert!(before.contains("<dd>5</dd>") && !before.contains("Last commit"));

    let (status, result) = sync(&router, "tool").await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["outcome"], "synced");
    let project = &result["project"];
    assert_eq!(project["stars"], 43210);
    assert_eq!(project["forks"], 1234);
    assert_eq!(project["last_commit_at"], "2026-12-20T08:11:12Z", "stored as UTC");
    assert!(project["github_synced_at"].is_string() && project["github_sync_error"].is_null());
    assert_eq!(fake.auth.lock().unwrap()[0].as_deref(), Some("Bearer ghp_example"));

    let (_, after) = send(&router, page("/projects/tool")).await;
    assert!(after.contains("<dd>43.2k</dd>"), "cached page was purged");
    assert!(after.contains("<dt>Forks</dt><dd>1.2k</dd>"));
    assert!(after.contains(r#"<time datetime="2026-12-20T08:11:12Z">Dec 20, 2026</time>"#));
    let (_, home) = send(&router, page("/")).await;
    assert!(home.contains("Forks") && home.contains("Dec 20, 2026"));

    // A daily star count is not a content change: sitemap lastmod must not move.
    let stored = db::project_by_slug(&state.pool, "tool").await.unwrap().unwrap();
    assert_eq!(stored.updated_at, stored.created_at);
}

#[tokio::test]
async fn editor_snapshots_do_not_regress_synced_stars_but_a_new_repository_resets_them() {
    let (_state, router, fake, _dir) = app(None).await;
    fake.repos.lock().unwrap().insert(
        "acme/tool".into(),
        Repo { stars: 900, forks: 40, pushed_at: "2026-12-01T00:00:00Z", commit_at: "2026-12-01T00:00:00Z" },
    );
    add(&router, listing("tool", Some("https://github.com/acme/tool"), Some(100))).await;
    sync(&router, "tool").await;
    assert_eq!(fake.auth.lock().unwrap()[0], None, "no token configured, none sent");

    let mut edit = listing("tool", Some("https://github.com/acme/tool"), Some(100));
    edit["tagline"] = json!("Edited tagline");
    let kept = add(&router, edit).await;
    assert_eq!((kept["stars"].as_i64(), kept["forks"].as_i64()), (Some(900), Some(40)));
    assert_eq!(kept["tagline"], "Edited tagline");
    assert_eq!(kept["last_commit_at"], "2026-12-01T00:00:00Z");

    let moved = add(&router, listing("tool", Some("https://github.com/acme/other"), Some(7))).await;
    assert_eq!(moved["stars"], 7, "a different repository starts from the editor's number");
    for field in ["forks", "last_commit_at", "languages", "github_synced_at", "github_sync_error"] {
        assert!(moved[field].is_null(), "{field} must reset");
    }
}

#[tokio::test]
async fn unchanged_repositories_cost_one_request() {
    let (_state, router, fake, _dir) = app(None).await;
    fake.repos.lock().unwrap().insert(
        "acme/tool".into(),
        Repo { stars: 10, forks: 1, pushed_at: "2026-11-01T00:00:00Z", commit_at: "2026-10-31T00:00:00Z" },
    );
    add(&router, listing("tool", Some("https://github.com/acme/tool"), None)).await;
    sync(&router, "tool").await;
    assert_eq!(
        *fake.calls.lock().unwrap(),
        ["/repos/acme/tool", "/repos/acme/tool/commits", "/repos/acme/tool/languages"]
    );

    // Stars moved, nothing pushed: the commit date and languages are reused.
    fake.repos.lock().unwrap().get_mut("acme/tool").unwrap().stars = 11;
    let (_, result) = sync(&router, "tool").await;
    assert_eq!(result["project"]["stars"], 11);
    assert_eq!(result["project"]["last_commit_at"], "2026-10-31T00:00:00Z");
    assert_eq!(fake.calls.lock().unwrap().len(), 4);

    // A push asks for the new head commit and languages.
    {
        let mut repos = fake.repos.lock().unwrap();
        let r = repos.get_mut("acme/tool").unwrap();
        r.pushed_at = "2026-12-02T00:00:00Z";
        r.commit_at = "2026-12-02T00:00:00Z";
    }
    let (_, result) = sync(&router, "tool").await;
    assert_eq!(result["project"]["last_commit_at"], "2026-12-02T00:00:00Z");
    assert_eq!(fake.calls.lock().unwrap().len(), 7);
}

#[tokio::test]
async fn missing_repositories_and_rate_limits_keep_the_stored_values() {
    let (state, router, fake, _dir) = app(None).await;
    add(&router, listing("gone", Some("https://github.com/acme/gone"), Some(77))).await;
    add(&router, listing("gitlab", Some("https://gitlab.com/acme/tool"), Some(5))).await;
    add(&router, listing("profile", Some("https://github.com/acme"), Some(6))).await;

    let (status, result) = sync(&router, "gone").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(result["outcome"], "repository not found");
    assert_eq!(result["project"]["stars"], 77);
    assert_eq!(result["project"]["github_sync_error"], "repository not found");
    // An editor's number wins again while GitHub cannot confirm the repository.
    assert_eq!(add(&router, listing("gone", Some("https://github.com/acme/gone"), Some(80))).await["stars"], 80);

    let (_, result) = sync(&router, "profile").await;
    assert_eq!(result["outcome"], "not a GitHub repository URL");
    assert_eq!(fake.calls.lock().unwrap().len(), 1, "an unusable URL never reaches GitHub");
    let (status, _) = sync(&router, "nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    fake.repos.lock().unwrap().insert(
        "acme/live".into(),
        Repo { stars: 1, forks: 1, pushed_at: "2026-12-01T00:00:00Z", commit_at: "2026-12-01T00:00:00Z" },
    );
    add(&router, listing("live", Some("https://github.com/acme/live"), Some(3))).await;
    *fake.rate_limited.lock().unwrap() = true;
    let (status, _) = sync(&router, "live").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let live = db::project_by_slug(&state.pool, "live").await.unwrap().unwrap();
    assert_eq!((live.stars, live.github_synced_at), (Some(3), None), "a rate limit records nothing");
    assert!(state.github.cooldown().is_some(), "the background sync pauses until the limit resets");

    // Queue order: never-synced listings first; other hosts are never queued.
    let cutoff = db::now_plus_hours(1);
    assert_eq!(db::next_github_due(&state.pool, &cutoff).await.unwrap().unwrap().slug, "live");
    let (status, body) = send(&router, page("/api/admin/stats")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    let (_, body) = send(&router, admin("GET", "/api/admin/stats", json!({}))).await;
    let stats: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        stats["github"],
        json!({ "background_sync": false, "token": false, "repositories": 3, "synced": 0, "due": 1, "failing": 2 })
    );

    let (status, body) = send(&router, admin("POST", "/api/admin/github/sync", json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["queued"], 3);
    let (_, body) = send(&router, admin("GET", "/api/admin/stats", json!({}))).await;
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["github"]["due"], 3);
}

#[tokio::test]
async fn directory_filters_and_sorts_by_forks_and_latest_commit() {
    let (_state, router, fake, _dir) = app(None).await;
    for (slug, stars, forks, age) in [("busy", 50, 2000, 3), ("steady", 500, 150, 90), ("quiet", 5000, 20, 400)] {
        fake.repos
            .lock()
            .unwrap()
            .insert(format!("acme/{slug}"), Repo { stars, forks, pushed_at: days_ago(age), commit_at: days_ago(age) });
        add(&router, listing(slug, Some(&format!("https://github.com/acme/{slug}")), None)).await;
        let (status, _) = sync(&router, slug).await;
        assert_eq!(status, StatusCode::OK);
    }
    // No repository: unknown forks and activity.
    add(&router, listing("closed", None, None)).await;

    for (path, expected) in [
        ("/?sort=active", vec!["busy", "steady", "quiet", "closed"]),
        ("/?sort=forks", vec!["busy", "steady", "quiet", "closed"]),
        ("/?sort=stars", vec!["quiet", "steady", "busy", "closed"]),
        ("/?activity=30&sort=name", vec!["busy"]),
        ("/?activity=180&sort=name", vec!["busy", "steady"]),
        ("/?activity=365&sort=name", vec!["busy", "steady"]),
        ("/?forks=100&sort=name", vec!["busy", "steady"]),
        ("/?forks=1000&sort=name", vec!["busy"]),
        ("/?forks=100&activity=30&sort=stars", vec!["busy"]),
        ("/categories/tools?sort=active&forks=100", vec!["busy", "steady"]),
        ("/?forks=garbage&activity=7&sort=name", vec!["busy", "closed", "quiet", "steady"]),
    ] {
        let (status, body) = send(&router, page(path)).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(order(&body), expected, "{path}");
    }

    let (_, body) = send(&router, page("/?forks=100&activity=180&sort=active")).await;
    assert!(body.contains(r#"<option value="100" selected>100 or more</option>"#));
    assert!(body.contains(r#"<option value="180" selected>In the last 6 months</option>"#));
    assert!(body.contains(r#"<option value="active" selected>Recently updated</option>"#));
    assert!(body.contains("<details class=\"browse-more\" open>"), "active refinements stay visible");
    assert!(body.contains("read from GitHub about once a day"));
    assert!(body.contains("Latest commit first."));
}

#[tokio::test]
async fn pagination_links_keep_the_new_filters() {
    let (_state, router, fake, _dir) = app(None).await;
    for n in 0..17 {
        let slug = format!("p{n:02}");
        fake.repos.lock().unwrap().insert(
            format!("acme/{slug}"),
            Repo { stars: n, forks: 500, pushed_at: days_ago(1), commit_at: days_ago(1) },
        );
        add(&router, listing(&slug, Some(&format!("https://github.com/acme/{slug}")), None)).await;
        sync(&router, &slug).await;
    }
    let (_, body) = send(&router, page("/?forks=100&activity=30&sort=forks")).await;
    assert!(
        body.contains(r#"href="/?forks=100&amp;activity=30&amp;sort=forks&amp;page=2#projects""#),
        "{}",
        &body[body.find("pagination").unwrap_or(0)..]
    );
}

/// The answer block of a listing page, with tags removed.
fn answer(body: &str) -> Option<String> {
    let block = body.split(r#"aria-labelledby="written-in-rust""#).nth(1)?.split("</section>").next()?;
    let mut text = String::new();
    let mut tag = true; // the split left the end of the <section> tag
    for c in block.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => text.push(c),
            _ => {}
        }
    }
    Some(text)
}

#[tokio::test]
async fn listing_pages_say_how_much_of_the_repository_is_rust() {
    let (state, router, fake, _dir) = app(None).await;
    let cases = [
        (
            "pure",
            json!({ "Rust": 1000 }),
            Some("Is pure written in Rust?Yes. Rust is 100% of the code in the acme/pure repository."),
        ),
        (
            "nearly",
            json!({ "Shell": 27, "Rust": 972, "Nix": 1 }),
            Some(
                "Is nearly written in Rust?Yes. Rust is 97.2% of the code in the acme/nearly repository. The next largest is Shell (2.7%).",
            ),
        ),
        (
            "mostly",
            json!({ "CSS": 100, "TypeScript": 200, "Rust": 700 }),
            Some(
                "Is mostly written in Rust?Mostly. Rust is 70% of the code in the acme/mostly repository. The next largest are TypeScript (20%) and CSS (10%).",
            ),
        ),
        (
            "monorepo",
            json!({ "Rust": 170, "JavaScript": 455, "TypeScript": 375 }),
            Some(
                "How much of the monorepo repository is Rust?Rust is 17% of the code in the acme/monorepo repository, where JavaScript is the largest language at 45.5%. The count covers the whole repository, which can include tests, a frontend or other projects",
            ),
        ),
        // Release-only and wrapper repositories say nothing about the application.
        ("releases", json!({}), None),
        ("wrapper", json!({ "PowerShell": 60, "Shell": 40 }), None),
        // Answered in more depth by its own section.
        ("zed", json!({ "Rust": 1000 }), None),
    ];
    for (slug, languages, _) in &cases {
        let repo = format!("acme/{slug}");
        fake.languages.lock().unwrap().insert(repo.clone(), languages.clone());
        fake.repos.lock().unwrap().insert(
            repo.clone(),
            Repo { stars: 1, forks: 1, pushed_at: "2026-12-01T00:00:00Z", commit_at: "2026-12-01T00:00:00Z" },
        );
        add(&router, listing(slug, Some(&format!("https://github.com/{repo}")), None)).await;
        let (_, before) = send(&router, page(&format!("/projects/{slug}"))).await;
        assert_eq!(answer(&before), None, "{slug}: nothing is claimed before GitHub was read");
        let (status, result) = sync(&router, slug).await;
        assert_eq!(status, StatusCode::OK, "{result}");
        assert!(result["project"]["languages"].is_array(), "admin responses carry real JSON");
    }
    for (slug, _, expected) in &cases {
        let (_, body) = send(&router, page(&format!("/projects/{slug}"))).await;
        let text = answer(&body);
        assert_eq!(body.contains("class=\"rust-meter\""), expected.is_some(), "{slug}");
        match expected {
            Some(start) => assert!(text.as_deref().is_some_and(|t| t.starts_with(start)), "{slug}: {text:?}"),
            None => assert_eq!(text, None, "{slug}"),
        }
        assert_eq!(body.contains("<dt>Rust code</dt>"), *slug == "zed", "{slug}");
    }

    // The new answer is a content change; listings without one keep their date.
    sqlx::query("UPDATE projects SET updated_at = '2026-10-01T00:00:00Z'").execute(&state.pool).await.unwrap();
    state.cache.purge();
    let (_, xml) = send(&router, page("/sitemap.xml")).await;
    assert!(xml.contains("/projects/pure</loc><lastmod>2026-12-22T00:00:00Z</lastmod>"));
    assert!(xml.contains("/projects/releases</loc><lastmod>2026-10-01T00:00:00Z</lastmod>"));

    // A share that moves shows up on the cached page after the next push.
    fake.languages.lock().unwrap().insert("acme/pure".into(), json!({ "Rust": 900, "C": 100 }));
    fake.repos.lock().unwrap().get_mut("acme/pure").unwrap().pushed_at = "2026-12-02T00:00:00Z";
    sync(&router, "pure").await;
    let (_, body) = send(&router, page("/projects/pure")).await;
    assert!(answer(&body).unwrap().contains("Rust is 90% of the code"));
}

/// The homepage list reads each app's Rust share from the synced repository data.
#[tokio::test]
async fn homepage_lists_popular_rust_apps_by_measured_share() {
    let (_state, router, fake, _dir) = app(None).await;
    for (slug, rust, other) in
        [("zed", 985, 15), ("cap", 628, 372), ("rustdesk", 701, 299), ("krokiet", 563, 437), ("anki", 340, 660)]
    {
        let repo = format!("acme/{slug}");
        fake.repos.lock().unwrap().insert(
            repo.clone(),
            Repo { stars: 12000, forks: 1, pushed_at: "2026-12-01T00:00:00Z", commit_at: "2026-12-01T00:00:00Z" },
        );
        fake.languages.lock().unwrap().insert(repo.clone(), json!({ "Rust": rust, "TypeScript": other }));
        add(&router, listing(slug, Some(&format!("https://github.com/{repo}")), None)).await;
    }
    add(&router, listing("discord", None, None)).await;

    // Without language data there is nothing to rank, so the section stays out.
    assert!(!send(&router, page("/")).await.1.contains("popular-rust-apps"));
    for slug in ["zed", "cap", "rustdesk", "krokiet", "anki"] {
        assert_eq!(sync(&router, slug).await.0, StatusCode::OK);
    }

    let (_, home) = send(&router, page("/")).await;
    let section = home.split("id=\"popular-rust-apps\"").nth(1).unwrap().split("</section>").next().unwrap();
    assert!(section.contains("Windows, macOS, Linux · 98.5% Rust · 12.0k stars"));
    assert!(section.contains("62.8% Rust") && section.contains("70.1% Rust"));
    assert!(section.contains("data-ph-capture-attribute-bwr-surface=\"popular_apps\""));
    assert!(section.contains("href=\"/guides/rust-apps-for-windows\""));
    assert!(section.contains("href=\"/guides/apps-rewritten-in-rust\""));
    assert!(section.contains("href=\"/es/aplicaciones-hechas-en-rust\""));
    let (listed, elsewhere) = section.split_once("less than half of the repository").unwrap();
    assert!(!listed.contains("/projects/anki") && elsewhere.contains("anki</a> (34%)."));
    assert!(elsewhere.contains("/projects/discord") && !section.contains("/projects/figma"));
    assert!(home.find("id=\"projects\"").unwrap() < home.find("id=\"popular-rust-apps\"").unwrap());
    for path in ["/?sort=stars", "/?page=2", "/?q=zed", "/categories/tools"] {
        assert!(!send(&router, page(path)).await.1.contains("popular-rust-apps"), "{path}");
    }

    // A repository that is now mostly another language moves to the second line.
    fake.languages.lock().unwrap().insert("acme/cap".into(), json!({ "Rust": 40, "TypeScript": 60 }));
    fake.repos.lock().unwrap().get_mut("acme/cap").unwrap().pushed_at = "2026-12-22T00:00:00Z";
    sync(&router, "cap").await;
    let (_, home) = send(&router, page("/")).await;
    let section = home.split("id=\"popular-rust-apps\"").nth(1).unwrap().split("</section>").next().unwrap();
    let (listed, elsewhere) = section.split_once("less than half of the repository").unwrap();
    assert!(listed.contains("/projects/krokiet") && !listed.contains("/projects/cap"));
    assert!(elsewhere.contains("cap</a> (40%) and "));

    send(&router, admin("DELETE", "/api/admin/projects/zed", json!({}))).await;
    assert!(!send(&router, page("/")).await.1.contains("popular-rust-apps"), "two apps are not a list");
}
