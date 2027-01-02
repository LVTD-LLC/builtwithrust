//! HTTP routing. Handlers are grouped by audience:
//! - `pages`:  public HTML pages (cached)
//! - `api`:    public form posts, Stripe checkout + webhook, health, sitemap
//! - `admin`:  bearer-token JSON API used by agents to manage the catalog
//! - `assets`: embedded static files

pub mod admin;
pub mod api;
pub mod assets;
pub mod newsletter;
pub mod pages;
mod social_card;

use crate::SharedState;
use crate::views;
use axum::extract::FromRequestParts;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Router, extract::Request};
use maud::Markup;
use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

pub fn router(state: SharedState) -> Router {
    Router::new()
        .route("/", get(pages::home))
        .route("/newsletter", get(newsletter::form).post(newsletter::subscribe))
        .route("/newsletter/thanks", get(newsletter::thanks))
        .route("/privacy", get(privacy))
        .route("/terms", get(terms))
        .route("/jobs", get(pages::jobs))
        .route("/jobs/{slug}", get(pages::job))
        .route("/categories", get(pages::categories))
        .route("/categories/{slug}", get(pages::category))
        .route("/projects/{slug}", get(pages::project))
        .route("/projects/{slug}/card.png", get(social_card::get))
        .route("/guides", get(pages::guides))
        .route("/guides/rust-frontend-frameworks", get(pages::frontend_guide))
        .route("/guides/rust-gui-frameworks", get(pages::gui_guide))
        .route("/guides/apps-rewritten-in-rust", get(pages::rewrites_guide))
        .route("/guides/rust-apps-for-windows", get(pages::windows_guide))
        .route(crate::views::spanish_guide::PATH, get(pages::spanish_guide))
        .route("/guides/self-hosted-rust-apps", get(pages::self_hosted_guide))
        .route("/guides/vaultwarden-backup-restore", get(pages::vaultwarden_guide))
        .route("/guides/fclones-duplicate-cleanup", get(pages::fclones_guide))
        .route("/guides/uv-lock-check-vs-sync", get(pages::uv_guide))
        .route("/guides/ripgrep-hidden-ignored-files", get(pages::ripgrep_guide))
        .route("/guides/pueue-task-queue", get(pages::pueue_guide))
        .route("/guides/dufs-vs-miniserve", get(pages::file_server_guide))
        .route("/guides/polars-csv-schema-inference", get(pages::polars_csv_guide))
        .route("/guides/rustic-backup-restore", get(pages::rustic_guide))
        .route("/guides/qsv-csv-validation", get(pages::qsv_guide))
        .route("/guides/difftastic-vs-git-diff", get(pages::difftastic_guide))
        .route("/guides/rust-python-tools", get(pages::python_guide))
        .route("/guides/rust-terminal-tools", get(pages::terminal_guide))
        .route("/guides/zed-vs-lapce", get(pages::editor_guide))
        .route("/guides/hurl-http-tests", get(pages::hurl_guide))
        .route("/submit", get(pages::submit).post(api::submit))
        .route("/submit/thanks", get(api::submit_thanks))
        .route("/feature/success", get(pages::feature_success))
        .route("/feature/cancel", get(pages::feature_cancel))
        .route("/api/jobs/checkout", post(api::job_checkout))
        .route("/liked", get(pages::liked))
        .route("/api/liked", post(api::liked))
        .route("/api/projects/{slug}/like", axum::routing::put(api::like))
        .route("/api/checkout", post(api::checkout))
        .route("/api/stripe/webhook", post(api::stripe_webhook))
        .route("/healthz", get(api::healthz))
        .route("/feeds/{feed}", get(api::feed))
        .route("/sitemap.xml", get(api::sitemap))
        .route("/robots.txt", get(api::robots))
        .route("/llms.txt", get(api::llms_txt))
        .route(
            &format!("/{}.txt", include_str!("../../indexnow-key.txt").trim()),
            get(|| async { include_str!("../../indexnow-key.txt") }),
        )
        .route("/favicon.ico", get(assets::favicon))
        .route("/assets/{*path}", get(assets::serve))
        .nest("/api/admin", admin::router(state.clone()))
        .fallback(pages::not_found)
        .layer(middleware::from_fn(security_headers))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(20)))
        .layer(RequestBodyLimitLayer::new(1024 * 1024))
        .layer(middleware::from_fn(crate::monitoring::request))
        .with_state(state)
}

