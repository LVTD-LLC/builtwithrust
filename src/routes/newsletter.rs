use super::{html_now, ip_hash, page};
use crate::{SharedState, config::TurnstileConfig, views::pages as v};
use axum::{
    extract::{Form, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use maud::html;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Deserialize)]
pub struct Signup {
    #[serde(default)]
    email: String,
    #[serde(default)]
    website: String,
    #[serde(default, rename = "cf-turnstile-response")]
    turnstile: String,
}

enum Check {
    Passed,
    Failed,
    Unavailable,
}

/// Server-side Turnstile check. Only `success: true` with our action and hostname passes:
/// siteverify answers HTTP 200 for rejected tokens too, so the status code proves nothing.
async fn verify_turnstile(state: &SharedState, cfg: &TurnstileConfig, token: &str, ip: Option<&str>) -> Check {
    if token.is_empty() || token.len() > 2048 {
        return Check::Failed;
    }
    let mut form = vec![("secret", cfg.secret_key.as_str()), ("response", token)];
    if let Some(ip) = ip {
        form.push(("remoteip", ip));
    }
    let result = state.http.post(&cfg.verify_url).timeout(Duration::from_secs(5)).form(&form).send().await;
    let Ok(body) = (match result {
        Ok(response) if response.status().is_success() => response.json::<Value>().await,
        _ => return Check::Unavailable,
    }) else {
        return Check::Unavailable;
    };
    let host = reqwest::Url::parse(&state.cfg.site_url).ok().and_then(|u| u.host_str().map(str::to_owned));
    let passed = body.get("success").and_then(Value::as_bool) == Some(true)
        && body.get("action").and_then(Value::as_str) == Some("newsletter")
        && body.get("hostname").and_then(Value::as_str).is_some_and(|h| Some(h) == host.as_deref());
    if passed { Check::Passed } else { Check::Failed }
}

fn form_response(state: &SharedState, status: StatusCode, error: Option<&str>, email: &str) -> Response {
    let mut response = html_now(page(
        state,
        "Newsletter",
        "Weekly Rust news and projects.",
        "/newsletter",
        match &state.cfg.newsletter {
            Some(cfg) => v::newsletter_form(cfg, error, email),
            None => {
                html! { section class="page narrow" { h1 { "Newsletter" } @if let Some(error) = error { p class="alert" role="alert" { (error) } } } }
            }
        },
    ));
    *response.status_mut() = status;
    response
}

pub async fn form(State(state): State<SharedState>) -> Response {
    if state.cfg.newsletter.is_none() {
        return form_response(
            &state,
            StatusCode::SERVICE_UNAVAILABLE,
            Some("Signup is temporarily unavailable. Please try again later."),
            "",
        );
    }
    form_response(&state, StatusCode::OK, None, "")
}

fn success() -> Response {
    let mut response = Redirect::to("/newsletter/thanks").into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Server-side funnel event. Never includes the email address.
fn track(state: &SharedState, ip: &str, headers: &HeaderMap, outcome: &str) {
    let source = headers
        .get(header::REFERER)
        .and_then(|v| v.to_str().ok())
        .and_then(|r| reqwest::Url::parse(r).ok())
        .map(|u| u.path().to_owned());
    state.posthog.capture(
        "newsletter_signup",
        &format!("anon-{}", ip_hash(ip)),
        json!({"outcome": outcome, "source_path": source, "$process_person_profile": false}),
    );
}

pub async fn subscribe(State(state): State<SharedState>, headers: HeaderMap, Form(input): Form<Signup>) -> Response {
    // Browsers send Origin on same-origin POST forms. No per-visitor token in cached HTML.
    let expected = reqwest::Url::parse(&state.cfg.site_url).ok().map(|u| u.origin().ascii_serialization());
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if origin.is_none() || origin != expected.as_deref() {
        return form_response(&state, StatusCode::FORBIDDEN, Some("Please submit the form from this website."), "");
    }
    let Some(cfg) = &state.cfg.newsletter else {
        return form_response(
            &state,
            StatusCode::SERVICE_UNAVAILABLE,
            Some("Signup is temporarily unavailable. Please try again later."),
            "",
        );
    };
    // CapRover overwrites X-Real-IP; don't trust visitor-supplied CF/X-Forwarded-For headers.
    // The application port must remain private behind that proxy.
    let real_ip = headers.get("x-real-ip").and_then(|v| v.to_str().ok());
    let ip = real_ip.unwrap_or("unknown");
    if !input.website.is_empty() {
        track(&state, ip, &headers, "honeypot");
        return success();
    }
    let email = input.email.trim();
    let valid = email.len() <= 254
        && !email.contains(char::is_whitespace)
        && !email.chars().any(char::is_control)
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && local.len() <= 64
                && !domain.contains('@')
                && domain.split('.').count() >= 2
                && domain.split('.').all(|label| !label.is_empty())
        });
    if !valid {
        track(&state, ip, &headers, "invalid_email");
        return form_response(
            &state,
            StatusCode::UNPROCESSABLE_ENTITY,
            Some("Please enter a valid email address."),
            email,
        );
    }
    if let Some(turnstile) = &cfg.turnstile {
        match verify_turnstile(&state, turnstile, input.turnstile.trim(), real_ip).await {
            Check::Passed => {}
            Check::Failed => {
                track(&state, ip, &headers, "bot_check_failed");
                return form_response(
                    &state,
                    StatusCode::FORBIDDEN,
                    Some("We couldn't confirm you're human. Please try again."),
                    email,
                );
            }
            Check::Unavailable => {
                tracing::warn!("newsletter turnstile verification unavailable");
                track(&state, ip, &headers, "bot_check_unavailable");
                return form_response(
                    &state,
                    StatusCode::SERVICE_UNAVAILABLE,
                    Some("Signup is temporarily unavailable. Please try again shortly."),
                    email,
                );
            }
        }
    }
    if !state.signup_limiter.allow(ip_hash(ip)) {
        track(&state, ip, &headers, "rate_limited");
        let mut response = form_response(
            &state,
            StatusCode::TOO_MANY_REQUESTS,
            Some("Too many signup attempts. Please try again in an hour."),
            email,
        );
        response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("3600"));
        return response;
    }
    let result = state
        .http
        .post(format!("{}/api/public/subscription", cfg.url))
        .timeout(Duration::from_secs(8))
        .json(&json!({"email": email, "name": "", "list_uuids": [&cfg.list_uuid]}))
        .send()
        .await;
    if let Ok(response) = result
        && response.status().is_success()
        && let Ok(body) = response.json::<Value>().await
        && body.pointer("/data/has_optin").and_then(Value::as_bool).is_some()
    {
        track(&state, ip, &headers, "subscribed");
        return success();
    }
    // Never log email, provider body or an exception containing request details.
    tracing::warn!("newsletter signup provider unavailable");
    track(&state, ip, &headers, "provider_error");
    form_response(
        &state,
        StatusCode::SERVICE_UNAVAILABLE,
        Some("We couldn't send your confirmation email. Please try again shortly."),
        email,
    )
}

pub async fn thanks(State(state): State<SharedState>) -> Response {
    html_now(page(
        &state,
        "Check your inbox",
        "Confirm your newsletter subscription.",
        "/newsletter/thanks",
        html! {
            section class="page narrow" {
                h1 { "Check your inbox" }
                p class="lede" { "If your address needs confirmation, you'll receive an email with a link to join. Already subscribed? You're all set." }
                a class="btn" href="/" { "Back to the directory" }
            }
        },
    ))
}
