//! Public write endpoints and machine endpoints: submission form, Stripe
//! checkout + webhook, health, sitemap, robots.

use super::{AppError, ClientIp, bad_request, html_now, ip_hash, page};
use crate::SharedState;
use crate::db;
use crate::views::pages as v;
use axum::body::Bytes;
use axum::extract::{Form, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use serde::Deserialize;
use serde_json::json;

const SUBMISSIONS_PER_DAY: i64 = 5;

#[derive(Default, Deserialize)]
pub struct SubmitForm {
    pub url: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub repo_url: String,
    #[serde(default)]
    pub twitter_url: String,
    pub feature: Option<String>,
    /// Honeypot field, hidden from humans.
    #[serde(default)]
    pub website: String,
}

pub async fn submit(
    State(state): State<SharedState>,
    ClientIp(ip): ClientIp,
    Form(form): Form<SubmitForm>,
) -> Result<Response, AppError> {
    let url = form.url.trim();
    let render_err = |msg: &str| {
        let body = v::submit_form(Some(msg), &form, state.cfg.payments_enabled());
        let mut resp = html_now(page(&state, "Submit a site", "Submit a site built with Rust.", "/submit", body));
        *resp.status_mut() = StatusCode::UNPROCESSABLE_ENTITY;
        resp
    };
    if !form.website.is_empty() {
        // Bot filled the honeypot. Pretend it worked.
        return Ok(Redirect::to("/submit/thanks").into_response());
    }
    if !(url.starts_with("http://") || url.starts_with("https://"))
        || url.len() > 2000
        || url.contains(char::is_whitespace)
    {
        return Ok(render_err("Please enter a full URL starting with http:// or https://."));
    }
    let email = form.email.trim();
    if !email.is_empty() && (!email.contains('@') || email.len() > 254) {
        return Ok(render_err("That email address does not look right."));
    }
    let repo = form.repo_url.trim();
    let twitter = form.twitter_url.trim();
    if !repo.is_empty() && !valid_social_url(repo, &["github.com", "www.github.com"], 2) {
        return Ok(render_err("Enter a GitHub repository URL, such as https://github.com/owner/project."));
    }
    if !twitter.is_empty() && !valid_social_url(twitter, &["twitter.com", "www.twitter.com", "x.com", "www.x.com"], 1) {
        return Ok(render_err("Enter the project's Twitter or X profile URL."));
    }
    if form.feature.is_some() && state.stripe.is_none() {
        return Ok(render_err("Checkout is unavailable. Uncheck the feature option to submit for free."));
    }
    let note = form.note.trim().chars().take(2000).collect::<String>();
    let hash = ip_hash(&ip);
    if db::recent_submissions_from(&state.pool, &hash).await? >= SUBMISSIONS_PER_DAY {
        return Ok(render_err("You have submitted a lot today. Please try again tomorrow."));
    }
    let id = db::create_submission(
        &state.pool,
        url,
        (!email.is_empty()).then_some(email),
        (!note.is_empty()).then_some(note.as_str()),
        Some(&hash),
        ((!repo.is_empty()).then_some(repo), (!twitter.is_empty()).then_some(twitter)),
        form.feature.is_some(),
    )
    .await?;
    state.posthog.capture(
        "submission_created",
        &hash,
        json!({ "submission_id": id, "url": url, "has_email": !email.is_empty() }),
    );
    if form.feature.is_some()
        && let Some(stripe) = &state.stripe
    {
        let thanks = format!("{}/submit/thanks", state.cfg.site_url);
        let checkout = stripe.create_checkout_session(&id.to_string(), "metadata[submission_id]", (!email.is_empty()).then_some(email), &thanks, &thanks)
            .await.map_err(|_| AppError::Status(StatusCode::BAD_GATEWAY, "Your submission is saved for review, but checkout could not start. You can feature the project once listed.".into()))?;
        db::register_submission_checkout(&state.pool, id, &checkout.id).await?;
        return Ok(Redirect::to(&checkout.url).into_response());
    }
    Ok(Redirect::to("/submit/thanks").into_response())
}

fn valid_social_url(value: &str, hosts: &[&str], segments: usize) -> bool {
    value.len() <= 2000
        && reqwest::Url::parse(value).is_ok_and(|url| {
            url.scheme() == "https"
                && url.username().is_empty()
                && url.password().is_none()
                && url.port().is_none()
                && url.host_str().is_some_and(|host| hosts.contains(&host))
                && url.path().trim_matches('/').split('/').filter(|s| !s.is_empty()).count() == segments
        })
}

pub async fn submit_thanks(State(state): State<SharedState>) -> Response {
    html_now(page(&state, "Thanks", "Submission received.", "/submit/thanks", v::submit_thanks()))
}

// ---------------------------------------------------------------------------
// Stripe
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct CheckoutForm {
    pub project_slug: String,
    pub email: Option<String>,
}

pub async fn checkout(
    State(state): State<SharedState>,
    ClientIp(ip): ClientIp,
    Form(form): Form<CheckoutForm>,
) -> Result<Response, AppError> {
    let Some(stripe) = &state.stripe else {
        return Err(AppError::Status(StatusCode::SERVICE_UNAVAILABLE, "Payments are unavailable.".into()));
    };
    let Some(project) = db::project_by_slug(&state.pool, form.project_slug.trim()).await?.filter(|p| p.published != 0)
    else {
        return Err(AppError::Status(StatusCode::NOT_FOUND, "Project not found.".into()));
    };
    let email = form.email.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let success_url = format!("{}/feature/success?session_id={{CHECKOUT_SESSION_ID}}", state.cfg.site_url);
    let cancel_url = format!("{}/projects/{}", state.cfg.site_url, project.slug);
    let session = stripe
        .create_checkout_session(&project.slug, "metadata[project_slug]", email, &success_url, &cancel_url)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "stripe checkout session failed");
            AppError::Status(StatusCode::BAD_GATEWAY, "Could not start checkout. Please try again.".into())
        })?;
    db::create_payment(&state.pool, &session.id, project.id, email).await?;
    state.posthog.capture(
        "checkout_started",
        &ip_hash(&ip),
        json!({ "project": project.slug, "session_id": session.id }),
    );
    Ok(Redirect::to(&session.url).into_response())
}

