//! End-to-end tests against the real router with a throwaway SQLite file.
//! Run with `cargo test`. No network access is needed: PostHog is disabled
//! and Stripe is only exercised through the webhook (signed locally).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use builtwithrust::config::{Config, StripeConfig};
use builtwithrust::{SharedState, db};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "test-admin-token";
const WEBHOOK_SECRET: &str = "whsec_test";

async fn app() -> (SharedState, Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("t.db");
    let cfg = Config {
        bind_addr: "127.0.0.1:0".into(),
        site_url: "http://test.local".into(),
        database_url: format!("sqlite://{}?mode=rwc", db_path.display()),
        admin_token: Some(TOKEN.into()),
        posthog: None,
        sentry_dsn: None,
        sentry_environment: "test".into(),
        stripe: Some(StripeConfig {
            secret_key: "sk_test_x".into(),
            webhook_secret: WEBHOOK_SECRET.into(),
            price_id: "price_x".into(),
        }),
        feature_days: 30,
        github: Default::default(),
        newsletter: None,
    };
    let (state, router) = builtwithrust::build(cfg).await.unwrap();
    (state, router, dir)
}

async fn send(router: &Router, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, String) {
    let resp = router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

fn get(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

fn admin_json(method: &str, path: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn form(path: &str, body: &str) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn sample_project(slug: &str) -> Value {
    json!({
        "slug": slug, "name": "Sample Tool", "tagline": "A sample tagline.",
        "website_url": "https://sample.example", "repo_url": "https://github.com/x/y",
        "stars": 1234, "license": "MIT", "stack": ["axum", "tokio"],
        "category": "developer-tools", "verified": true
    })
}

#[tokio::test]
async fn home_and_guides_expose_one_versioned_share_image() {
    let (state, app, _dir) = app().await;
    for (path, asset) in [
        ("/", "brand/directory-card.png"),
        ("/guides/rust-python-tools", "python-tools.png"),
        ("/guides/rust-terminal-tools", "terminal-tools.png"),
        ("/guides/zed-vs-lapce", "editor-choice.png"),
    ] {
        let (_, _, body) = send(&app, get(path)).await;
        let url = format!("http://test.local{}", state.asset_url(asset));
        assert_eq!(body.matches(r#"property="og:image""#).count(), 1);
        assert!(body.contains(&format!(r#"property="og:image" content="{url}""#)));
        assert!(body.contains(&format!(r#"name="twitter:image" content="{url}""#)));
        assert!(body.contains(r#"name="twitter:card" content="summary_large_image""#));
    }
}

#[tokio::test]
async fn fish_listing_distinguishes_shell_and_language_servers_without_leaking_to_other_projects() {
    let (_state, app, _dir) = app().await;
    let seed: Vec<Value> = serde_json::from_str(include_str!("../seed/projects.json")).unwrap();
    let fish = seed.into_iter().find(|p| p["slug"] == "fish").unwrap();
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", fish)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/fish")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("shell implementation was ported from C++ to Rust"));
    assert!(!body.contains("entire codebase was ported"));
    assert!(body.contains("Fish, fish-lsp or rust-analyzer?"));
    assert!(body.contains("TypeScript language server"));
    assert!(body.contains("href=\"/guides/rust-terminal-tools\""));
    assert!(body.contains("href=\"http://test.local/projects/fish\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/fish")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("fish-tools-title"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/fish</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-10-14T00:00:00Z");
}

#[tokio::test]
async fn database_catalog_sources_are_scoped_to_their_listings() {
    let (_state, app, _dir) = app().await;
    for (slug, expected) in [
        ("meilisearch", "Community and Enterprise code"),
        ("surrealdb", "FoundationDB support ended in 3.0.0"),
        ("other", ""),
    ] {
        send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        let path = format!("/projects/{slug}");
        let (status, headers, body) = send(&app, get(&path)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.contains("id=\"source-scope-title\""), !expected.is_empty());
        assert!(body.contains(expected));
        if !expected.is_empty() {
            assert!(body.contains("href=\"/categories/databases-search#database-workflows\""));
        }
        let conditional =
            Request::get(&path).header(header::IF_NONE_MATCH, &headers[header::ETAG]).body(Body::empty()).unwrap();
        assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    }
}

#[tokio::test]
async fn warp_listing_scopes_licenses_and_distinguishes_framework_with_cached_rendering() {
    let (_state, app, _dir) = app().await;
    let seed: Vec<Value> = serde_json::from_str(include_str!("../seed/projects.json")).unwrap();
    let warp = seed.into_iter().find(|p| p["slug"] == "warp").unwrap();
    assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", warp)).await.0, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/warp")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("AGPL-3.0 (client); MIT (UI crates)"));
    assert!(!body.contains("Proprietary"));
    assert!(body.contains("hosted-service terms"));
    assert!(body.contains("Warp terminal or the warp web framework?"));
    assert!(body.contains("href=\"https://docs.rs/warp/latest/warp/\""));
    assert!(body.contains("href=\"https://github.com/warpdotdev/warp#licensing\""));
    assert!(body.contains("href=\"/guides/rust-terminal-tools\""));
    assert!(body.contains("href=\"http://test.local/projects/warp\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/warp")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("warp-tools-title"));
}

#[tokio::test]
async fn shiprust_is_featured_without_a_paid_campaign() {
    let (state, app, _dir) = app().await;
    for slug in ["shiprust", "other"] {
        send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
    }
    let project = db::project_by_slug(&state.pool, "shiprust").await.unwrap().unwrap();
    assert!(project.is_featured());
    assert!(project.featured_until.is_none());
    let (_, _, html) = send(&app, get("/")).await;
    assert_eq!(card_slugs(&html), ["shiprust", "other"]);
    assert!(db::pending_newsletter_features(&state.pool).await.unwrap().is_empty());
}

#[tokio::test]
async fn public_pages_render() {
    let (_state, app, _dir) = app().await;
    assert_eq!(send(&app, get("/feature")).await.0, StatusCode::NOT_FOUND);
    for path in
        ["/", "/categories", "/submit", "/terms", "/privacy", "/llms.txt", "/sitemap.xml", "/robots.txt", "/healthz"]
    {
        let (status, _, _) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
    let (status, _, body) = send(&app, get("/projects/nope")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("Not found"));

    let (_, headers, body) = send(&app, get("/healthz")).await;
    assert_eq!(body, "ok");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(headers["x-deployment-revision"], option_env!("BUILD_REVISION").unwrap_or("development"));
}

#[tokio::test]
async fn category_discovery_has_headings_unique_metadata_and_crawlable_links() {
    let (_state, app, _dir) = app().await;
    let mut project = sample_project("seo-tool");
    project["category_name"] = json!("Developer Tools");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", project)).await;
    assert_eq!(status, StatusCode::OK);
    for path in ["/categories/developer-tools", "/categories/developer-tools?sort=name"] {
        let (status, _, body) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.matches("<h1>").count(), 1);
        assert!(body.contains("<h1>Developer tools written in Rust</h1>"));
        assert!(body.contains("content=\"Developer tools written in Rust. Compare projects"));
        assert!(body.contains("rel=\"canonical\" href=\"http://test.local/categories/developer-tools\""));
    }
    // A mapped category uses its search wording; Games and new categories keep the default.
    for (slug, name, heading) in [
        ("communication", "Communication", "Chat and email apps written in Rust"),
        ("games", "Games", "Games built with Rust"),
        ("robots", "Robots", "Robots built with Rust"),
    ] {
        let mut project = sample_project(&format!("{slug}-project"));
        project["category"] = json!(slug);
        project["category_name"] = json!(name);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
        let (_, _, body) = send(&app, get(&format!("/categories/{slug}"))).await;
        assert!(body.contains(&format!("<h1>{heading}</h1>")), "{slug}");
        if slug != "games" {
            assert!(body.contains(&format!("<title>{heading} — Built with Rust</title>")), "{slug}");
        }
    }
    for _ in 0..2 {
        let (_, _, home) = send(&app, get("/")).await;
        assert_eq!(home.matches("<h1>").count(), 1);
        assert!(home.contains("aria-label=\"Browse projects by category\""));
        assert!(home.contains("href=\"/categories/developer-tools\""));
    }
    let (_, _, search) = send(&app, get("/?q=Sample")).await;
    assert_eq!(search.matches("<h1>").count(), 1);
    let (status, _, _) = send(&app, get("/categories/missing")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn admin_requires_token() {
    let (_state, app, _dir) = app().await;
    let (status, _, _) = send(&app, get("/api/admin/stats")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let bad =
        Request::get("/api/admin/stats").header(header::AUTHORIZATION, "Bearer wrong").body(Body::empty()).unwrap();
    let (status, _, _) = send(&app, bad).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, body) = send(&app, admin_json("GET", "/api/admin/stats", json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"projects\":0"));
}

#[tokio::test]
async fn upsert_project_appears_and_cache_purges() {
    let (state, app, _dir) = app().await;
    // Warm the cache with an empty home page.
    let (_, _, body) = send(&app, get("/")).await;
    assert!(!body.contains("Sample Tool"));
    assert!(!state.cache.is_empty());

    let (status, _, body) = send(&app, admin_json("POST", "/api/admin/projects", sample_project("sample-tool"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let p: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(p["slug"], "sample-tool");
    assert_eq!(p["category_name"], "Developer Tools");

    let (_, _, body) = send(&app, get("/")).await;
    assert!(body.contains("Sample Tool"), "home should show the new project after purge");
    let (status, _, body) = send(&app, get("/projects/sample-tool")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("1.2k"));
    assert!(body.contains("tokio"));
    let (status, _, _) = send(&app, get("/categories/developer-tools")).await;
    assert_eq!(status, StatusCode::OK);

    // Update in place: same slug, new name.
    let mut updated = sample_project("sample-tool");
    updated["name"] = json!("Renamed Tool");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", updated)).await;
    assert_eq!(status, StatusCode::OK);
    let (_, _, body) = send(&app, get("/projects/sample-tool")).await;
    assert!(body.contains("Renamed Tool"));

    // Search is live and uncached.
    let (_, _, body) = send(&app, get("/?q=renamed")).await;
    assert!(body.contains("Renamed Tool"));
    let (_, _, body) = send(&app, get("/?q=zzzzzz")).await;
    assert!(body.contains("Nothing here yet"));

    // Delete.
    let (status, _, _) = send(&app, admin_json("DELETE", "/api/admin/projects/sample-tool", json!({}))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = send(&app, get("/projects/sample-tool")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn invalid_project_is_rejected() {
    let (_state, app, _dir) = app().await;
    let bad = json!({ "name": "X", "tagline": "y", "website_url": "ftp://nope" });
    let (status, _, body) = send(&app, admin_json("POST", "/api/admin/projects", bad)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("website_url"));
}

#[tokio::test]
async fn cached_pages_send_etag_and_compression() {
    let (_state, app, _dir) = app().await;
    let req = Request::get("/").header(header::ACCEPT_ENCODING, "gzip, br").body(Body::empty()).unwrap();
    let (status, headers, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "br");
    let etag = headers.get(header::ETAG).unwrap().clone();
    let req = Request::get("/").header(header::IF_NONE_MATCH, etag).body(Body::empty()).unwrap();
    let (status, _, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
}

#[tokio::test]
async fn submission_flow() {
    let (_state, app, _dir) = app().await;
    // Honeypot filled: accepted silently, nothing stored.
    let (status, _, _) = send(&app, form("/submit", "url=https%3A%2F%2Fspam.example&website=bot")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    // Bad URL.
    let (status, _, body) = send(&app, form("/submit", "url=not-a-url")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("full URL"));
    for suffix in ["", "&email=", "&email=++", "&email=nope", "&email=a@@b.co"] {
        let payload = format!("url=https%3A%2F%2Fgood.example{suffix}");
        let (status, _, body) = send(&app, form("/submit", &payload)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body.contains("Please enter a valid email address."));
    }
    let (_, _, page) = send(&app, get("/submit")).await;
    assert!(page.contains(r#"type="email" name="email" required"#));
    // Good.
    let (status, headers, _) =
        send(&app, form("/submit", "url=https%3A%2F%2Fgood.example&email=a%40b.co&note=hi&repo_url=https://github.com/example/good&twitter_url=https://x.com/good")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers.get(header::LOCATION).unwrap(), "/submit/thanks");

    let (status, _, body) = send(&app, admin_json("GET", "/api/admin/submissions", json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    let subs: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(subs.len(), 1, "honeypot submission must not be stored");
    assert_eq!(subs[0]["url"], "https://good.example");
    assert_eq!(subs[0]["email"], "a@b.co");
    assert_eq!(subs[0]["repo_url"], "https://github.com/example/good");
    assert_eq!(subs[0]["twitter_url"], "https://x.com/good");
    assert_eq!(subs[0]["status"], "pending");
    let id = subs[0]["id"].as_i64().unwrap();

    // Approve and create the listing in one call.
    let review = json!({ "status": "approved", "project": sample_project("good") });
    let (status, _, body) =
        send(&app, admin_json("POST", &format!("/api/admin/submissions/{id}/review"), review)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["submission"]["status"], "approved");
    assert_eq!(v["submission"]["project_id"], v["project"]["id"]);
    let (status, _, detail) = send(&app, get("/projects/good")).await;
    assert!(detail.contains("https://x.com/good"));
    assert_eq!(status, StatusCode::OK);

    // Rate limit: 5 per day per IP.
    for _ in 0..4 {
        let (status, _, _) = send(&app, form("/submit", "url=https%3A%2F%2Fx.example&email=a%40b.co")).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
    }
    let (status, _, body) = send(&app, form("/submit", "url=https%3A%2F%2Fx.example&email=a%40b.co")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("try again tomorrow"));
}

#[tokio::test]
async fn stripe_webhook_features_project_once() {
    let (state, app, _dir) = app().await;
    let (_, _, body) = send(&app, admin_json("POST", "/api/admin/projects", sample_project("paid"))).await;
    let p: Value = serde_json::from_str(&body).unwrap();
    let project_id = p["id"].as_i64().unwrap();
    db::create_payment(&state.pool, "cs_test_123", project_id, Some("a@b.co")).await.unwrap();

    let event = json!({
        "id": "evt_1", "type": "checkout.session.completed",
        "data": { "object": {
            "id": "cs_test_123", "payment_status": "paid", "payment_intent": "pi_1",
            "amount_total": 29900, "currency": "usd", "metadata": { "project_slug": "paid" }
        }}
    });
    let payload = event.to_string();
    let stripe = state.stripe.as_ref().unwrap();
    let ts = time::OffsetDateTime::now_utc().unix_timestamp();

    // Wrong signature.
    let req = Request::post("/api/stripe/webhook")
        .header("stripe-signature", format!("t={ts},v1=deadbeef"))
        .body(Body::from(payload.clone()))
        .unwrap();
    let (status, _, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Right signature.
    let sig = stripe.sign_for_test(payload.as_bytes(), ts);
    let req = Request::post("/api/stripe/webhook")
        .header("stripe-signature", &sig)
        .body(Body::from(payload.clone()))
        .unwrap();
    let (status, _, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::OK);
    let project = db::project_by_slug(&state.pool, "paid").await.unwrap().unwrap();
    assert!(project.is_featured());
    let first_until = project.featured_until.clone().unwrap();
    let (_, _, detail) = send(&app, get("/projects/paid")).await;
    assert!(detail.contains("Feature this project"));
    assert!(detail.contains(r#"name="project_slug" value="paid""#));

    // Replay of the same event id is ignored (no double extension).
    let req = Request::post("/api/stripe/webhook")
        .header("stripe-signature", &sig)
        .body(Body::from(payload.clone()))
        .unwrap();
    let (status, _, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::OK);
    let project = db::project_by_slug(&state.pool, "paid").await.unwrap().unwrap();
    assert_eq!(project.featured_until.unwrap(), first_until);

    let slots = db::pending_newsletter_features(&state.pool).await.unwrap();
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].1, "paid");
    assert!(db::record_newsletter_issue(&state.pool, slots[0].0, "10").await.unwrap());
    assert!(db::pending_newsletter_features(&state.pool).await.unwrap().is_empty());

    // Featured projects appear once, in the normal listing.
    let (_, _, body) = send(&app, get("/")).await;
    assert!(!body.contains("Featured projects"));
    assert_eq!(body.matches("href=\"/projects/paid\"").count(), 1);
    assert!(body.contains("class=\"card card-featured\""));
    // Success page resolves the project from the session id.
    let (status, _, body) = send(&app, get("/feature/success?session_id=cs_test_123")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Sample Tool"));
}

#[tokio::test]
async fn admin_can_feature_manually() {
    let (state, app, _dir) = app().await;
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("manual"))).await;
    let (status, _, body) =
        send(&app, admin_json("POST", "/api/admin/projects/manual/feature", json!({ "days": 7 }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let project = db::project_by_slug(&state.pool, "manual").await.unwrap().unwrap();
    assert!(project.is_featured());
    let mut regular = sample_project("regular");
    regular["stars"] = json!(999999);
    send(&app, admin_json("POST", "/api/admin/projects", regular)).await;
    for path in ["/", "/?q=Sample", "/categories/developer-tools"] {
        let (status, _, body) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.matches("href=\"/projects/manual\"").count(), 1);
        assert!(body.find("/projects/manual").unwrap() < body.find("/projects/regular").unwrap());
        assert_eq!(body.matches("class=\"card card-featured\"").count(), 1);
    }
    let (status, _, _) =
        send(&app, admin_json("POST", "/api/admin/projects/manual/feature", json!({ "days": 0 }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

fn sample_job(slug: &str) -> Value {
    json!({
        "slug": slug, "title": "Senior Rust Engineer", "company": "Acme",
        "url": "https://acme.example/jobs/1", "description": "Build the core.\n\nShip it.",
        "location": "Berlin", "workplace": "hybrid", "seniority": "Senior",
        "salary_min": 140000, "salary_max": 180000, "tags": ["tokio", " postgres "],
        "source_url": "https://acme.example/jobs/1", "source_name": "Acme careers",
        "posted_at": "2026-12-01T00:00:00Z", "expires_at": "2099-01-01T00:00:00Z"
    })
}

#[tokio::test]
async fn jobs_pages_are_discoverable_cached_and_purged_on_write() {
    let (state, app, _dir) = app().await;
    // Empty state: page renders, nav links to it, sitemap lists it.
    let (status, _, body) = send(&app, get("/")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(r#"href="/jobs""#));
    let (status, _, body) = send(&app, get("/jobs")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<h1>Rust jobs</h1>"));
    assert!(body.contains("No open roles right now"));
    assert!(body.contains(r#"rel="canonical" href="http://test.local/jobs""#));
    assert!(!body.contains("More Rust jobs")); // no related list on an empty board
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    assert!(sitemap.contains("<loc>http://test.local/jobs</loc>"));
    assert!(!state.cache.is_empty());

    // Writes purge the cache so the new job appears.
    let (status, _, body) = send(&app, admin_json("POST", "/api/admin/jobs", sample_job("acme-senior"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let j: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(j["slug"], "acme-senior");
    assert_eq!(j["tags"], json!(["tokio", "postgres"]));
    assert_eq!(j["published"], 1);

    let (status, _, body) = send(&app, get("/jobs")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Senior Rust Engineer"));
    assert!(body.contains(r#"href="/jobs/acme-senior""#));
    assert!(body.contains("content=\"1 Rust job at companies"));

    // Detail page.
    let (status, _, body) = send(&app, get("/jobs/acme-senior")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<h1>Senior Rust Engineer</h1>"));
    assert!(body.contains(r#"rel="canonical" href="http://test.local/jobs/acme-senior""#));
    assert!(body.contains(r#"href="https://acme.example/jobs/1?utm_source=builtwithrust&amp;utm_medium=referral&amp;utm_campaign=jobs" rel="noopener nofollow""#));
    assert!(body.contains("$140k") && body.contains("180k/yr"), "salary line");
    assert!(body.contains("Hybrid · Berlin"));
    assert!(body.contains("<p>Build the core.</p>"));
    assert!(body.contains("<p>Ship it.</p>"));
    assert!(body.contains("Acme careers"));
    // Cached: second hit returns the same bytes with an ETag.
    let (_, headers, _) = send(&app, get("/jobs/acme-senior")).await;
    assert!(headers[header::ETAG].to_str().is_ok());

    // Admin list includes everything; delete purges.
    let (status, _, body) = send(&app, admin_json("GET", "/api/admin/jobs", json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap().as_array().unwrap().len(), 1);
    let (status, _, _) = send(&app, admin_json("DELETE", "/api/admin/jobs/acme-senior", json!({}))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = send(&app, get("/jobs/acme-senior")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, _, body) = send(&app, get("/jobs")).await;
    assert!(!body.contains("Senior Rust Engineer"));
}

#[tokio::test]
async fn jobs_hide_unpublished_and_expired_and_sort_featured_first() {
    let (_state, app, _dir) = app().await;
    for (slug, extra) in [
        ("plain", json!({})),
        ("star", json!({"featured": true, "posted_at": "2026-11-01T00:00:00Z"})),
        ("expired", json!({"expires_at": "2020-01-01T00:00:00Z"})),
        ("hidden", json!({"published": false})),
    ] {
        let mut job = sample_job(slug);
        for (k, v) in extra.as_object().unwrap() {
            job[k] = v.clone();
        }
        let (status, _, body) = send(&app, admin_json("POST", "/api/admin/jobs", job)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, _, body) = send(&app, get("/jobs")).await;
    assert_eq!(status, StatusCode::OK);
    let star = body.find("/jobs/star").unwrap();
    let plain = body.find("/jobs/plain").unwrap();
    assert!(star < plain, "featured job must come first");
    assert!(!body.contains("/jobs/expired"));
    assert!(!body.contains("/jobs/hidden"));
    for path in ["/jobs/expired", "/jobs/hidden"] {
        let (status, _, _) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
    // "More Rust jobs" on the plain page links only to the live sibling.
    let (_, _, body) = send(&app, get("/jobs/plain")).await;
    assert!(body.contains("More Rust jobs"));
    assert!(body.contains(r#"href="/jobs/star""#));
    assert!(!body.contains(r#"href="/jobs/expired""#));
}

#[tokio::test]
async fn jobs_require_token_and_validate_input() {
    let (_state, app, _dir) = app().await;
    let (status, _, _) = send(&app, get("/api/admin/jobs")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let post = Request::post("/api/admin/jobs").body(Body::from(sample_job("x").to_string())).unwrap();
    let (status, _, _) = send(&app, post).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    for (patch, needle) in [
        (json!({"url": "ftp://nope"}), "url must start with"),
        (json!({"workplace": "space"}), "workplace must be"),
        (json!({"salary_min": 200000, "salary_max": 100000}), "salary_min must not exceed"),
        (json!({"salary_currency": "DOLLAR"}), "salary_currency"),
        (json!({"salary_period": "week"}), "salary_period must be"),
        (json!({"posted_at": "yesterday"}), "posted_at must be"),
        (json!({"expires_at": "soon"}), "expires_at must be"),
    ] {
        let mut job = sample_job("bad");
        for (k, v) in patch.as_object().unwrap() {
            job[k] = v.clone();
        }
        let (status, _, body) = send(&app, admin_json("POST", "/api/admin/jobs", job)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body.contains(needle), "{body}");
    }
    // Nothing was stored.
    let (_, _, body) = send(&app, admin_json("GET", "/api/admin/jobs", json!({}))).await;
    assert_eq!(body, "[]");
}

#[tokio::test]
async fn job_upsert_is_stable_and_defaults_slug_from_posted_date() {
    let (_state, app, _dir) = app().await;
    // No slug: derived from company + title + posted_at day.
    let mut job = sample_job("");
    job.as_object_mut().unwrap().remove("slug");
    job["posted_at"] = json!("2026-12-05T10:00:00Z");
    let (status, _, body) = send(&app, admin_json("POST", "/api/admin/jobs", job.clone())).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["slug"], "acme-senior-rust-engineer-2026-12-05");

    // Re-posting with the same derived slug updates in place instead of duplicating.
    job["title"] = json!("Staff Rust Engineer");
    job["slug"] = json!("acme-senior-rust-engineer-2026-12-05");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/jobs", job)).await;
    assert_eq!(status, StatusCode::OK);
    let (_, _, body) = send(&app, admin_json("GET", "/api/admin/jobs", json!({}))).await;
    let all = serde_json::from_str::<Value>(&body).unwrap();
    assert_eq!(all.as_array().unwrap().len(), 1);
    assert_eq!(all[0]["title"], "Staff Rust Engineer");
}

#[tokio::test]
async fn indexnow_ownership_is_public_plain_text() {
    let (_state, router, _dir) = app().await;
    let key = include_str!("../indexnow-key.txt").trim();
    let (status, headers, body) = send(&router, get(&format!("/{key}.txt"))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers[header::CONTENT_TYPE].to_str().unwrap().starts_with("text/plain"));
    assert_eq!(body.trim(), key);
    let (status, _, _) = send(&router, get("/not-an-indexnow-key.txt")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn sitemap_preserves_full_modification_timestamp() {
    let (state, router, _dir) = app().await;
    let (status, _, _) =
        send(&router, admin_json("POST", "/api/admin/projects", sample_project("timestamp-check"))).await;
    assert_eq!(status, StatusCode::OK);
    let project = db::project_by_slug(&state.pool, "timestamp-check").await.unwrap().unwrap();
    let updated = &project.updated_at;
    assert!(updated.contains('T'));
    let (status, _, body) = send(&router, get("/sitemap.xml")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(&format!("<lastmod>{updated}</lastmod>")));
}

// Distinct fixtures make combined filters, unknown metadata, and explicit sorting observable.
async fn browse_catalog(app: &Router) {
    for (slug, name, stars, category, stack, license, repo, verified, published) in [
        ("alpha", "Alpha", Some(9000), "tools", "tokio", "MIT", Some("https://github.com/x/a"), true, true),
        ("beta", "beta", Some(20), "tools", "tokio", "MIT", Some("https://github.com/x/b"), true, true),
        ("gamma", "Gamma", None, "tools", "axum", "Apache-2.0", None, false, true),
        ("delta", "Delta", Some(0), "apps", "tokio", "MIT", Some("https://github.com/x/d"), true, true),
        ("secret", "Secret", Some(1), "private", "private-stack", "private-license", None, true, false),
    ] {
        let payload = json!({ "slug": slug, "name": name, "tagline": "Rust catalog fixture", "website_url": "https://example.com", "stars": stars, "category": category, "stack": [stack], "license": license, "repo_url": repo, "verified": verified, "published": published });
        let (status, _, _) = send(app, admin_json("POST", "/api/admin/projects", payload)).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, _, _) = send(app, admin_json("POST", "/api/admin/projects/gamma/feature", json!({"days":30}))).await;
    assert_eq!(status, StatusCode::OK);
}

fn card_slugs(body: &str) -> Vec<&str> {
    body.split("href=\"/projects/").skip(1).map(|s| s.split('"').next().unwrap()).collect()
}

#[tokio::test]
async fn directory_filters_combine_and_preserve_selected_values() {
    let (state, app, _dir) = app().await;
    browse_catalog(&app).await;
    let (_, _, default) = send(&app, get("/")).await;
    assert_eq!(card_slugs(&default), ["gamma", "delta", "beta", "alpha"]);
    assert!(!default.contains("private-stack"));
    assert!(!default.contains("private-license"));
    let cache_size = state.cache.len();
    let path = "/?q=rust&category=tools&stack=tokio&license=MIT&source=available&verified=1&stars=under-1000&sort=name";
    let (status, headers, body) = send(&app, get(path)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(card_slugs(&body), ["beta"]);
    assert!(body.contains("value=\"tokio\" selected"));
    assert!(body.contains("value=\"MIT\" selected"));
    assert!(body.contains("value=\"1\" checked"));
    assert!(body.contains("Showing <strong>1–1</strong> of <strong>1</strong> projects"));
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(state.cache.len(), cache_size, "arbitrary combinations must not grow the cache");
    let (_, _, body) = send(&app, get("/?source=unlisted")).await;
    assert_eq!(card_slugs(&body), ["gamma"]);
    let (_, _, body) = send(&app, get("/?stars=1000")).await;
    assert_eq!(card_slugs(&body), ["alpha"]);
    let (_, _, body) = send(&app, get("/?stars=10000")).await;
    assert!(card_slugs(&body).is_empty());
    assert!(body.contains("reset all filters"));
    let (_, _, body) = send(&app, get("/?stack=to")).await;
    assert!(card_slugs(&body).is_empty(), "stack filtering uses exact values, not substrings");
    let (_, _, body) = send(&app, get("/?category=unknown")).await;
    assert!(card_slugs(&body).is_empty());
    assert!(body.contains("unknown (unavailable)"));
    assert!(!body.contains("category_recovery"));
    for path in ["/?q=missing&category=tools", "/categories/tools?q=missing"] {
        let (_, _, body) = send(&app, get(path)).await;
        assert!(body.contains("href=\"/categories/tools#projects\""));
        assert!(body.contains("category_recovery"));
    }
}

#[tokio::test]
async fn directory_sorts_override_featured_and_category_cache_cannot_leak() {
    let (state, app, _dir) = app().await;
    browse_catalog(&app).await;
    for (path, expected) in [
        ("/?sort=recommended", vec!["gamma", "alpha", "beta", "delta"]),
        ("/?sort=stars", vec!["alpha", "beta", "delta", "gamma"]),
        ("/?sort=name", vec!["alpha", "beta", "delta", "gamma"]),
        ("/?sort=gems", vec!["delta", "beta", "alpha"]),
        ("/categories/tools", vec!["gamma", "alpha", "beta"]),
        ("/categories/tools?q=rust&sort=gems&category=apps", vec!["beta", "alpha"]),
        ("/categories/tools?sort=stars", vec!["alpha", "beta", "gamma"]),
        ("/categories/tools", vec!["gamma", "alpha", "beta"]),
        ("/?sort=invalid&stars=garbage", vec!["gamma", "delta", "beta", "alpha"]),
    ] {
        let (status, _, body) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(card_slugs(&body), expected, "{path}");
    }
    let mut boundary = sample_project("boundary");
    boundary["stars"] = json!(10000);
    send(&app, admin_json("POST", "/api/admin/projects", boundary)).await;
    let (_, _, body) = send(&app, get("/?sort=gems")).await;
    assert_eq!(card_slugs(&body), ["delta", "beta", "alpha"]);
    send(&app, admin_json("DELETE", "/api/admin/projects/boundary", json!({}))).await;
    let mut projects = db::list_projects(&state.pool, None, None).await.unwrap();
    for p in &mut projects {
        p.created_at = if p.slug == "beta" { "2026-10-08T10:00:00Z" } else { "2026-01-01T00:00:00Z" }.into();
    }
    let browse = builtwithrust::directory::Browse { sort: "newest".into(), ..Default::default() };
    browse.apply(&mut projects);
    assert_eq!(projects.iter().map(|p| p.slug.as_str()).collect::<Vec<_>>(), ["beta", "alpha", "delta", "gamma"]);
    let (status, _, _) = send(&app, get("/categories/missing?sort=stars")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn directory_search_is_literal_and_escaped() {
    let (_state, app, _dir) = app().await;
    browse_catalog(&app).await;
    for path in ["/?q=%25", "/?q=%3Cscript%3E", "/?license=%22%3E%3Cscript%3E"] {
        let (status, _, body) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(card_slugs(&body).is_empty());
        assert!(!body.contains("value=\"\"><script>"));
        assert!(!body.contains("Results for “<script>”"));
    }
}

// A canonical-only chooser must not contaminate filtered HTML or its cached response.
#[tokio::test]
async fn category_workflow_discovery_is_cached_and_isolated_from_filters() {
    let (_state, app, _dir) = app().await;
    for (category, name, slugs, marker, date, distinctive, targets) in [
        (
            "productivity",
            "Productivity",
            ["typst", "inlyne"],
            "document-workflows",
            "2026-10-22",
            "Inlyne is not a full browser",
            vec!["/projects/typst", "/projects/inlyne"],
        ),
        (
            "productivity",
            "Productivity",
            ["presenterm", "other-productivity"],
            "presentation-workflows",
            "2026-11-06",
            "Snippet validation can also run code",
            vec!["/projects/presenterm"],
        ),
        (
            "developer-tools",
            "Developer Tools",
            ["biome", "rspack"],
            "javascript-workflows",
            "2026-10-21",
            "Keep TypeScript type checking explicit",
            vec!["/projects/biome", "/projects/rspack"],
        ),
        (
            "data-and-ai",
            "Data & AI",
            ["polars", "qsv"],
            "data-workflows",
            "2026-10-27T12:06:00Z",
            "qsv’s optional SQL commands use Polars",
            vec!["/projects/qsv", "/projects/polars", "/guides/rust-python-tools", "/guides/qsv-csv-validation"],
        ),
        (
            "design",
            "Design",
            ["graphite", "rnote"],
            "design-handoffs",
            "2026-11-18",
            "check for clipped edges",
            vec!["/projects/graphite", "/projects/rnote"],
        ),
        (
            "infrastructure",
            "Infrastructure",
            ["gping", "trippy"],
            "network-workflows",
            "2026-10-18",
            "not interchangeable tests of application health",
            vec!["/projects/gping", "/projects/trippy"],
        ),
        (
            "infrastructure",
            "Infrastructure",
            ["dufs", "miniserve"],
            "file-sharing-workflows",
            "2026-10-19",
            "miniserve’s WebDAV support is read-only",
            vec!["/projects/dufs", "/projects/miniserve"],
        ),
        (
            "databases-search",
            "Databases & Search",
            ["meilisearch", "surrealdb"],
            "database-workflows",
            "2026-10-17",
            "Both support full-text search",
            vec!["/projects/meilisearch", "/projects/surrealdb"],
        ),
    ] {
        for slug in slugs {
            let mut project = sample_project(slug);
            project["category"] = json!(category);
            project["category_name"] = json!(name);
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
        }
        let path = format!("/categories/{category}");
        let (status, headers, body) = send(&app, get(&path)).await;
        assert_eq!(status, StatusCode::OK);
        if category == "infrastructure" {
            assert!(!body.contains("href=\"/projects/sniffnet\""));
            assert!(!body.contains("href=\"/projects/pingora\""));
        }
        let marker = format!("id=\"{marker}\"");
        assert!(body.contains(&marker));
        assert!(body.contains(distinctive));
        assert_eq!(body.matches("<h1>").count(), 1);
        assert!(body.contains(&format!("rel=\"canonical\" href=\"http://test.local{path}\"")));
        for target in targets {
            assert!(body.contains(&format!("href=\"{target}\"")));
            assert_eq!(send(&app, get(target)).await.0, StatusCode::OK);
        }
        let schemas: Vec<Value> = body
            .split("<script type=\"application/ld+json\">")
            .skip(1)
            .map(|part| serde_json::from_str(part.split("</script>").next().unwrap()).unwrap())
            .collect();
        if marker.contains("file-sharing")
            || marker.contains("javascript")
            || marker.contains("document")
            || marker.contains("presentation")
            || marker.contains("design-handoffs")
        {
            let schema = schemas
                .iter()
                .find(|s| {
                    s["@id"]
                        == format!(
                            "http://test.local{path}#{}",
                            marker.trim_start_matches("id=\"").trim_end_matches('"')
                        )
                })
                .unwrap();
            assert_eq!(schema["dateModified"], date);
            assert_eq!(schema["isPartOf"]["@id"], format!("http://test.local{path}"));
        } else {
            let schema = schemas.iter().find(|s| s["@type"] == "CollectionPage").unwrap();
            assert_eq!(schema["hasPart"]["dateModified"], date);
        }
        let conditional =
            Request::get(&path).header(header::IF_NONE_MATCH, &headers[header::ETAG]).body(Body::empty()).unwrap();
        assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
        for filtered in [
            "/".to_owned(),
            format!("/?category={category}"),
            format!("{path}?q=missing"),
            format!("{path}?sort=name"),
            format!("{path}?license=MIT"),
        ] {
            let (status, _, body) = send(&app, get(&filtered)).await;
            assert_eq!(status, StatusCode::OK);
            assert!(!body.contains(&marker), "{filtered}");
        }
        assert!(send(&app, get(&path)).await.2.contains(&marker));
        if marker.contains("design-handoffs") {
            assert!(body.contains("data-ph-capture-attribute-bwr-surface=\"design_handoffs\""));
            assert!(!body.contains("href=\"/projects/satty\""));
            let mut project = sample_project("rnote");
            project["category"] = json!(category);
            project["published"] = json!(false);
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
            let (_, _, body) = send(&app, get(&path)).await;
            assert!(!body.contains("href=\"/projects/rnote\""));
            assert!(!body.contains(&marker), "a single project is not a chooser");
        }
        if marker.contains("presentation") {
            let mut project = sample_project("presenterm");
            project["category"] = json!(category);
            project["published"] = json!(false);
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project.clone())).await.0, StatusCode::OK);
            assert!(
                !send(&app, get(&path)).await.2.contains(&marker),
                "unpublishing purges presentation recommendations"
            );
            project["published"] = json!(true);
            project["category"] = json!("other-category");
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
            assert!(
                !send(&app, get(&path)).await.2.contains(&marker),
                "a moved project must not remain recommended here"
            );
        }
        if marker.contains("document") {
            for slug in ["typst", "inlyne"] {
                let mut project = sample_project(slug);
                project["category"] = json!(category);
                project["published"] = json!(false);
                assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
                let (_, _, body) = send(&app, get(&path)).await;
                assert!(!body.contains(&format!("href=\"/projects/{slug}\"")), "unpublish purges recommendations");
            }
            assert!(
                !send(&app, get(&path)).await.2.contains(&marker),
                "hide the chooser when neither project is published"
            );
        }
        if marker.contains("javascript") {
            assert!(!body.contains("href=\"/projects/turbopack\""), "never recommend an absent listing");
            let mut project = sample_project("biome");
            project["category"] = json!(category);
            project["published"] = json!(false);
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
            let (_, _, body) = send(&app, get(&path)).await;
            assert!(!body.contains("href=\"/projects/biome\""), "unpublishing purges cached recommendations");
            assert!(body.contains("href=\"/projects/rspack\""));
        }
        if marker.contains("file-sharing") {
            let mut project = sample_project("dufs");
            project["category"] = json!(category);
            project["published"] = json!(false);
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
            let (_, _, body) = send(&app, get(&path)).await;
            assert!(!body.contains("href=\"/projects/dufs\""));
            assert!(body.contains("href=\"/projects/miniserve\""));
        }
        if category == "infrastructure" && marker.contains("network") {
            // A catalog unpublish must purge both the card grid and cached task recommendations.
            let mut project = sample_project("gping");
            project["category"] = json!(category);
            project["published"] = json!(false);
            assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
            let (_, _, body) = send(&app, get(&path)).await;
            assert!(!body.contains("href=\"/projects/gping\""));
            assert!(body.contains("href=\"/projects/trippy\""));
        }
    }
}

#[tokio::test]
async fn developer_guide_is_cached_and_does_not_leak_into_filtered_views() {
    let (_state, app, _dir) = app().await;
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project("guide-test"))).await;
    assert_eq!(status, StatusCode::OK);
    let path = "/categories/developer-tools";
    let (_, _, body) = send(&app, get(path)).await;
    assert!(body.contains("id=\"choose-by-task\""));
    assert!(!body.contains("id=\"git-workflows\""));
    // Catalog changes must invalidate the cached hub and expose only eligible listings.
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project("gitui"))).await;
    assert_eq!(status, StatusCode::OK);
    let (_, headers, body) = send(&app, get(path)).await;
    assert!(body.contains("id=\"git-workflows\""));
    assert!(body.contains("href=\"/projects/gitui\""));
    assert!(body.contains("uv manages Python projects"));
    // Visitors see the catalog first; guide links sit below the project grid.
    let grid = body.find("class=\"grid\"").unwrap();
    let guides = body.find("class=\"category-guides\"").unwrap();
    assert!(grid < guides, "category guides must render below the project grid");
    assert!(grid < body.find("id=\"git-workflows\"").unwrap());
    assert_eq!(body.matches("<h1>").count(), 1);
    let schema: Value = body
        .split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|part| serde_json::from_str::<Value>(part.split("</script>").next().unwrap()).unwrap())
        .find(|value| value["@type"] == "CollectionPage")
        .unwrap();
    assert_eq!(schema["@type"], "CollectionPage");
    assert_eq!(schema["url"], "http://test.local/categories/developer-tools");
    assert_eq!(schema["hasPart"]["dateModified"], "2026-10-12");
    assert!(body.contains("aria-label=\"Developer workflow guides\""));
    for guide in ["/guides/rust-python-tools", "/guides/rust-terminal-tools"] {
        assert!(body.contains(&format!("href=\"{guide}\"")));
        assert_eq!(send(&app, get(guide)).await.0, StatusCode::OK);
    }
    let etag = headers.get(header::ETAG).unwrap();
    let conditional = Request::get(path).header(header::IF_NONE_MATCH, etag).body(Body::empty()).unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    for filtered in [
        "/",
        "/?category=developer-tools",
        "/categories/developer-tools?q=missing",
        "/categories/developer-tools?sort=name",
    ] {
        let (status, _, body) = send(&app, get(filtered)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!body.contains("id=\"choose-by-task\""), "{filtered}");
        assert!(!body.contains("id=\"git-workflows\""), "{filtered}");
        assert!(!body.contains("aria-label=\"Developer workflow guides\""), "{filtered}");
    }
    let (status, _, body) = send(&app, get(path)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("id=\"choose-by-task\""));
    let unpublished = serde_json::json!({"published": false});
    let mut project = sample_project("gitui");
    project.as_object_mut().unwrap().extend(unpublished.as_object().unwrap().clone());
    assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    assert!(!send(&app, get(path)).await.2.contains("id=\"git-workflows\""));
}

#[tokio::test]
async fn python_guide_is_discoverable_canonical_and_cached() {
    let (state, app, _dir) = app().await;
    for slug in ["uv", "ruff", "polars", "unrelated-tool"] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let path = "/guides/rust-python-tools";
    let (status, headers, body) = send(&app, get(path)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.matches("<h1>").count(), 1);
    assert!(body.contains("<h1>Rust-powered Python tools: uv, Ruff and Polars</h1>"));
    // SVG shapes must close explicitly or later labels become invisible children.
    assert_eq!(body.matches("</rect>").count(), 3);
    assert!(body.contains("rel=\"canonical\" href=\"http://test.local/guides/rust-python-tools\""));
    assert!(state.cache.get(path).is_some());
    let etag = headers.get(header::ETAG).unwrap();
    let conditional = Request::get(path).header(header::IF_NONE_MATCH, etag).body(Body::empty()).unwrap();
    let (status, _, body) = send(&app, conditional).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    assert!(
        sitemap
            .contains("<url><loc>http://test.local/guides/rust-python-tools</loc><lastmod>2026-10-10</lastmod></url>")
    );
    for inbound in ["/guides", "/categories/developer-tools", "/projects/uv", "/projects/ruff", "/projects/polars"] {
        let (status, _, body) = send(&app, get(inbound)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("href=\"/guides/rust-python-tools\""), "{inbound}");
        if inbound == "/projects/uv" {
            let reading = body.split_once("class=\"project-reading\"").unwrap().1.split("</section>").next().unwrap();
            assert!(reading.contains("href=\"/guides/uv-lock-check-vs-sync\""));
            assert!(reading.contains("href=\"/guides/rust-python-tools\""));
            assert!(!body.contains("rust-meter"));
        }
    }
    for unrelated in ["/?q=uv", "/categories/developer-tools?sort=name", "/projects/unrelated-tool"] {
        let (status, _, body) = send(&app, get(unrelated)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!body.contains("href=\"/guides/rust-python-tools\""), "{unrelated}");
    }
}

#[tokio::test]
async fn terminal_guide_is_discoverable_canonical_and_cached() {
    let (state, app, _dir) = app().await;
    for slug in ["alacritty", "nushell", "atuin", "yazi", "unrelated-tool"] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let path = "/guides/rust-terminal-tools";
    let (status, headers, body) = send(&app, get(path)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.matches("<h1>").count(), 1);
    assert!(body.contains("<article class=\"terminal-guide python-guide page\">"));
    assert!(body.contains("rel=\"canonical\" href=\"http://test.local/guides/rust-terminal-tools\""));
    assert!(body.contains("property=\"og:type\" content=\"article\""));
    assert!(state.cache.get(path).is_some());
    let etag = headers.get(header::ETAG).unwrap();
    let conditional = Request::get(path).header(header::IF_NONE_MATCH, etag).body(Body::empty()).unwrap();
    let (status, _, body) = send(&app, conditional).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    assert!(
        sitemap.contains(
            "<url><loc>http://test.local/guides/rust-terminal-tools</loc><lastmod>2026-11-30</lastmod></url>"
        )
    );
    for inbound in [
        "/guides",
        "/categories/developer-tools",
        "/projects/alacritty",
        "/projects/nushell",
        "/projects/atuin",
        "/projects/yazi",
    ] {
        let (status, _, body) = send(&app, get(inbound)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("href=\"/guides/rust-terminal-tools\""), "{inbound}");
    }
    for unrelated in [
        "/?q=alacritty",
        "/?sort=name",
        "/?verified=1",
        "/?category=developer-tools",
        "/categories/developer-tools?sort=name",
        "/projects/unrelated-tool",
    ] {
        let (status, _, body) = send(&app, get(unrelated)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!body.contains("href=\"/guides/rust-terminal-tools\""), "{unrelated}");
    }
}

#[tokio::test]
async fn standalone_guides_are_discoverable_canonical_and_cached_without_filter_leaks() {
    let (state, app, _dir) = app().await;
    for slug in [
        "zed",
        "lapce",
        "hurl",
        "difftastic",
        "gitui",
        "rustic",
        "polars",
        "dufs",
        "miniserve",
        "pueue",
        "fd",
        "uv",
        "fclones",
        "vaultwarden",
        "rustypaste",
        "wastebin",
        "atuin",
        "rustical",
        "sqlpage",
        "garage",
        "kanidm",
        "meilisearch",
        "tuwunel",
        "rustpad",
        "tauri",
        "egui",
        "leptos",
        "unrelated-tool",
    ] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    for (path, headline, published, projects) in [
        ("/guides/rust-frontend-frameworks", builtwithrust::views::frontend_guide::TITLE, "2027-01-01", vec!["leptos"]),
        ("/guides/rust-gui-frameworks", builtwithrust::views::gui_guide::TITLE, "2026-12-31", vec!["tauri", "egui"]),
        ("/guides/apps-rewritten-in-rust", builtwithrust::views::rewrites_guide::TITLE, "2026-12-29", vec!["lapce"]),
        (
            "/guides/rust-apps-for-windows",
            builtwithrust::views::windows_guide::TITLE,
            "2026-12-28",
            vec!["zed", "lapce"],
        ),
        (
            "/guides/self-hosted-rust-apps",
            builtwithrust::views::self_hosted_guide::TITLE,
            "2026-12-22",
            builtwithrust::views::self_hosted_guide::APPS.to_vec(),
        ),
        (
            "/guides/vaultwarden-backup-restore",
            "Vaultwarden backup and restore: what to copy",
            "2026-12-15",
            vec!["vaultwarden"],
        ),
        (
            "/guides/fclones-duplicate-cleanup",
            "fclones: control which duplicate survives",
            "2026-12-08",
            vec!["fclones"],
        ),
        ("/guides/uv-lock-check-vs-sync", "uv lock --check vs uv sync: what each proves", "2026-12-01", vec!["uv"]),
        ("/guides/ripgrep-hidden-ignored-files", "ripgrep: search hidden and ignored files", "2026-11-24", vec!["fd"]),
        ("/guides/pueue-task-queue", "Pueue task queue: verify success", "2026-11-17", vec!["pueue"]),
        ("/guides/dufs-vs-miniserve", "Dufs vs miniserve: who can write?", "2026-11-03", vec!["dufs", "miniserve"]),
        ("/guides/polars-csv-schema-inference", "Polars CSV schema: preserve IDs", "2026-11-01", vec!["polars"]),
        ("/guides/rustic-backup-restore", "Rustic backup restore: verify the files", "2026-10-28", vec!["rustic"]),
        ("/guides/zed-vs-lapce", "Zed vs Lapce: choose by workflow", "2026-10-13", vec!["zed", "lapce"]),
        ("/guides/hurl-http-tests", "Hurl HTTP tests: catch a false green", "2026-10-25", vec!["hurl"]),
        (
            "/guides/difftastic-vs-git-diff",
            "Difftastic vs git diff: keep both views",
            "2026-10-26T21:38:00Z",
            vec!["difftastic", "gitui"],
        ),
    ] {
        let canonical = format!("http://test.local{path}");
        let (status, headers, body) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.matches("<h1>").count(), 1);
        assert!(body.contains(&format!("<h1>{headline}</h1>")));
        assert!(body.contains(&format!("<title>{headline} — Built with Rust</title>")));
        assert!(body.contains(&format!("rel=\"canonical\" href=\"{canonical}\"")));
        assert!(body.contains("property=\"og:type\" content=\"article\""));
        assert!(!body.contains("noindex"));
        if path == "/guides/zed-vs-lapce" {
            let image_path = state.asset_url("editor-choice.png");
            assert!(body.contains(&format!("property=\"og:image\" content=\"http://test.local{image_path}\"")));
            let (image_status, image_headers, _) = send(&app, get(&image_path)).await;
            assert_eq!(image_status, StatusCode::OK);
            assert_eq!(image_headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
        }
        let start =
            body.find("<script type=\"application/ld+json\">").unwrap() + "<script type=\"application/ld+json\">".len();
        let end = body[start..].find("</script>").unwrap() + start;
        let schema: Value = serde_json::from_str(&body[start..end]).unwrap();
        let article = schema["@graph"].as_array().unwrap().iter().find(|node| node["@type"] == "Article").unwrap();
        assert_eq!(article["url"], canonical);
        assert_eq!(article["headline"], headline);
        assert_eq!(article["datePublished"], published);
        assert_eq!(article["dateModified"], published);
        for slug in &projects {
            assert!(body.contains(&format!("href=\"/projects/{slug}\"")));
            assert_eq!(send(&app, get(&format!("/projects/{slug}"))).await.0, StatusCode::OK);
        }
        assert!(state.cache.get(path).is_some());
        let etag = headers.get(header::ETAG).unwrap();
        let conditional = Request::get(path).header(header::IF_NONE_MATCH, etag).body(Body::empty()).unwrap();
        let (status, _, body) = send(&app, conditional).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED);
        assert!(body.is_empty());
        let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
        assert!(sitemap.contains(&format!("<url><loc>{canonical}</loc><lastmod>{published}</lastmod></url>")));
        assert!(sitemap.contains("<url><loc>http://test.local/</loc></url>"));
        let mut inbound = vec!["/guides".to_string()];
        inbound.extend(projects.iter().map(|slug| format!("/projects/{slug}")));
        for inbound in inbound {
            let (status, _, body) = send(&app, get(&inbound)).await;
            assert_eq!(status, StatusCode::OK);
            assert!(body.contains(&format!("href=\"{path}\"")), "{inbound}");
        }
        for unrelated in [
            "/?q=zed",
            "/?sort=name",
            "/?verified=1",
            "/?category=developer-tools",
            "/categories/developer-tools",
            "/categories/developer-tools?sort=name",
            "/projects/unrelated-tool",
        ] {
            let (status, _, body) = send(&app, get(unrelated)).await;
            assert_eq!(status, StatusCode::OK);
            // The canonical category intentionally introduces the HTTP and syntax-review exercises;
            // filtered views and unrelated guides must still stay isolated.
            let category_entry = unrelated == "/categories/developer-tools"
                && matches!(path, "/guides/hurl-http-tests" | "/guides/difftastic-vs-git-diff");
            assert_eq!(body.contains(&format!("href=\"{path}\"")), category_entry, "{unrelated}");
        }
        // The homepage promotes these task exercises and retains the editorial index.
        let homepage = send(&app, get("/")).await.2;
        assert_eq!(
            homepage.contains(&format!("href=\"{path}\"")),
            matches!(
                path,
                "/guides/rustic-backup-restore"
                    | "/guides/self-hosted-rust-apps"
                    | "/guides/vaultwarden-backup-restore"
                    | "/guides/polars-csv-schema-inference"
                    | "/guides/dufs-vs-miniserve"
                    | "/guides/pueue-task-queue"
                    | "/guides/ripgrep-hidden-ignored-files"
            )
        );
        assert!(homepage.contains("href=\"/guides\""));
    }
    // The Windows guide's title and copy state counts; keep them in step with its tables.
    let windows = send(&app, get("/guides/rust-apps-for-windows")).await.2;
    assert_eq!(windows.matches("data-ph-capture-attribute-bwr-surface=\"windows_guide\"").count(), 30 + 4);
    assert!(windows.contains("14 are signed by a named publisher, 22 can be installed with winget, and 15 also have"));
    assert_eq!(windows.matches("Not in winget</span>").count(), 8);
    // The Spanish page declares its language, and its counts match its lists.
    let path = "/es/aplicaciones-hechas-en-rust";
    let (status, _, spanish) = send(&app, get(path)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(spanish.contains("<html lang=\"es\">"));
    assert!(spanish.contains("<header class=\"site-header\" lang=\"en\">"));
    assert!(spanish.contains("<footer class=\"site-footer\" lang=\"en\">"));
    assert!(spanish.contains(&format!("rel=\"canonical\" href=\"http://test.local{path}\"")));
    assert!(
        spanish.contains("Estas 38 aplicaciones")
            && spanish.contains("en 34 la interfaz")
            && spanish.contains("en 4 verás")
    );
    assert_eq!(spanish.matches("<th scope=\"row\">").count(), 20);
    assert!(state.cache.get(path).is_some());
    for inbound in ["/guides", "/guides/rust-apps-for-windows"] {
        let body = send(&app, get(inbound)).await.2;
        assert!(body.contains(&format!("href=\"{path}\"")), "{inbound}");
        assert!(body.contains("<html lang=\"en\">") && body.contains("<header class=\"site-header\">"));
    }
    assert!(send(&app, get("/sitemap.xml")).await.2.contains(&format!("<loc>http://test.local{path}</loc>")));
    // Every screenshot in the GUI framework guide is embedded, and its results cover all six frameworks.
    let gui = send(&app, get("/guides/rust-gui-frameworks")).await.2;
    assert_eq!(gui.matches("<th scope=\"row\">").count(), 6 * 3);
    for id in ["tauri", "dioxus", "egui", "iced", "slint", "gpui"] {
        let image = state.asset_url(&format!("guides/gui/{id}.png"));
        assert!(gui.contains(&format!("src=\"{image}\"")), "{id}");
        assert_eq!(send(&app, get(&image)).await.0, StatusCode::OK, "{id}");
    }
    // The rewrites guide's title promises 42 projects; keep its tables and counts in step.
    let rewrites = send(&app, get("/guides/apps-rewritten-in-rust")).await.2;
    assert_eq!(rewrites.matches("<th scope=\"row\">").count(), 10 + 22 + 4);
    assert!(
        rewrites.contains("At least 26 of them began in another language")
            && rewrites.contains("Python (9) or Go (8).")
    );
    // The editorial list must be a real, independently cached route, not a catalog filter.
    let (status, headers, body) = send(&app, get("/guides")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("rel=\"canonical\" href=\"http://test.local/guides\""));
    assert!(body.contains("\"@type\":\"CollectionPage\""));
    assert!(body.contains("\"dateModified\":\"2027-01-01\""));
    assert_eq!(body.matches("<h1>").count(), 1);
    assert!(state.cache.get("/guides").is_some());
    let conditional =
        Request::get("/guides").header(header::IF_NONE_MATCH, &headers[header::ETAG]).body(Body::empty()).unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
}

#[tokio::test]
async fn directory_pagination_keeps_filters_and_never_loses_or_repeats_projects() {
    let (state, app, _dir) = app().await;
    let projects: Vec<_> = (0..31)
        .map(|i| {
            json!({
                "slug": format!("tool-{i:02}"), "name": format!("Tool {i:02}"),
                "tagline": "Rust pagination fixture", "website_url": "https://example.com",
                "category": "tools", "stack": ["tokio"], "license": "MIT & Apache",
                "verified": true, "published": true, "stars": 1200,
                "repo_url": "https://github.com/example/tool"
            })
        })
        .collect();
    assert_eq!(send(&app, admin_json("POST", "/api/admin/projects/bulk", json!(projects))).await.0, StatusCode::OK);
    let (_, _, homepage) = send(&app, get("/")).await;
    assert_eq!(card_slugs(&homepage).len(), 15);
    assert!(homepage.contains("aria-current=\"page\">1"));
    assert!(!homepage.contains("class=\"task-guide\""));
    let (_, _, category) = send(&app, get("/categories/tools")).await;
    assert!(category.contains("rel=\"next\" href=\"/categories/tools?page=2#projects\""));
    let (_, _, page_two) = send(&app, get("/categories/tools?page=2")).await;
    assert!(page_two.contains("rel=\"prev\" href=\"/categories/tools#projects\""));
    assert!(page_two.contains("rel=\"canonical\" href=\"http://test.local/categories/tools?page=2\""));
    let first = card_slugs(&category);
    let second = card_slugs(&page_two);
    assert_eq!((first.len(), second.len()), (15, 15));
    assert!(second.iter().all(|slug| !first.contains(slug)));
    let (_, _, filtered) = send(&app, get("/categories/tools?sort=name&stack=tokio")).await;
    assert!(filtered.contains("/categories/tools?stack=tokio&amp;sort=name&amp;page=2#projects"));
    let cache_size = state.cache.len();
    let filters =
        "q=Rust&category=tools&stack=tokio&license=MIT+%26+Apache&source=available&verified=1&stars=1000&sort=name";
    let mut seen = Vec::new();
    for (page, count) in [(1, 15), (2, 15), (3, 1)] {
        let (status, _, body) = send(&app, get(&format!("/?{filters}&page={page}"))).await;
        assert_eq!(status, StatusCode::OK);
        let slugs = card_slugs(&body);
        assert_eq!(slugs.len(), count);
        seen.extend(slugs.into_iter().map(str::to_owned));
        if page < 3 {
            assert!(
                body.contains(&format!("{}&amp;page={}#projects", filters.replace('&', "&amp;"), page + 1)),
                "filter state must survive Next"
            );
        }
    }
    assert_eq!(seen, (0..31).map(|i| format!("tool-{i:02}")).collect::<Vec<_>>());
    for page in ["0", "-1", "garbage", "999999999999999999999999999999999999"] {
        let (status, _, body) = send(&app, get(&format!("/?sort=name&page={page}"))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(card_slugs(&body).first(), Some(&"tool-00"));
    }
    let (_, _, last) = send(&app, get("/?sort=name&page=99999")).await;
    assert_eq!(card_slugs(&last), ["tool-30"]);
    assert!(last.contains("aria-disabled=\"true\">Next"));
    let (_, _, empty) = send(&app, get("/?q=missing&page=2")).await;
    assert!(card_slugs(&empty).is_empty());
    assert!(!empty.contains("aria-label=\"Project pages\""));
    let (_, _, second) = send(&app, get("/?page=2")).await;
    assert!(second.contains("rel=\"canonical\" href=\"http://test.local/?page=2\""));
    assert_eq!(state.cache.len(), cache_size, "page query variants must not grow the default cache");
    assert_eq!(card_slugs(&send(&app, get("/")).await.2).len(), 15);
}

#[tokio::test]
async fn niri_checkpoint_is_scoped_cached_and_discoverable() {
    let (_state, app, _dir) = app().await;
    for slug in ["niri", "rustdesk", "unrelated"] {
        let mut project = sample_project(slug);
        project["category"] = json!("productivity");
        send(&app, admin_json("POST", "/api/admin/projects", project)).await;
    }
    let (status, headers, body) = send(&app, get("/projects/niri")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("id=\"niri-compatibility\""));
    assert!(body.contains("not a performed hardware"));
    assert!(body.contains("689c1e914a5af782a476e433b79c15554bf5a312/docs/wiki/Xwayland.md"));
    assert_eq!(body.matches("<h1").count(), 1);
    assert!(body.contains("href=\"http://test.local/projects/niri\""));
    let conditional = Request::get("/projects/niri")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    let (_, _, category) = send(&app, get("/categories/productivity")).await;
    assert!(category.contains("id=\"desktop-workflows\""));
    assert!(category.contains("href=\"/projects/niri#niri-compatibility\""));
    let (_, _, rustdesk) = send(&app, get("/projects/rustdesk")).await;
    assert!(rustdesk.contains("does not establish RustDesk compatibility"));
    assert!(rustdesk.contains("href=\"/projects/niri#niri-compatibility\""));
    for path in ["/projects/unrelated", "/categories/productivity?q=niri", "/categories/productivity?sort=name"] {
        let (_, _, isolated) = send(&app, get(path)).await;
        assert!(!isolated.contains("id=\"desktop-workflows\""));
        assert!(!isolated.contains("id=\"niri-compatibility\""));
    }
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    for slug in ["niri", "rustdesk"] {
        let marker = format!("/projects/{slug}</loc><lastmod>");
        let modified = sitemap.split(&marker).nth(1).unwrap().split('<').next().unwrap();
        assert!(modified >= "2026-11-16T00:00:00Z");
    }
    send(&app, admin_json("DELETE", "/api/admin/projects/niri", json!({}))).await;
    let (_, _, category) = send(&app, get("/categories/productivity")).await;
    assert!(!category.contains("id=\"desktop-workflows\""));
}

#[tokio::test]
async fn infrastructure_process_filter_link_requires_a_published_bottom_listing() {
    let (_, app, _dir) = app().await;
    let category = "/categories/infrastructure";
    let link = "href=\"/projects/bottom#bottom-process-filter\"";
    for slug in ["gping", "bottom"] {
        let mut project = sample_project(slug);
        project["category"] = json!("infrastructure");
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    assert!(send(&app, get(category)).await.2.contains(link));
    assert!(!send(&app, get("/categories/infrastructure?sort=name")).await.2.contains(link));
    assert!(send(&app, get("/projects/bottom")).await.2.contains("id=\"bottom-process-filter\""));

    let mut bottom = sample_project("bottom");
    bottom["category"] = json!("infrastructure");
    bottom["published"] = json!(false);
    assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", bottom)).await.0, StatusCode::OK);
    assert!(!send(&app, get(category)).await.2.contains(link));
    assert_eq!(send(&app, get("/projects/bottom")).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn regreet_setup_context_is_scoped_cached_and_dated_in_sitemap() {
    let (_state, app, _dir) = app().await;
    let mut regreet = sample_project("regreet");
    regreet["name"] = json!("ReGreet");
    regreet["category"] = json!("productivity");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", regreet)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/regreet")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>ReGreet: Linux login greeter for greetd"));
    assert!(body.contains("Rust GTK4 login greeter for greetd under Wayland"));
    assert!(body.contains("id=\"regreet-setup\""));
    assert!(body.contains("regreet --demo"));
    assert!(body.contains("dbus-run-session cage -s -mlast -d -- regreet"));
    assert!(body.contains("href=\"/projects/niri#niri-compatibility\""));
    assert!(body.contains("ReGreet/blob/290e6f8d65b7034c5b63bc950a20bcf8277ebe5f/README.md"));
    assert!(body.contains("href=\"http://test.local/projects/regreet\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/regreet")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("regreet-setup"));
    assert!(!body.contains("login greeter for greetd"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/regreet</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-07T00:00:00Z");
}

#[tokio::test]
async fn shadowsocks_listing_separates_releases_and_scopes_loopback_check() {
    let (_state, app, _dir) = app().await;
    let mut ss = sample_project("shadowsocks-rust");
    ss["name"] = json!("shadowsocks-rust");
    ss["category"] = json!("infrastructure");
    ss["website_url"] = json!("https://github.com/shadowsocks/shadowsocks-rust");
    ss["repo_url"] = json!("https://github.com/shadowsocks/shadowsocks-rust");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", ss)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/shadowsocks-rust")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>shadowsocks-rust: sslocal, ssserver &amp; binaries"));
    assert!(body.contains("releases/latest?ref=builtwithrust.com"));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"release_visit\""));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"repository_visit\""));
    assert!(!body.contains("data-ph-capture-attribute-bwr-action=\"website_visit\""));
    assert!(body.contains("id=\"shadowsocks-loopback\""));
    assert!(body.contains("ssservice genkey -m 2022-blake3-aes-256-gcm"));
    assert!(body.contains("expecting 32 bytes, but found 16 bytes"));
    assert!(body.contains("shadowsocks-rust/blob/5ba1f03a5fc2b5a3d9923322896c0fba3278ff74/README.md"));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/shadowsocks-rust")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("shadowsocks-loopback"));
    assert!(!body.contains("release_visit"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified =
        sitemap.split("/projects/shadowsocks-rust</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-08T00:00:00Z");
}

#[tokio::test]
async fn tauri_listing_explains_rust_scope_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut tauri = sample_project("tauri");
    tauri["name"] = json!("Tauri");
    tauri["category"] = json!("frameworks");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", tauri)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/tauri")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Tauri: Rust desktop &amp; mobile app framework"));
    assert!(body.contains("id=\"tauri-rust\""));
    assert!(body.contains("Is Tauri written in Rust?"));
    assert!(body.contains("tauri::generate_handler![greet]"));
    assert!(body.contains("href=\"/projects/en-croissant\""));
    assert!(body.contains("href=\"/?stack=tauri\""));
    assert!(body.contains("https://v2.tauri.app/reference/webview-versions/"));
    assert!(body.contains("tauri-context"));
    assert!(include_str!("../assets/style.css").contains(".tauri-context pre code"));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"website_visit\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/tauri")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("tauri-rust"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/tauri</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-09T00:00:00Z");
}

#[tokio::test]
async fn zed_listing_explains_rust_scope_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut zed = sample_project("zed");
    zed["name"] = json!("Zed");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", zed)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/zed")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Zed: the Rust code editor &amp; its GPUI framework"));
    assert!(body.contains("id=\"zed-rust\""));
    assert!(body.contains("Is Zed written in Rust?"));
    assert!(body.contains("rustup which rust-analyzer"));
    assert!(body.contains("rustup component add rust-analyzer"));
    assert!(body.contains("href=\"/?stack=wgpu\""));
    assert!(body.contains("https://github.com/zed-industries/gpui"));
    assert!(body.contains("href=\"/guides/zed-vs-lapce\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/zed")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("zed-rust"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/zed</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-10T00:00:00Z");
}

#[tokio::test]
async fn feeds_and_job_visibility_window() {
    let (state, app, _dir) = app().await;
    let mut job = sample_job("acme-window");
    job["contact_email"] = json!("hiring@example.org");
    job["logo_url"] = json!("https://example.org/logo.png");
    let (status, _, body) = send(&app, admin_json("POST", "/api/admin/jobs", job)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("hiring@example.org"));
    for path in ["/jobs", "/jobs/acme-window", "/feeds/jobs.xml", "/sitemap.xml"] {
        let (_, _, body) = send(&app, get(path)).await;
        assert!(body.contains("/jobs/acme-window"), "{path}");
        assert!(!body.contains("hiring@example.org"));
    }
    for path in ["/feeds/projects.xml", "/feeds/guides.xml", "/feeds/jobs.xml"] {
        let (status, headers, body) = send(&app, get(path)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers[header::CONTENT_TYPE].to_str().unwrap().starts_with("application/rss+xml"));
        assert!(body.contains("<channel>"));
    }
    sqlx::query("UPDATE jobs SET created_at='2000-01-01T00:00:00Z'").execute(&state.pool).await.unwrap();
    state.cache.purge();
    for path in ["/jobs", "/feeds/jobs.xml", "/sitemap.xml"] {
        assert!(!send(&app, get(path)).await.2.contains("/jobs/acme-window"));
    }
    assert_eq!(send(&app, get("/jobs/acme-window")).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn jobs_search_public_fields_and_combine_facets() {
    let (_, app, _dir) = app().await;
    let mut j = sample_job("filtered");
    j["employment_type"] = json!("contract");
    j["eligible_region"] = json!("DACH");
    j["visa_sponsorship"] = json!("available");
    j["contact_email"] = json!("secret@private.invalid");
    assert_eq!(send(&app, admin_json("POST", "/api/admin/jobs", j)).await.0, StatusCode::OK);
    let list =
        send(&app, get("/jobs?q=DACH+ship+tokio&employment_type=contract&workplace=hybrid&sort=company")).await.2;
    assert!(list.contains("/jobs/filtered"));
    assert!(!list.contains("Build the core.") && !list.contains("Posted <time"));
    for path in ["/jobs?q=private.invalid", "/jobs?employment_type=internship", "/jobs?workplace=remote"] {
        assert!(!send(&app, get(path)).await.2.contains("/jobs/filtered"));
    }
}

#[tokio::test]
async fn jobs_sort_is_independent_of_featured_status() {
    let (_, app, _dir) = app().await;
    for (slug, company, posted, featured) in [
        ("alpha", "Acme", "2025-01-01T00:00:00Z", false),
        ("beta", "Beta", "2024-01-01T00:00:00Z", true),
        ("gamma", "Gamma", "2026-01-01T00:00:00Z", false),
    ] {
        let mut j = sample_job(slug);
        j["company"] = json!(company);
        j["posted_at"] = json!(posted);
        j["featured"] = json!(featured);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/jobs", j)).await.0, StatusCode::OK);
    }
    for (path, slugs) in [
        ("/jobs", ["beta", "gamma", "alpha"]),
        ("/jobs?sort=newest", ["gamma", "alpha", "beta"]),
        ("/jobs?sort=company", ["alpha", "beta", "gamma"]),
    ] {
        let body = send(&app, get(path)).await.2;
        let offsets = slugs.map(|s| body.find(&format!("href=\"/jobs/{s}\"")).unwrap());
        assert!(offsets[0] < offsets[1] && offsets[1] < offsets[2], "{path}");
    }
}

#[tokio::test]
async fn paid_job_gets_one_week_even_across_the_age_cutoff() {
    let (state, router, _dir) = app().await;
    for slug in ["paid", "ordinary"] {
        let payload = json!({"title":"Engineer","slug":slug,"company":"Acme","url":"https://example.org/job"});
        let (status, _, _) = send(&router, admin_json("POST", "/api/admin/jobs", payload)).await;
        assert!(status.is_success());
    }
    let job = db::job_by_slug(&state.pool, "paid").await.unwrap().unwrap();
    db::register_job_checkout(&state.pool, "cs_job", job.id).await.unwrap();
    assert!(db::fulfill_job_checkout(&state.pool, "cs_job").await.unwrap());
    assert!(!db::fulfill_job_checkout(&state.pool, "cs_job").await.unwrap());
    sqlx::query("UPDATE jobs SET created_at='2000-01-01T00:00:00Z' WHERE slug='paid'")
        .execute(&state.pool)
        .await
        .unwrap();
    let rows = db::list_jobs(&state.pool).await.unwrap();
    assert_eq!(rows[0].slug, "paid");
    assert!(rows[0].is_live());
    assert_eq!(rows[0].featured, 1);
    assert_eq!(rows[0].paid_until.as_deref().unwrap()[..10], db::now_plus_days(7)[..10]);
    sqlx::query("UPDATE jobs SET paid_until='2001-01-01T00:00:00Z'").execute(&state.pool).await.unwrap();
    assert_eq!(db::list_jobs(&state.pool).await.unwrap().len(), 1);
    assert!(!db::job_by_slug(&state.pool, "paid").await.unwrap().unwrap().is_live());
}

#[tokio::test]
async fn winit_listing_has_compiled_example_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut winit = sample_project("winit");
    winit["name"] = json!("Winit");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", winit)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/winit")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Winit Rust crate: 0.30 example &amp; 0.31 beta"));
    assert!(body.contains("id=\"winit-rust\""));
    assert!(body.contains("impl ApplicationHandler for App"));
    assert!(body.contains("fn can_create_surfaces(&amp;mut self, event_loop: &amp;dyn ActiveEventLoop)"));
    assert!(body.contains("run_app(Box::new(App::default()))"));
    assert!(body.contains("neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set."));
    assert!(body.contains("href=\"/?stack=winit\""));
    assert!(body.contains("href=\"/projects/alacritty\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/winit")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("winit-rust"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/winit</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-11T00:00:00Z");
}

#[tokio::test]
async fn rustup_listing_explains_files_and_toolchain_order_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut rustup = sample_project("rustup");
    rustup["name"] = json!("rustup");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", rustup)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/rustup")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>rustup, the Rust toolchain installer: ~/.rustup &amp; overrides"));
    assert!(body.contains("id=\"rustup-explained\""));
    assert!(body.contains("(directory override for '~/app')"));
    assert!(body.contains("(overridden by environment variable RUSTUP_TOOLCHAIN)"));
    assert!(body.contains("RUSTUP_AUTO_INSTALL=0 cargo --version"));
    assert!(body.contains("rustup self uninstall"));
    assert!(body.contains("href=\"/projects/zed\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/rustup")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("rustup-explained"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/rustup</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-12T00:00:00Z");
}

#[tokio::test]
async fn remote_job_schema_requires_explicit_countries() {
    let (_, app, _dir) = app().await;
    for (location, region, expected) in [
        ("United States (remote)", None, Some("United States")),
        ("Remote", Some("Remote, United Kingdom"), Some("United Kingdom")),
        ("Remote", Some("Canada"), Some("Canada")),
        ("United States", Some("Worldwide (Berlin time zone overlap preferred)"), None),
        ("Remote (US/EU time zones preferred)", None, None),
        ("Remote", None, None),
    ] {
        let mut job = sample_job("remote-role");
        job["workplace"] = json!("remote");
        job["location"] = json!(location);
        job["eligible_region"] = json!(region);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/jobs", job)).await.0, StatusCode::OK);
        let (status, _, html) = send(&app, get("/jobs/remote-role")).await;
        assert_eq!(status, StatusCode::OK);
        if let Some(region) = region {
            assert!(html.contains(region));
        }
        let posting = html
            .split("<script type=\"application/ld+json\">")
            .skip(1)
            .map(|part| serde_json::from_str::<Value>(part.split_once("</script>").unwrap().0).unwrap())
            .find(|schema| schema["@type"] == "JobPosting");
        if let Some(country) = expected {
            let posting = posting.unwrap();
            assert_eq!(posting["jobLocationType"], "TELECOMMUTE");
            assert_eq!(posting["applicantLocationRequirements"], json!({"@type":"Country", "name":country}));
        } else {
            assert!(posting.is_none());
        }
    }
}

#[tokio::test]
async fn neothesia_listing_has_downloads_and_tested_video_export_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut neothesia = sample_project("neothesia");
    neothesia["name"] = json!("Neothesia");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", neothesia)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/neothesia")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Neothesia: free MIDI piano visualizer, downloads &amp; MP4 export"));
    assert!(body.contains("id=\"neothesia-downloads\""));
    assert!(body.contains("id=\"neothesia-video\""));
    assert!(body.contains("neothesia-cli song.mid song.mp4 --soundfont default.sf2"));
    assert!(body.contains("libavutil.so.58"));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"release_visit\""));
    assert!(body.contains("href=\"/projects/winit\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/neothesia")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("neothesia-downloads"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/neothesia</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-13T00:00:00Z");
}

#[tokio::test]
async fn typst_listing_explains_rust_scope_and_tested_pdf_generation_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut typst = sample_project("typst");
    typst["name"] = json!("Typst");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", typst)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/typst")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Typst in Rust: the compiler, self-hosting &amp; the typst crate"));
    assert!(body.contains("id=\"typst-rust\""));
    assert!(body.contains("id=\"typst-generate\""));
    assert!(body.contains("impl World for Invoice"));
    assert!(body.contains("typst compile --input customer=&quot;Ferris GmbH&quot;"));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"release_visit\""));
    assert!(body.contains("href=\"https://typst.app/pricing/\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/typst")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("typst-generate"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/typst</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-14T00:00:00Z");
}

#[tokio::test]
async fn pingora_listing_has_tested_load_balancer_and_gotchas_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut pingora = sample_project("pingora");
    pingora["name"] = json!("Pingora");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", pingora)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/pingora")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("<title>Pingora: Cloudflare&#39;s Rust proxy library &amp; a tested load balancer")
            || body.contains("<title>Pingora: Cloudflare's Rust proxy library &amp; a tested load balancer")
    );
    assert!(body.contains("id=\"pingora-rust\""));
    assert!(body.contains("id=\"pingora-example\""));
    assert!(body.contains("id=\"pingora-gotchas\""));
    assert!(body.contains("impl ProxyHttp for LB"));
    assert!(body.contains("upstreams.set_health_check(TcpHealthCheck::new());"));
    assert!(body.contains("is `cmake` not installed?"));
    assert!(body.contains("grace_period_seconds: 3"));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"package_visit\""));
    assert!(body.contains("href=\"/categories/infrastructure\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/pingora")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("pingora-gotchas"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/pingora</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-15T00:00:00Z");
}

#[tokio::test]
async fn dust_listing_has_tested_install_sizes_and_exclude_sections_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut dust = sample_project("dust");
    dust["name"] = json!("Dust");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", dust)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/dust")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Dust, the Rust du alternative: install, sizes &amp; -X"));
    assert!(body.contains("id=\"dust-rust\""));
    assert!(body.contains("id=\"dust-install\""));
    assert!(body.contains("id=\"dust-sizes\""));
    assert!(body.contains("id=\"dust-exclude\""));
    assert!(body.contains("id=\"dust-flags\""));
    assert!(body.contains("because it has no binaries"));
    assert!(body.contains("ln assets/logo.png assets/logo-copy.png"));
    assert!(body.contains("dust -X myapp/target myapp"));
    assert!(body.contains("display-apparent-size=true"));
    assert!(body.contains("data-ph-capture-attribute-bwr-action=\"package_visit\""));
    assert!(body.contains("href=\"/categories/productivity#disk-usage-workflows\""));
    assert!(body.contains("href=\"/projects/dua-cli\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/dust")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("dust-exclude"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/dust</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-16T00:00:00Z");
}

#[tokio::test]
async fn spotify_player_listing_compares_rust_clients_and_siblings_link_to_it() {
    let (_state, app, _dir) = app().await;
    for slug in ["spotify-player", "ncspot", "psst", "spotifyd", "sonora", "unrelated"] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/projects/spotify-player")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Spotify in Rust: spotify_player &amp; other Rust clients"));
    for id in ["spotify-rust", "spotify-rust-clients", "spotify-client-id"] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    for slug in ["ncspot", "psst", "spotifyd", "sonora"] {
        assert!(body.contains(&format!("href=\"/projects/{slug}\" data-ph-capture-attribute-bwr-action")));
    }
    assert!(body.contains("datetime=\"2026-12-25\""));
    assert!(!body.contains("v0.25.2"));
    assert!(!body.contains("Still choosing?"));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/spotify-player")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    for slug in ["ncspot", "psst", "spotifyd", "sonora"] {
        let (_, _, body) = send(&app, get(&format!("/projects/{slug}"))).await;
        assert!(body.contains("href=\"/projects/spotify-player#spotify-rust-clients\""), "{slug} has no link");
        assert!(!body.contains("id=\"spotify-rust-clients\""));
        let modified =
            sitemap.split(&format!("/projects/{slug}</loc><lastmod>")).nth(1).unwrap().split('<').next().unwrap();
        assert!(modified >= "2026-12-25T00:00:00Z");
    }
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("spotify-rust-clients"));
}

#[tokio::test]
async fn lrclib_listing_has_tested_lookup_and_player_notes_and_is_scoped() {
    let (_state, app, _dir) = app().await;
    for slug in ["lrclib", "sonora", "kopuz", "musicat", "unrelated"] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/projects/lrclib")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>LRCLIB: free synced lyrics, API &amp; self-hosting"));
    for id in ["lrclib-find", "lrclib-api", "lrclib-404", "lrclib-self-host"] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(body.contains("-d duration=295"));
    assert!(body.contains("datetime=\"2026-12-29\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/lrclib")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    for slug in ["lrclib", "sonora", "kopuz", "musicat"] {
        let modified =
            sitemap.split(&format!("/projects/{slug}</loc><lastmod>")).nth(1).unwrap().split('<').next().unwrap();
        assert!(modified >= "2026-12-29T00:00:00Z");
    }
    for slug in ["sonora", "kopuz", "musicat"] {
        let (_, _, body) = send(&app, get(&format!("/projects/{slug}"))).await;
        assert!(body.contains("bwr-surface=\"lrclib_player_note\""));
        assert!(!body.contains("lrclib-api"));
    }
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("lrclib-context") && !body.contains("lrclib_player_note"));
}

#[tokio::test]
async fn rustscan_listing_has_tested_commands_versions_and_timings_and_is_scoped() {
    let (_state, app, _dir) = app().await;
    for slug in ["rustscan", "unrelated"] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/projects/rustscan")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>RustScan: commands, Nmap options &amp; speed vs Nmap"));
    for id in ["rustscan-commands", "rustscan-versions", "rustscan-host-down", "rustscan-vs-nmap"] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(body.contains("rustscan -a 192.168.1.10 -- -Pn -sV -sC"));
    assert!(body.contains("datetime=\"2026-12-27\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/rustscan")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/rustscan</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-27T00:00:00Z");
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("rustscan-commands"));
}

#[tokio::test]
async fn zola_listing_has_starter_blog_error_fixes_and_theme_results_and_is_scoped() {
    let (_state, app, _dir) = app().await;
    for slug in ["zola", "unrelated"] {
        let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", sample_project(slug))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/projects/zola")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Zola: Rust static site generator"));
    for id in ["zola-start", "zola-errors", "zola-themes"] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    // Template code must reach the reader literally, escaped and complete.
    assert!(body.contains("{% set blog = get_section(path=&quot;blog/_index.md&quot;) %}"));
    assert!(body.contains("{{ &lt;youtube id=&quot;dQw4w9WgXcQ&quot; /&gt; }}"));
    assert!(body.contains("datetime=\"2026-12-26\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/zola")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/zola</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-26T00:00:00Z");
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("zola-start"));
}

#[tokio::test]
async fn discord_listing_explains_phoenix_and_dated_rust_use_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut discord = sample_project("discord");
    discord["name"] = json!("Discord");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", discord)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/discord")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Is Discord written in Rust? Phoenix &amp; where Discord uses Rust"));
    assert!(body.contains("id=\"discord-rust\""));
    assert!(body.contains("id=\"discord-phoenix\""));
    assert!(body.contains("id=\"discord-rust-timeline\""));
    assert!(body.contains("id=\"discord-not-rust\""));
    assert!(body.contains("datetime=\"2026-12-10\""));
    assert!(body.contains("discord-patch-notes-december-14-2026"));
    assert!(body.contains("why-discord-is-switching-from-go-to-rust"));
    assert!(body.contains("href=\"/projects/zed\""));
    assert!(body.contains("href=\"/projects/tauri\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/discord")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("discord-phoenix"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/discord</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-17T00:00:00Z");
}

#[tokio::test]
async fn jujutsu_listing_has_tested_git_workflow_sections_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut jj = sample_project("jujutsu");
    jj["name"] = json!("Jujutsu");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", jj)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/jujutsu")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Jujutsu (jj) version control on a Git repo"));
    for id in ["jj-git", "jj-install", "jj-start", "jj-gotchas"] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(body.contains("jj bookmark track main@origin"));
    assert!(body.contains("since it has no author and/or committer set"));
    assert!(body.contains("jj git push --deleted"));
    assert!(body.contains("datetime=\"2026-12-18\""));
    assert!(body.contains("releases/tag/v0.48.0"));
    assert!(body.contains("href=\"/projects/gitui\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/jujutsu")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("jj-gotchas"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/jujutsu</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-18T00:00:00Z");
}

#[tokio::test]
async fn starship_listing_compares_oh_my_zsh_with_tested_setup_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    let mut starship = sample_project("starship");
    starship["name"] = json!("Starship");
    let (status, _, _) = send(&app, admin_json("POST", "/api/admin/projects", starship)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = send(&app, get("/projects/starship")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Starship vs Oh My Zsh: use both, setup &amp; prompt speed"));
    for id in ["starship-vs", "starship-omz", "starship-cost", "starship-big-dirs"] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(body.contains("ZSH_THEME=&quot;&quot;"));
    assert!(body.contains("plugins=(git starship)"));
    assert!(body.contains("Scanning current directory timed out."));
    assert!(body.contains("datetime=\"2026-12-19\""));
    assert!(body.contains("releases/tag/v1.28.1"));
    assert!(body.contains("href=\"/guides/rust-terminal-tools\""));
    assert_eq!(body.matches("<h1").count(), 1);
    let conditional = Request::get("/projects/starship")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    send(&app, admin_json("POST", "/api/admin/projects", sample_project("unrelated"))).await;
    let (_, _, body) = send(&app, get("/projects/unrelated")).await;
    assert!(!body.contains("starship-big-dirs"));
    let (_, _, sitemap) = send(&app, get("/sitemap.xml")).await;
    let modified = sitemap.split("/projects/starship</loc><lastmod>").nth(1).unwrap().split('<').next().unwrap();
    assert!(modified >= "2026-12-19T00:00:00Z");
}

// The Games chooser is canonical-only, lists only published games and stays cached.
#[tokio::test]
async fn games_category_explains_rust_share_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    for slug in ["veloren", "doukutsu-rs", "ruffle", "en-croissant"] {
        let mut project = sample_project(slug);
        project["category"] = json!("games");
        project["category_name"] = json!("Games");
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/categories/games")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Games made with Rust — Built with Rust</title>"));
    assert!(body.contains("Rust rewrites of Cave Story and Minecraft"));
    assert!(body.contains("rel=\"canonical\" href=\"http://test.local/categories/games\""));
    assert_eq!(body.matches("<h1>").count(), 1);
    for id in [
        "games-made-with-rust",
        "rust-games-original",
        "rust-games-rebuilt",
        "rust-games-emulators",
        "rust-games-tools",
        "rust-the-survival-game",
    ] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(!body.contains("href=\"/projects/horizon\""), "unlisted games are not linked");
    for slug in ["veloren", "doukutsu-rs", "ruffle", "en-croissant"] {
        assert!(body.contains(&format!("href=\"/projects/{slug}\" data-ph-capture-attribute-bwr-action=\"project_open\" data-ph-capture-attribute-bwr-project=\"{slug}\" data-ph-capture-attribute-bwr-surface=\"games_rust_share\"")));
    }
    assert!(body.contains("practically everything uses .NET 11"));
    assert!(body.contains("TypeScript 76.3%, Rust 20.4%"));
    let source = include_str!("../src/views/games_guide.rs");
    let slugs: Vec<&str> =
        source.lines().filter_map(|l| l.trim().strip_prefix("slug: \"")).map(|l| l.trim_end_matches("\",")).collect();
    assert_eq!(slugs.len(), 26);
    assert_eq!(slugs.iter().collect::<std::collections::HashSet<_>>().len(), 26, "each listing appears once");
    assert!(body.find("id=\"projects\"").unwrap() < body.find("id=\"games-made-with-rust\"").unwrap());
    let schema: Value = body
        .split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|part| serde_json::from_str::<Value>(part.split("</script>").next().unwrap()).unwrap())
        .find(|s| s["@id"] == "http://test.local/categories/games#games-made-with-rust")
        .unwrap();
    assert_eq!(schema["dateModified"], "2026-12-20");
    let conditional = Request::get("/categories/games")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    for filtered in ["/categories/games?sort=name", "/categories/games?q=veloren", "/?category=games", "/"] {
        let (_, _, body) = send(&app, get(filtered)).await;
        assert!(!body.contains("id=\"games-made-with-rust\""), "{filtered}");
        assert!(!body.contains("Games made with Rust — Built with Rust"), "{filtered}");
    }
    for slug in ["ruffle", "en-croissant"] {
        let mut project = sample_project(slug);
        project["category"] = json!("games");
        project["published"] = json!(false);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    let (_, _, body) = send(&app, get("/categories/games")).await;
    assert!(!body.contains("href=\"/projects/ruffle\""), "unpublishing purges the chooser");
    assert!(!body.contains("id=\"games-made-with-rust\""), "two games are not a chooser");
}

#[tokio::test]
async fn physical_job_schema_uses_structured_addresses() {
    let (_, app, _dir) = app().await;
    for (location, kind) in [
        ("Waltham, MA (also Broomfield, CO)", Some("full-time")),
        ("Geneva, Switzerland", None),
        ("123 Main St, Detroit, MI 48201, US", Some("contract")),
        ("Multiple offices", None),
    ] {
        let mut job = sample_job("office");
        job["location"] = json!(location);
        job["employment_type"] = json!(kind);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/jobs", job)).await.0, StatusCode::OK);
        let (status, _, body) = send(&app, get("/jobs/office")).await;
        assert_eq!(status, StatusCode::OK);
        let posting = body
            .split("<script type=\"application/ld+json\">")
            .skip(1)
            .map(|s| serde_json::from_str::<Value>(s.split_once("</script>").unwrap().0).unwrap())
            .find(|v| v["@type"] == "JobPosting");
        if location == "Multiple offices" {
            assert!(posting.is_none());
            continue;
        }
        let p = posting.unwrap();
        let loc = &p["jobLocation"];
        match kind {
            Some("full-time") => {
                assert_eq!(p["employmentType"], "FULL_TIME");
                assert_eq!(
                    loc[0]["address"],
                    json!({"@type":"PostalAddress","addressCountry":"US","addressRegion":"MA","addressLocality":"Waltham"})
                );
                assert_eq!(loc[1]["address"]["addressLocality"], "Broomfield");
            }
            None => {
                assert!(p.get("employmentType").is_none());
                assert_eq!(
                    loc["address"],
                    json!({"@type":"PostalAddress","addressCountry":"CH","addressLocality":"Geneva"})
                );
            }
            _ => {
                assert_eq!(p["employmentType"], "CONTRACTOR");
                assert_eq!(loc["address"]["streetAddress"], "123 Main St");
                assert_eq!(loc["address"]["postalCode"], "48201");
            }
        }
    }
}

// The website examples are canonical-only, link only published listings and stay cached.
#[tokio::test]
async fn websites_category_explains_rust_parts_and_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    for slug in ["redlib", "crates-io", "whatbpm", "sword-coast-map"] {
        let mut project = sample_project(slug);
        project["category"] = json!("websites");
        project["category_name"] = json!("Websites");
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/categories/websites")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Websites built in Rust: real examples — Built with Rust</title>"));
    assert!(body.contains("which part of each one is Rust"));
    assert!(body.contains("rel=\"canonical\" href=\"http://test.local/categories/websites\""));
    assert_eq!(body.matches("<h1>").count(), 1);
    for id in [
        "rust-website-examples",
        "rust-websites-server",
        "rust-websites-api",
        "rust-websites-static",
        "rust-websites-wasm",
        "build-a-website-in-rust",
    ] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(!body.contains("href=\"/projects/docs-rs\""), "unlisted websites are not linked");
    for slug in ["redlib", "crates-io", "whatbpm", "sword-coast-map"] {
        assert!(body.contains(&format!("href=\"/projects/{slug}\" data-ph-capture-attribute-bwr-action=\"project_open\" data-ph-capture-attribute-bwr-project=\"{slug}\" data-ph-capture-attribute-bwr-surface=\"website_examples\"")));
    }
    assert!(body.contains("href=\"/categories/frameworks#rust-frameworks\""));
    assert!(body.find("id=\"projects\"").unwrap() < body.find("id=\"rust-website-examples\"").unwrap());
    let source = include_str!("../src/views/websites_guide.rs");
    let slugs: std::collections::HashSet<&str> =
        source.lines().filter_map(|l| l.trim().strip_prefix("slug: \"")).map(|l| l.trim_end_matches("\",")).collect();
    assert_eq!(slugs.len(), 12);
    let schema: Value = body
        .split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|part| serde_json::from_str::<Value>(part.split("</script>").next().unwrap()).unwrap())
        .find(|s| s["@id"] == "http://test.local/categories/websites#rust-website-examples")
        .unwrap();
    assert_eq!(schema["dateModified"], "2026-12-24");
    let conditional = Request::get("/categories/websites")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    for filtered in ["/categories/websites?sort=name", "/categories/websites?q=redlib", "/?category=websites", "/"] {
        let (_, _, body) = send(&app, get(filtered)).await;
        assert!(!body.contains("id=\"rust-website-examples\""), "{filtered}");
        assert!(!body.contains("Websites built in Rust: real examples"), "{filtered}");
    }
    for slug in ["whatbpm", "sword-coast-map"] {
        let mut project = sample_project(slug);
        project["category"] = json!("websites");
        project["published"] = json!(false);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    let (_, _, body) = send(&app, get("/categories/websites")).await;
    assert!(!body.contains("href=\"/projects/whatbpm\""), "unpublishing purges the examples");
    assert!(!body.contains("id=\"rust-website-examples\""), "two websites are not enough");
}

// The Frameworks chooser is canonical-only, links only published listings and stays cached.
#[tokio::test]
async fn frameworks_category_chooser_is_scoped_cached_and_dated() {
    let (_state, app, _dir) = app().await;
    for slug in ["leptos", "sqlpage", "tauri", "bevy"] {
        let mut project = sample_project(slug);
        project["category"] = json!("frameworks");
        project["category_name"] = json!("Frameworks");
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    let (status, headers, body) = send(&app, get("/categories/frameworks")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<title>Rust frameworks for web, desktop and games — Built with Rust</title>"));
    assert!(body.contains("what you write in it, what it is built on"));
    assert!(body.contains("rel=\"canonical\" href=\"http://test.local/categories/frameworks\""));
    assert_eq!(body.matches("<h1>").count(), 1);
    for id in [
        "rust-frameworks",
        "rust-frameworks-web",
        "rust-frameworks-no-rust",
        "rust-frameworks-desktop",
        "rust-frameworks-games",
        "rust-frameworks-not-listed",
    ] {
        assert!(body.contains(&format!("id=\"{id}\"")), "missing section {id}");
    }
    assert!(!body.contains("href=\"/projects/dioxus\""), "unlisted frameworks are not linked");
    for slug in ["leptos", "sqlpage", "tauri", "bevy"] {
        assert!(body.contains(&format!("href=\"/projects/{slug}\" data-ph-capture-attribute-bwr-action=\"project_open\" data-ph-capture-attribute-bwr-project=\"{slug}\" data-ph-capture-attribute-bwr-surface=\"frameworks_chooser\"")));
    }
    assert!(body.contains("You write SQL"));
    assert!(body.contains("href=\"https://github.com/tokio-rs/axum\""));
    assert!(body.find("id=\"projects\"").unwrap() < body.find("id=\"rust-frameworks\"").unwrap());
    let schema: Value = body
        .split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|part| serde_json::from_str::<Value>(part.split("</script>").next().unwrap()).unwrap())
        .find(|s| s["@id"] == "http://test.local/categories/frameworks#rust-frameworks")
        .unwrap();
    assert_eq!(schema["dateModified"], "2026-12-21");
    let conditional = Request::get("/categories/frameworks")
        .header(header::IF_NONE_MATCH, &headers[header::ETAG])
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, conditional).await.0, StatusCode::NOT_MODIFIED);
    for filtered in [
        "/categories/frameworks?sort=name",
        "/categories/frameworks?q=leptos",
        "/?category=frameworks",
        "/",
        "/categories/games",
    ] {
        let (_, _, body) = send(&app, get(filtered)).await;
        assert!(!body.contains("id=\"rust-frameworks\""), "{filtered}");
        assert!(!body.contains("Rust frameworks for web, desktop and games — Built with Rust"), "{filtered}");
    }
    for slug in ["tauri", "bevy"] {
        let mut project = sample_project(slug);
        project["category"] = json!("frameworks");
        project["published"] = json!(false);
        assert_eq!(send(&app, admin_json("POST", "/api/admin/projects", project)).await.0, StatusCode::OK);
    }
    let (_, _, body) = send(&app, get("/categories/frameworks")).await;
    assert!(!body.contains("href=\"/projects/tauri\""), "unpublishing purges the chooser");
    assert!(!body.contains("id=\"rust-frameworks\""), "two frameworks are not a chooser");
}

#[tokio::test]
async fn terms_page_and_llms_txt_describe_the_site() {
    let (_state, app, _dir) = app().await;
    let (status, _, terms) = send(&app, get("/terms")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(terms.contains("<h1>Terms</h1>"));
    assert!(terms.contains("Featured placement"));
    let (_, _, home) = send(&app, get("/")).await;
    assert!(home.contains(r#"<a href="/terms">Terms</a>"#));
    assert!(home.contains(r#"<a href="/llms.txt">llms.txt</a>"#));

    send(
        &app,
        admin_json(
            "POST",
            "/api/admin/projects",
            json!({"name": "Llms Probe", "tagline": "Probe.", "website_url": "https://probe.example", "category": "llms-probe-cat", "category_name": "Probe Cat"}),
        ),
    )
    .await;
    let (status, headers, llms) = send(&app, get("/llms.txt")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("content-type").unwrap(), "text/plain; charset=utf-8");
    assert!(llms.starts_with("# Built with Rust\n\n> "));
    // It teaches the search URL with the values this catalog accepts, and lists no projects.
    assert!(llms.contains("Request `http://test.local/?q=...` and read the HTML"));
    assert!(llms.contains("Current `category` values: "));
    assert!(llms.contains("`llms-probe-cat`"));
    assert!(llms.contains("`sort` (`newest`, `likes`, `stars`, `forks`, `active`, `name`, or `gems`"));
    assert!(!llms.contains("/projects/llms-probe") && !llms.contains("Llms Probe"));
    assert!(llms.contains("- [Terms](http://test.local/terms)"));
    // Instructions come before the first section; under a heading every line is an absolute link.
    assert!(llms.find("How to use it as an agent:").unwrap() < llms.find("\n## ").unwrap());
    for line in llms.lines().skip_while(|l| !l.starts_with("## ")).filter(|l| !l.is_empty() && !l.starts_with("## ")) {
        assert!(line.starts_with("- [") && line.contains("](http"), "{line}");
    }
    // The documented filters are the ones the directory honours.
    let (_, _, hit) = send(&app, get("/?category=llms-probe-cat&source=unlisted&sort=name")).await;
    assert!(hit.contains("Llms Probe"));
    let (_, _, miss) = send(&app, get("/?category=llms-probe-cat&source=available")).await;
    assert!(!miss.contains("href=\"/projects/llms-probe\""));
}

#[tokio::test]
async fn anonymous_likes_are_idempotent_and_sort_the_directory() {
    let (_, router, _dir) = app().await;
    browse_catalog(&router).await;
    let vote = |slug: &str, key: &str, liked: bool| {
        Request::put(format!("/api/projects/{slug}/like"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({"token":key,"liked":liked}).to_string()))
            .unwrap()
    };
    let a = "a".repeat(32);
    let b = "b".repeat(32);
    assert_eq!(send(&router, vote("missing", &a, true)).await.0, StatusCode::NOT_FOUND);
    assert_eq!(send(&router, vote("secret", &a, true)).await.0, StatusCode::NOT_FOUND);
    assert_eq!(send(&router, vote("beta", "bad", true)).await.0, StatusCode::BAD_REQUEST);
    let before = send(&router, get("/projects/beta")).await.2;
    for (key, on, total) in [(&a, true, 1), (&a, true, 1), (&b, true, 2), (&a, false, 1), (&a, false, 1)] {
        let (status, _, body) = send(&router, vote("beta", key, on)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, total.to_string());
    }
    let after = send(&router, get("/projects/beta")).await.2;
    assert_ne!(before, after);
    assert!(after.contains("data-like=\"beta\""));
    assert_eq!(card_slugs(&send(&router, get("/?sort=likes")).await.2)[0], "beta");
    let req = Request::post("/api/liked")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"["beta","missing","secret"]"#))
        .unwrap();
    let (_, headers, body) = send(&router, req).await;
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(card_slugs(&body), ["beta"]);
    assert!(body.contains("class=\"saved-row\""));
    let home = send(&router, get("/")).await.2;
    assert!(home.contains("id=\"liked-nav\" hidden"));
    let liked = send(&router, get("/liked")).await.2;
    assert!(liked.contains("id=\"collection\" hidden"));
}