async fn security_headers(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let h = resp.headers_mut();
    h.insert("document-policy", HeaderValue::from_static("js-profiling"));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert("referrer-policy", HeaderValue::from_static("strict-origin-when-cross-origin"));
    resp
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Any handler error. Logged, returned as a terse 500. Domain errors that
/// deserve a specific status use `AppError::Status`.
#[derive(Debug)]
pub enum AppError {
    Internal(anyhow::Error),
    Status(StatusCode, String),
}

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(e: E) -> Self {
        AppError::Internal(e.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Internal(e) => {
                sentry::integrations::anyhow::capture_anyhow(&e);
                tracing::error!(error = ?e, "request failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response()
            }
            AppError::Status(code, msg) => (code, msg).into_response(),
        }
    }
}

pub fn bad_request(msg: impl Into<String>) -> AppError {
    AppError::Status(StatusCode::BAD_REQUEST, msg.into())
}

// ---------------------------------------------------------------------------
// Cached page helper
// ---------------------------------------------------------------------------

const HTML: &str = "text/html; charset=utf-8";
/// Browsers revalidate every request (cheap: ETag -> 304); the CDN may hold
/// a copy for a minute. Writes purge the in-process cache; the CDN TTL is the
/// only staleness window.
const HTML_CACHE_CONTROL: &str = "public, max-age=0, s-maxage=60, stale-while-revalidate=300";

/// Serve a page from the render cache, rendering it on a miss.
pub async fn cached_html<F, Fut>(
    state: &SharedState,
    headers: &HeaderMap,
    key: String,
    render: F,
) -> Result<Response, AppError>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Markup, AppError>>,
{
    if let Some(hit) = state.cache.get(&key) {
        return Ok(hit.respond(headers));
    }
    let jobs = key == "/jobs" || key.starts_with("/jobs/");
    let deadline = if jobs { crate::db::next_job_deadline(&state.pool).await? } else { None };
    let markup = render().await?;
    let entry = state.cache.insert_until(
        key,
        bytes::Bytes::from(markup.into_string()),
        HTML,
        if jobs { "public, no-cache" } else { HTML_CACHE_CONTROL },
        deadline,
    );
    Ok(entry.respond(headers))
}

/// Render a page without caching (forms with errors, 404s, search results).
pub fn html_now(markup: Markup) -> Response {
    let mut resp = markup.into_response();
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

pub fn page<'a>(state: &SharedState, title: &'a str, description: &'a str, path: &'a str, body: Markup) -> Markup {
    views::layout(state, views::Page { title, description, path, body })
}

// ---------------------------------------------------------------------------
// Client IP extractor (behind a proxy or not)
// ---------------------------------------------------------------------------

pub struct ClientIp(pub String);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let from_header = ["cf-connecting-ip", "x-real-ip", "x-forwarded-for"]
            .iter()
            .filter_map(|h| parts.headers.get(*h))
            .filter_map(|v| v.to_str().ok())
            .map(|v| v.split(',').next().unwrap_or("").trim().to_string())
            .find(|v| !v.is_empty());
        let ip = from_header
            .or_else(|| parts.extensions.get::<axum::extract::ConnectInfo<SocketAddr>>().map(|c| c.0.ip().to_string()))
            .unwrap_or_else(|| "unknown".into());
        Ok(ClientIp(ip))
    }
}

/// Stable, non-reversible id for an anonymous visitor (used for rate
/// limiting and as the PostHog distinct_id for server-side events).
pub fn ip_hash(ip: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(&Sha256::digest(format!("bwr:{ip}").as_bytes())[..12])
}