#[derive(Deserialize)]
pub struct JobCheckout {
    pub job_slug: String,
}
pub async fn job_checkout(
    State(state): State<SharedState>,
    Form(form): Form<JobCheckout>,
) -> Result<Response, AppError> {
    let stripe = state
        .stripe
        .as_ref()
        .ok_or_else(|| AppError::Status(StatusCode::SERVICE_UNAVAILABLE, "Payments unavailable.".into()))?;
    let job = db::job_by_slug(&state.pool, &form.job_slug)
        .await?
        .filter(|j| j.is_live())
        .ok_or_else(|| AppError::Status(StatusCode::NOT_FOUND, "Job not found.".into()))?;
    if job.expires_at.as_ref().is_some_and(|e| e < &db::now_plus_days(7)) {
        return Err(bad_request("The employer's closing date is less than seven days away."));
    }
    let url = format!("{}/jobs/{}", state.cfg.site_url, job.slug);
    let session = stripe
        .create_checkout_session(&job.slug, "metadata[job_slug]", None, &url, &url)
        .await
        .map_err(|_| AppError::Status(StatusCode::BAD_GATEWAY, "Could not start checkout.".into()))?;
    db::register_job_checkout(&state.pool, &session.id, job.id).await?;
    Ok(Redirect::to(&session.url).into_response())
}

pub async fn stripe_webhook(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let Some(stripe) = &state.stripe else {
        return Ok(StatusCode::SERVICE_UNAVAILABLE.into_response());
    };
    let sig = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| bad_request("missing stripe-signature"))?;
    let event = stripe.parse_webhook(&body, sig).map_err(|e| {
        tracing::warn!(error = %e, "rejected stripe webhook");
        bad_request(e.to_string())
    })?;
    if event.kind == "checkout.session.completed" || event.kind == "checkout.session.async_payment_succeeded" {
        let obj = &event.data.object;
        let paid = obj.get("payment_status").and_then(|v| v.as_str()) == Some("paid");
        let session_id = obj.get("id").and_then(|v| v.as_str()).unwrap_or_default();
        if paid && !session_id.is_empty() {
            let payment_intent = obj.get("payment_intent").and_then(|v| v.as_str());
            let amount = obj.get("amount_total").and_then(|v| v.as_i64());
            let currency = obj.get("currency").and_then(|v| v.as_str());
            if amount == Some(59900) && currency == Some("usd") && obj.pointer("/metadata/job_slug").is_some() {
                if db::fulfill_job_checkout(&state.pool, session_id).await? {
                    state.cache.purge();
                }
                db::record_stripe_event(&state.pool, &event.id, &event.kind).await?;
                return Ok(StatusCode::OK.into_response());
            }
            if amount != Some(29900) || currency != Some("usd") {
                return Ok(StatusCode::OK.into_response());
            }
            if let Some(pid) = db::mark_payment_paid(&state.pool, session_id, payment_intent, amount, currency).await? {
                state.cache.purge();
                state.posthog.capture(
                    "payment_completed",
                    "server",
                    json!({ "project_id": pid, "amount_cents": amount, "currency": currency, "session_id": session_id }),
                );
                tracing::info!(project_id = pid, session_id, "project featured via stripe");
            } else if let Some(intent) = db::rejected_payment(&state.pool, None, Some(session_id)).await? {
                stripe
                    .refund_rejected(&intent)
                    .await
                    .map_err(|_| AppError::Status(StatusCode::BAD_GATEWAY, "Refund pending; retry.".into()))?;
            }
        }
    }
    db::record_stripe_event(&state.pool, &event.id, &event.kind).await?;
    Ok(StatusCode::OK.into_response())
}

// ---------------------------------------------------------------------------
// Machine endpoints
// ---------------------------------------------------------------------------

pub async fn healthz(State(state): State<SharedState>) -> Result<Response, AppError> {
    db::project_count(&state.pool).await?;
    // Deployments must distinguish the new container from an older healthy one.
    let revision = option_env!("BUILD_REVISION").unwrap_or("development");
    Ok((StatusCode::OK, [("x-deployment-revision", revision), ("cache-control", "no-store")], "ok").into_response())
}