fn valid_email(email: &str) -> bool {
    email.len() <= 254
        && !email.contains(char::is_whitespace)
        && !email.chars().any(char::is_control)
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && local.len() <= 64
                && !domain.contains('@')
                && domain.split('.').count() >= 2
                && domain.split('.').all(|label| !label.is_empty())
        })
}

async fn terms(
    axum::extract::State(state): axum::extract::State<SharedState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    cached_html(&state, &headers, "terms".into(), || async {
        Ok(page(&state, "Terms", "The terms for using Built with Rust, submitting a project and paying for featured placement.", "/terms", maud::html! {
            h1 { "Terms" }
            p class="muted small" { "Last updated January 2, 2027" }
            p { "Built with Rust is a directory of websites, apps and tools made with Rust, run by Rasul Kireev. By using the site you agree to these terms." }
            h2 { "Using the site" }
            p { "Browsing is free and needs no account. Listings, guides and job postings are provided for information. We check them when they are published, but projects change, so confirm details such as licenses, pricing and job terms with the project or employer before relying on them." }
            p { "Do not use the site to break the law, to interfere with its operation, or to submit spam or misleading information. The " code { "/api/" } " paths are not a public API." }
            h2 { "Submitting a project" }
            p { "Anyone can submit a project. Only submit information you are allowed to share. Every submission is reviewed, and we decide what is listed. We may edit a listing for accuracy and style, decline a submission, or remove a listing at any time." }
            p { "We require an email address for project submissions. We use it only to contact you about your submission." }
            h2 { "Featured placement" }
            p { "Featuring a project or a job is optional and paid once through Stripe at the price shown before checkout. Featured placement lasts 7 days and is labeled as featured. Payment does not buy a listing, a review outcome or a position in the unpaid results." }
            p { "Placement for a project starts once the submission is approved and paid. If a paid submission is rejected, the payment is refunded." }
            h2 { "Content and names" }
            p { "Project names, logos and trademarks belong to their owners and are shown to identify the projects. A listing is not an endorsement by us, or of us by the project. Links lead to sites we do not control." }
            p { "The site's source code is published under the MIT license at " a href="https://github.com/LVTD-LLC/builtwithrust" rel="noopener" { "github.com/LVTD-LLC/builtwithrust" } "." }
            h2 { "No warranty" }
            p { "The site is provided as is, without warranties of any kind. To the extent the law allows, we are not liable for losses that result from using the site or from relying on its content." }
            h2 { "Changes and contact" }
            p { "We may update these terms; the date above shows the latest version. How we handle data is described on the " a href="/privacy" { "privacy page" } "." }
            p { "Questions, corrections or removal requests: " a href="mailto:rasul@builtwithrust.com" { "rasul@builtwithrust.com" } }
        }))
    }).await
}

async fn privacy(
    axum::extract::State(state): axum::extract::State<SharedState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    cached_html(&state, &headers, "privacy".into(), || async {
        Ok(page(&state, "Privacy", "How Built with Rust uses monitoring and analytics.", "/privacy", maud::html! {
            h1 { "Privacy" }
            p { "Likes are saved in this browser. We store a hash of a random key per project to count likes and let you undo them. Opening Liked sends the saved project slugs to load their cards. Clearing site data removes your list, not the anonymous counts." }
            p { "We use PostHog for site analytics and Sentry to diagnose errors and performance problems. Sentry receives technical error stacks, sampled performance traces, structured operational logs and application metrics." }
            p { "On public directory pages without a query string or fragment, Sentry may record a masked session replay. Text and inputs are masked, media is blocked, and request bodies are not recorded. Replay is disabled on submission, newsletter and payment pages. Browser profiling is sampled on supported browsers." }
            p { "We do not intentionally send email addresses, credentials, form contents or search queries to Sentry. Monitoring data is used to operate and improve this site, not for advertising." }
            p { "Project submissions require an email address. We use it for updates about your submission, not to subscribe you to the newsletter." }
            p { "Newsletter signup uses double opt-in. You can unsubscribe using the link in each newsletter." }
            p { "Questions or data requests: " a href="mailto:rasul@builtwithrust.com" { "rasul@builtwithrust.com" } }
        }))
    }).await
}