pub async fn sitemap(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    if let Some(hit) = state.cache.get("/sitemap.xml") {
        return Ok(hit.respond(&headers));
    }
    let base = &state.cfg.site_url;
    let deadline = db::next_job_deadline(&state.pool).await?;
    let mut xml = String::with_capacity(8192);
    xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#,
    );
    xml.push_str(&format!("<url><loc>{base}/guides/dufs-vs-miniserve</loc><lastmod>2026-11-03</lastmod></url>"));
    // Catalog-driven hubs change independently of editorial releases; omit an untracked lastmod.
    for p in ["/", "/categories", "/jobs", "/submit"] {
        xml.push_str(&format!("<url><loc>{base}{p}</loc></url>"));
    }
    xml.push_str(&format!("<url><loc>{base}/guides</loc><lastmod>2027-01-01</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/rust-frontend-frameworks</loc><lastmod>2027-01-01</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/rust-gui-frameworks</loc><lastmod>2026-12-31</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/apps-rewritten-in-rust</loc><lastmod>2026-12-29</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/rust-apps-for-windows</loc><lastmod>2026-12-28</lastmod></url>"));
    xml.push_str(&format!(
        "<url><loc>{base}{}</loc><lastmod>2026-12-30</lastmod></url>",
        crate::views::spanish_guide::PATH
    ));
    xml.push_str(&format!("<url><loc>{base}/guides/self-hosted-rust-apps</loc><lastmod>2026-12-22</lastmod></url>"));
    xml.push_str(&format!(
        "<url><loc>{base}/guides/vaultwarden-backup-restore</loc><lastmod>2026-12-15</lastmod></url>"
    ));
    xml.push_str(&format!(
        "<url><loc>{base}/guides/fclones-duplicate-cleanup</loc><lastmod>2026-12-08</lastmod></url>"
    ));
    xml.push_str(&format!("<url><loc>{base}/guides/uv-lock-check-vs-sync</loc><lastmod>2026-12-01</lastmod></url>"));
    xml.push_str(&format!(
        "<url><loc>{base}/guides/ripgrep-hidden-ignored-files</loc><lastmod>2026-11-24</lastmod></url>"
    ));
    xml.push_str(&format!("<url><loc>{base}/guides/pueue-task-queue</loc><lastmod>2026-11-17</lastmod></url>"));
    xml.push_str(&format!(
        "<url><loc>{base}/guides/polars-csv-schema-inference</loc><lastmod>2026-11-01</lastmod></url>"
    ));
    xml.push_str(&format!("<url><loc>{base}/guides/rustic-backup-restore</loc><lastmod>2026-10-28</lastmod></url>"));
    xml.push_str(&format!(
        "<url><loc>{base}/guides/qsv-csv-validation</loc><lastmod>2026-10-27T12:06:00Z</lastmod></url>"
    ));
    xml.push_str(&format!(
        "<url><loc>{base}/guides/difftastic-vs-git-diff</loc><lastmod>2026-10-26T21:38:00Z</lastmod></url>"
    ));
    xml.push_str(&format!("<url><loc>{base}/guides/rust-python-tools</loc><lastmod>2026-10-10</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/rust-terminal-tools</loc><lastmod>2026-11-30</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/zed-vs-lapce</loc><lastmod>2026-10-13</lastmod></url>"));
    xml.push_str(&format!("<url><loc>{base}/guides/hurl-http-tests</loc><lastmod>2026-10-25</lastmod></url>"));
    for c in db::categories_with_counts(&state.pool).await? {
        xml.push_str(&format!("<url><loc>{base}/categories/{}</loc></url>", c.slug));
    }
    for project in db::published_projects(&state.pool).await? {
        let has_language_answer = crate::views::language_share::has_answer(&project);
        let (slug, updated) = (project.slug, project.updated_at);
        // These listings gained editorial links or metadata; preserve newer catalog edits.
        let updated = if slug == "octasine" {
            updated.max("2026-11-23T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "lrclib" | "sonora" | "kopuz" | "musicat") {
            updated.max("2026-12-29T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "spotify-player" | "ncspot" | "psst" | "spotifyd") {
            updated.max("2026-12-25T00:00:00Z".to_string())
        } else if slug == "rustscan" {
            updated.max("2026-12-27T00:00:00Z".to_string())
        } else if slug == "zola" {
            updated.max("2026-12-26T00:00:00Z".to_string())
        } else if slug == "bottom" {
            updated.max("2026-11-19T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "niri" | "rustdesk") {
            updated.max("2026-11-16T00:00:00Z".to_string())
        } else if slug == "rustpad" {
            updated.max("2026-11-20T00:00:00Z".to_string())
        } else if slug == "caligula" {
            updated.max("2026-11-07T00:00:00Z".to_string())
        } else if slug == "pueue" {
            updated.max("2026-11-17T00:00:00Z".to_string())
        } else if slug == "regreet" {
            updated.max("2026-12-07T00:00:00Z".to_string())
        } else if slug == "shadowsocks-rust" {
            updated.max("2026-12-08T00:00:00Z".to_string())
        } else if slug == "tauri" {
            updated.max("2026-12-09T00:00:00Z".to_string())
        } else if slug == "zed" {
            updated.max("2026-12-10T00:00:00Z".to_string())
        } else if slug == "rustup" {
            updated.max("2026-12-12T00:00:00Z".to_string())
        } else if slug == "pingora" {
            updated.max("2026-12-15T00:00:00Z".to_string())
        } else if slug == "discord" {
            updated.max("2026-12-17T00:00:00Z".to_string())
        } else if slug == "starship" {
            updated.max("2026-12-19T00:00:00Z".to_string())
        } else if slug == "jujutsu" {
            updated.max("2026-12-18T00:00:00Z".to_string())
        } else if slug == "dust" {
            updated.max("2026-12-16T00:00:00Z".to_string())
        } else if slug == "neothesia" {
            updated.max("2026-12-13T00:00:00Z".to_string())
        } else if slug == "typst" {
            updated.max("2026-12-14T00:00:00Z".to_string())
        } else if slug == "winit" {
            updated.max("2026-12-11T00:00:00Z".to_string())
        } else if slug == "rqbit" {
            updated.max("2026-12-04T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "dufs" | "miniserve") {
            updated.max("2026-11-03T00:00:00Z".to_string())
        } else if slug == "polars" {
            updated.max("2026-11-01T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "uv" | "ruff") {
            updated.max("2026-10-10T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "alacritty" | "nushell" | "atuin" | "yazi") {
            updated.max("2026-10-11T00:00:00Z".to_string())
        } else if slug == "rustic" {
            updated.max("2026-10-28T00:00:00Z".to_string())
        } else if slug == "qsv" {
            updated.max("2026-10-27T12:06:00Z".to_string())
        } else if slug == "hurl" {
            updated.max("2026-10-25T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "difftastic" | "gitui") {
            updated.max("2026-10-26T21:38:00Z".to_string())
        } else if slug == "fish" {
            updated.max("2026-10-14T00:00:00Z".to_string())
        } else if matches!(slug.as_str(), "zed" | "lapce" | "rustpad") {
            updated.max("2026-10-29T00:00:00Z".to_string())
        } else {
            updated
        };
        let updated = if has_language_answer {
            updated.max(crate::views::language_share::PUBLISHED.to_string())
        } else {
            updated
        };
        xml.push_str(&format!("<url><loc>{base}/projects/{slug}</loc><lastmod>{}</lastmod></url>", updated));
    }
    for j in db::list_jobs(&state.pool).await? {
        xml.push_str(&format!("<url><loc>{base}/jobs/{}</loc><lastmod>{}</lastmod></url>", j.slug, j.updated_at));
    }
    xml.push_str("</urlset>");
    let entry = state.cache.insert_until(
        "/sitemap.xml".into(),
        Bytes::from(xml),
        "application/xml",
        "public, no-cache",
        deadline,
    );
    Ok(entry.respond(&headers))
}

pub async fn robots(State(state): State<SharedState>) -> Response {
    let body = format!("User-agent: *\nAllow: /\nDisallow: /api/\nSitemap: {}/sitemap.xml\n", state.cfg.site_url);
    let mut resp = body.into_response();
    resp.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
    resp
}

/// `/llms.txt`: instructions for an AI agent using the directory, in the
/// llmstxt.org layout (title, summary, notes, then sections of links). It
/// explains how to search and cite the catalog rather than listing it.
/// Category slugs come from the catalog, so it is cached like every other
/// public page and rebuilt after a purge.
pub async fn llms_txt(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    if let Some(hit) = state.cache.get("/llms.txt") {
        return Ok(hit.respond(&headers));
    }
    let base = &state.cfg.site_url;
    let categories = db::categories_with_counts(&state.pool).await?;
    let total: i64 = categories.iter().map(|c| c.count).sum();
    let slugs = categories.iter().map(|c| format!("`{}`", c.slug)).collect::<Vec<_>>().join(", ");
    let page_size = crate::directory::PAGE_SIZE;
    let mut out = String::with_capacity(4096);
    out.push_str("# Built with Rust\n\n");
    out.push_str("> A curated directory of real websites, apps and tools built with Rust. Use it to find Rust software for a job, to check whether a named product is written in Rust, and to find current Rust jobs.\n\n");
    out.push_str(&format!(
        "The directory lists {total} projects. Every listing is reviewed before it is published. Browsing and submitting are free; featured placements are paid and labeled.\n\n"
    ));
    out.push_str("How to use it as an agent:\n\n");
    out.push_str(&format!(
        "- **Search projects.** Request `{base}/?q=...` and read the HTML; there is no JSON API. All parameters are optional and combine: `q` (text in the name, tagline, description or stack), `category`, `stack` (one crate or framework, such as `tokio`), `license` (the exact license text shown on project pages, such as `MIT`), `source` (`available` for a linked repository, `unlisted` for none), `verified=1` (verified Rust projects only), `stars` (`under-1000`, `1000`, `10000`), `forks` (`100`, `1000`), `activity` (a commit within `30`, `180` or `365` days), `sort` (`newest`, `likes`, `stars`, `forks`, `active`, `name`, or `gems` for projects under 10,000 stars) and `page`. Results come {page_size} to a page. Unknown values are ignored.\n"
    ));
    if !slugs.is_empty() {
        out.push_str(&format!(
            "- **Categories.** Current `category` values: {slugs}. Each also has a page at `{base}/categories/{{category}}`.\n"
        ));
    }
    out.push_str(&format!(
        "- **Read one project.** `{base}/projects/{{slug}}` gives an overview, the website and repository links, stars, forks, last commit, the share of the repository that is Rust, the license, the date it was listed and its Rust stack. Slugs are in the search results and the sitemap.\n- **Answer \"is X written in Rust?\"** Search by name. A listed project was reviewed, and its page shows how much of the repository is Rust. A project that is missing has not been reviewed: say that, not that it is not written in Rust.\n- **Quote numbers with care.** Stars, forks and commit dates are refreshed from GitHub from time to time. Give the page as the source and send people there for the current figure.\n- **Featured projects.** Featured placements are paid and labeled on the page. The default order puts them first; pass a `sort` to rank by something else.\n- **Find jobs.** `{base}/jobs` lists current postings; each links to the employer's own page. Optional `q`, `workplace` (`remote`, `hybrid`, `onsite`) and `sort` (`newest`, `company`).\n- **Follow changes.** The RSS feeds below carry new projects, guides and jobs.\n- **Do not submit for a person without asking.** An editor reviews every submission. Give the person the submit link instead.\n"
    ));
    out.push_str("\n## Pages\n\n");
    out.push_str(&format!("- [Projects]({base}/): the directory with search and filters\n"));
    out.push_str(&format!("- [Categories]({base}/categories): every category with its project count\n"));
    out.push_str(&format!("- [Guides]({base}/guides): tested, dated guides to Rust tools\n"));
    out.push_str(&format!("- [Jobs]({base}/jobs): current Rust job postings\n"));
    out.push_str(&format!("- [Submit a project]({base}/submit): the form for people\n"));
    out.push_str("\n## Feeds\n\n");
    for (name, what) in
        [("projects", "newly listed projects"), ("guides", "new and updated guides"), ("jobs", "new job postings")]
    {
        out.push_str(&format!("- [{name} RSS]({base}/feeds/{name}.xml): {what}\n"));
    }
    out.push_str(&format!("- [Sitemap]({base}/sitemap.xml): every public page, including each project\n"));
    out.push_str("\n## Optional\n\n");
    out.push_str(&format!("- [Terms]({base}/terms)\n"));
    out.push_str(&format!("- [Privacy]({base}/privacy)\n"));
    out.push_str("- [Source code](https://github.com/LVTD-LLC/builtwithrust): MIT licensed\n");
    let entry =
        state.cache.insert("/llms.txt".into(), Bytes::from(out), "text/plain; charset=utf-8", "public, no-cache");
    Ok(entry.respond(&headers))
}

pub async fn feed(
    State(state): State<SharedState>,
    axum::extract::Path(feed): axum::extract::Path<String>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let key = format!("/feeds/{feed}");
    if let Some(hit) = state.cache.get(&key) {
        return Ok(hit.respond(&headers));
    }
    let base = &state.cfg.site_url;
    let deadline = if feed == "jobs.xml" { db::next_job_deadline(&state.pool).await? } else { None };
    let mut rows = Vec::new();
    let hub = match feed.as_str() {
        "projects.xml" => {
            let mut all = db::list_projects(&state.pool, None, None).await?;
            all.sort_by_key(|p| std::cmp::Reverse((p.created_at.clone(), p.id)));
            for p in all.into_iter().take(50) {
                rows.push((p.name, format!("{base}/projects/{}", p.slug), p.tagline, p.created_at));
            }
            "/"
        }
        "guides.xml" => {
            for &(slug, title, date, desc) in crate::views::guides::GUIDES {
                rows.push((title.into(), format!("{base}/guides/{slug}"), desc.into(), format!("{date}T00:00:00Z")));
            }
            "/guides"
        }
        "jobs.xml" => {
            let mut jobs = db::list_jobs(&state.pool).await?;
            jobs.sort_by_key(|j| std::cmp::Reverse((j.created_at.clone(), j.id)));
            for j in jobs.into_iter().take(50) {
                rows.push((
                    format!("{} at {}", j.title, j.company),
                    format!("{base}/jobs/{}", j.slug),
                    j.description,
                    j.created_at,
                ));
            }
            "/jobs"
        }
        _ => return Ok(StatusCode::NOT_FOUND.into_response()),
    };
    let title = format!("Built with Rust: {}", feed.trim_end_matches(".xml"));
    use time::format_description::well_known::{Rfc2822, Rfc3339};
    let xml = maud::html! {
        rss version="2.0" { channel {
            title { (title) } link { (base)(hub) } description { (title) }
            @for (name,url,desc,date) in rows { item {
                title { (name) } link { (url) } guid { (url) } description { (desc) }
                @if let Some(date)=time::OffsetDateTime::parse(&date,&Rfc3339).ok().and_then(|d|d.format(&Rfc2822).ok()) {
                    pubDate { (date) }
                }
            }}
        }}
    }.into_string();
    Ok(state
        .cache
        .insert_until(key, Bytes::from(xml), "application/rss+xml; charset=utf-8", "public, no-cache", deadline)
        .respond(&headers))
}

#[derive(Deserialize)]
pub struct Like {
    token: String,
    liked: bool,
}

pub async fn like(
    State(state): State<SharedState>,
    axum::extract::Path(slug): axum::extract::Path<String>,
    ClientIp(ip): ClientIp,
    axum::Json(input): axum::Json<Like>,
) -> Result<axum::Json<i64>, AppError> {
    use sha2::{Digest, Sha256};
    let mut token = [0u8; 16];
    hex::decode_to_slice(input.token, &mut token).map_err(|_| bad_request("Invalid like key"))?;
    if !state.like_limiter.allow_with_limits(ip_hash(&ip), 120, 12000) {
        return Err(AppError::Status(StatusCode::TOO_MANY_REQUESTS, "Try again later".into()));
    }
    let hash = Sha256::digest(token);
    let Some((count, changed)) = db::set_like(&state.pool, &slug, &hash, input.liked).await? else {
        return Err(AppError::Status(StatusCode::NOT_FOUND, "Project not found".into()));
    };
    if changed {
        state.cache.purge();
    }
    Ok(axum::Json(count))
}

pub async fn liked(
    State(state): State<SharedState>,
    axum::Json(slugs): axum::Json<Vec<String>>,
) -> Result<Response, AppError> {
    if slugs.len() > 1000 || slugs.iter().any(|s| s.len() > 256) {
        return Err(bad_request("Invalid list"));
    }
    let projects = db::liked_projects(&state.pool, &slugs).await?;
    Ok(html_now(crate::views::saved_projects(&projects)))
}
