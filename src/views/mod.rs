//! HTML templates (maud, compile-time checked). `layout` wraps every page.

mod bottom_context;
pub mod developer_guide;
pub mod difftastic_guide;
pub mod discord_context;
pub mod disk_guide;
pub mod document_guide;
pub mod dust_context;
pub mod editor_guide;
pub mod fclones_guide;
pub mod file_server_guide;
pub mod frameworks_guide;
pub mod frontend_guide;
pub mod games_guide;
pub mod git_guide;
pub mod gui_guide;
pub mod guides;
pub mod hurl_guide;
pub mod jobs;
pub mod jujutsu_context;
pub mod language_share;
pub mod lrclib_context;
pub mod neothesia_context;
pub mod niri_context;
pub mod pages;
pub mod pingora_context;
pub mod polars_csv_guide;
pub mod popular_apps;
pub mod presentation_guide;
pub mod project;
pub mod pueue_guide;
pub mod python_guide;
pub mod qsv_guide;
pub mod regreet_context;
pub mod rewrites_guide;
pub mod ripgrep_guide;
pub mod rustic_guide;
pub mod rustpad_context;
pub mod rustscan_context;
pub mod rustup_context;
pub mod self_hosted_guide;
pub mod shadowsocks_context;
pub mod spanish_guide;
pub mod spotify_context;
pub mod starship_context;
pub mod tauri_context;
pub mod terminal_guide;
pub mod typst_context;
pub mod uv_guide;
pub mod vaultwarden_guide;
pub mod websites_guide;
pub mod windows_guide;
pub mod winit_context;
pub mod zed_context;
pub mod zola_context;

use crate::AppState;
use crate::db::Project;
use maud::{DOCTYPE, Markup, PreEscaped, html};

pub struct Page<'a> {
    pub title: &'a str,
    pub description: &'a str,
    /// Path (starting with `/`) used for the canonical URL.
    pub path: &'a str,
    pub body: Markup,
}

pub fn layout(state: &AppState, page: Page<'_>) -> Markup {
    let canonical = format!("{}{}", state.cfg.site_url, page.path);
    let full_title = if page.path == "/" {
        "Built with Rust — websites, apps and tools made with Rust".to_string()
    } else {
        format!("{} — Built with Rust", page.title)
    };
    let (image_asset, image_alt) = match page.path {
        "/guides/rust-python-tools" => (
            "python-tools.png",
            "uv manages environments, Ruff checks source, Polars processes data. Choose one layer to change.",
        ),
        "/guides/rust-terminal-tools" => (
            "terminal-tools.png",
            "Alacritty for the terminal window, Nushell for structured data, Atuin for command history, Yazi for file browsing.",
        ),
        "/guides/zed-vs-lapce" => (
            "editor-choice.png",
            "Zed vs Lapce: choose by workflow. Compare language support, remote development and collaboration with a reversible trial.",
        ),
        _ => (
            "brand/directory-card.png",
            "See what ships with Rust. The Built with Rust crab on a stack of catalog folders.",
        ),
    };
    let (image_url, image_alt) = if page.path.starts_with("/projects/") {
        (format!("{canonical}/card.png"), page.title)
    } else {
        (format!("{}{}", state.cfg.site_url, state.asset_url(image_asset)), image_alt)
    };
    // Pages under /es/ are in Spanish; the shared header and footer stay in English.
    let spanish = page.path.starts_with("/es/");
    html! {
        (DOCTYPE)
        html lang=(if spanish { "es" } else { "en" }) {
            head {
                meta charset="utf-8"; @for name in ["projects","guides","jobs"] { link rel="alternate" type="application/rss+xml" title=(format!("Built with Rust: {name}")) href=(format!("/feeds/{name}.xml")); }
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (full_title) }
                meta name="description" content=(page.description);
                link rel="canonical" href=(canonical);
                link rel="icon" type="image/png" sizes="32x32" href=(state.asset_url("favicon-32.png"));
                link rel="apple-touch-icon" sizes="180x180" href=(state.asset_url("apple-touch-icon.png"));
                link rel="icon" sizes="any" href=(state.asset_url("favicon.svg")) type="image/svg+xml";
                link rel="stylesheet" href=(state.asset_url("style.css"));
                meta property="og:title" content=(full_title);
                meta property="og:description" content=(page.description);
                meta property="og:url" content=(canonical);
                meta property="og:type" content=(if matches!(page.path, "/guides/rust-python-tools" | "/guides/rust-terminal-tools" | "/guides/zed-vs-lapce" | "/guides/hurl-http-tests" | "/guides/difftastic-vs-git-diff" | "/guides/qsv-csv-validation" | "/guides/rustic-backup-restore" | "/guides/polars-csv-schema-inference" | "/guides/dufs-vs-miniserve" | "/guides/pueue-task-queue" | "/guides/uv-lock-check-vs-sync" | "/guides/fclones-duplicate-cleanup" | "/guides/vaultwarden-backup-restore" | "/guides/ripgrep-hidden-ignored-files" | "/guides/self-hosted-rust-apps" | "/guides/rust-apps-for-windows" | "/guides/rust-gui-frameworks" | "/guides/rust-frontend-frameworks" | "/guides/apps-rewritten-in-rust" | spanish_guide::PATH) { "article" } else { "website" });
                meta property="og:site_name" content="Built with Rust";
                meta property="og:image" content=(image_url);
                meta property="og:image:type" content="image/png";
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content=(image_alt);
                meta name="twitter:card" content="summary_large_image";
                meta name="twitter:image" content=(image_url);
                meta name="twitter:image:alt" content=(image_alt);
                @if let Some(dsn) = &state.cfg.sentry_dsn {
                    meta name="sentry-dsn" content=(dsn);
                    meta name="sentry-environment" content=(&state.cfg.sentry_environment);
                    meta name="sentry-release" content=(crate::monitoring::RELEASE);
                    script defer src=(state.asset_url("monitoring.js")) {}
                }
                // Apply the saved theme before first paint to avoid a flash.
                script { (PreEscaped(THEME_BOOT)) }
                script defer src=(state.asset_url("likes.js")) {}
                @if page.path == "/liked" { meta name="robots" content="noindex"; }
                @if let Some(ph) = state.posthog.config() {
                    script { (PreEscaped(posthog_snippet(&ph.key, &ph.host, &state.cfg.site_url))) }
                }
            }
            body {
                header class="site-header" lang=[spanish.then_some("en")] {
                    div class="container header-inner" {
                        (brand_link(state))
                        nav class="nav" aria-label="Main navigation" {
                            a href="/" { "Projects" }
                            a href="/guides" { "Guides" }
                            a href="/jobs" { "Jobs" }
                            a href="/liked" id="liked-nav" hidden { "Liked" }
                        }
                        div class="header-actions" {
                            form class="search-mini" action="/" method="get" role="search" {
                                input type="search" name="q" placeholder="Search" aria-label="Search projects";
                            }
                            button class="icon-btn" id="theme-toggle" type="button" aria-label="Toggle theme" {
                                (sun_icon()) (moon_icon())
                            }
                            a class="btn btn-primary" href="/submit" { "Submit" }
                        }
                    }
                }
                main class="container" { (page.body) }
                footer class="site-footer" lang=[spanish.then_some("en")] {
                    div class="container footer-inner" {
                        div {
                            (brand_link(state))
                            p class="muted" { "A curated directory of websites, apps and tools built with Rust. Itself built with Rust." }
                        }
                        nav class="footer-links" aria-label="Explore" {
                            h2 { "Explore" }
                            a href="/" { "Projects" }
                            a href="/guides" { "Guides" }
                            a href="/categories" { "Categories" }
                            a href="/jobs" { "Jobs" }
                        }
                        nav class="footer-links" aria-label="Contribute" {
                            h2 { "Contribute" }
                            @for name in ["Projects","Guides","Jobs"] { a href=(format!("/feeds/{}.xml",name.to_lowercase())) { (name) " RSS" } }
                            a href="/submit" { "Submit a project" }
                            a href="https://github.com/LVTD-LLC/builtwithrust" rel="noopener" { "View source ↗" }
                        }
                    }
                    div class="container footer-bottom" {
                        span { "© " (time::OffsetDateTime::now_utc().year()) " LVTD, LLC" }
                        @if let Some(count) = state.posthog.recent_views() {
                            span class="traffic-count" title="Pageviews measured by PostHog" { (count) " " (if count == 1 { "view" } else { "views" }) " in the last 24 hours" }
                        }
                        a href="/privacy" { "Privacy" }
                        a href="/terms" { "Terms" }
                        a href="/llms.txt" { "llms.txt" }

                    }
                }
                script { (PreEscaped(THEME_TOGGLE)) }
            }
        }
    }
}

const THEME_BOOT: &str = r#"(function(){try{var t=localStorage.getItem('theme');if(t==='dark'||(!t&&matchMedia('(prefers-color-scheme: dark)').matches))document.documentElement.dataset.theme='dark';}catch(e){}})();"#;

const THEME_TOGGLE: &str = r#"document.getElementById('theme-toggle').addEventListener('click',function(){var d=document.documentElement.dataset.theme==='dark';document.documentElement.dataset.theme=d?'light':'dark';try{localStorage.setItem('theme',d?'light':'dark')}catch(e){}});"#;

#[test]
fn proxy_only_production_us_browser_traffic() {
    let us = "https://us.i.posthog.com";
    let site = "https://builtwithrust.com";
    let snippet = posthog_snippet("test", us, site);
    assert!(snippet.contains("api_host:'https://e.builtwithrust.com',ui_host:'https://us.posthog.com'"));
    assert!(posthog_snippet("test", us, "http://localhost").contains("api_host:'https://us.i.posthog.com'"));
    assert!(!posthog_snippet("test", "https://eu.i.posthog.com", site).contains("e.builtwithrust.com"));
}

fn posthog_snippet(key: &str, host: &str, site: &str) -> String {
    let (host, ui) = if site == "https://builtwithrust.com" && host.trim_end_matches('/') == "https://us.i.posthog.com"
    {
        ("https://e.builtwithrust.com", "ui_host:'https://us.posthog.com',")
    } else {
        (host, "")
    };
    format!(
        r#"!function(t,e){{var o,n,p,r;e.__SV||(window.posthog=e,e._i=[],e.init=function(i,s,a){{function g(t,e){{var o=e.split(".");2==o.length&&(t=t[o[0]],e=o[1]),t[e]=function(){{t.push([e].concat(Array.prototype.slice.call(arguments,0)))}}}}(p=t.createElement("script")).type="text/javascript",p.crossOrigin="anonymous",p.async=!0,p.src=s.api_host.replace(".i.posthog.com","-assets.i.posthog.com")+"/static/array.js",(r=t.getElementsByTagName("script")[0]).parentNode.insertBefore(p,r);var u=e;for(void 0!==a?u=e[a]=[]:a="posthog",u.people=u.people||[],u.toString=function(t){{var e="posthog";return"posthog"!==a&&(e+="."+a),t||(e+=" (stub)"),e}},u.people.toString=function(){{return u.toString(1)+".people (stub)"}},o="init capture register register_once register_for_session unregister unregister_for_session getFeatureFlag getFeatureFlagPayload isFeatureEnabled reloadFeatureFlags updateEarlyAccessFeatureEnrollment getEarlyAccessFeatures on onFeatureFlags onSessionId getSurveys getActiveMatchingSurveys renderSurvey canRenderSurvey identify setPersonProperties group resetGroups setPersonPropertiesForFlags resetPersonPropertiesForFlags setGroupPropertiesForFlags resetGroupPropertiesForFlags reset get_distinct_id getGroups get_session_id get_session_replay_url alias set_config startSessionRecording stopSessionRecording sessionRecordingStarted captureException loadToolbar get_property getSessionProperty createPersonProfile opt_in_capturing opt_out_capturing has_opted_in_capturing has_opted_out_capturing clear_opt_in_out_capturing debug getPageViewId captureTraceFeedback captureTraceMetric".split(" "),n=0;n<o.length;n++)g(u,o[n]);e._i.push([i,s,a])}},e.__SV=1)}}(document,window.posthog||[]);
posthog.init('{key}',{{api_host:'{host}',{ui}defaults:'2025-05-24',person_profiles:'identified_only'}});"#
    )
}

// ---------------------------------------------------------------------------
// Shared components
// ---------------------------------------------------------------------------

pub fn project_card(p: &Project) -> Markup {
    html! {
        a class={ "card" @if p.is_featured() { " card-featured" } } href={ "/projects/" (p.slug) }
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(p.slug)
            data-ph-capture-attribute-bwr-surface="project_card"
            data-ph-capture-attribute-bwr-schema="1" {
            div class="card-head" {
                img class="logo" src=(p.logo()) alt="" width="32" height="32" loading="lazy" decoding="async";
                h3 { (p.name) }
                @if p.is_verified() { span class="badge-verified" title="Verified: confirmed built with Rust" { (check_icon()) } }
                @if p.is_featured() { span class="pill pill-featured" { "Featured" } }
            }
            p class="tagline" { (p.tagline) }
            ul class="stats" {
                li { span { (star_icon()) "Stars" } span class="leader" {} span class="value" { (format_stars(p.stars)) } }
                @if let Some(forks) = p.forks {
                    li { span { (fork_icon()) "Forks" } span class="leader" {} span class="value" { (format_stars(Some(forks))) } }
                }
                @if let Some(date) = p.last_commit_date() {
                    li { span { (commit_icon()) "Last commit" } span class="leader" {} span class="value" { (date) } }
                }
                li { span { (scale_icon()) "License" } span class="leader" {} span class="value" { (p.license.as_deref().unwrap_or("Unknown")) } }
                li { span { (folder_icon()) "Category" } span class="leader" {} span class="value" { (p.category_name.as_deref().unwrap_or("—")) } }
            }
            @let stack = p.stack_list();
            @if !stack.is_empty() {
                div class="pills" {
                    @for s in stack.iter().take(4) { span class="pill" { (s) } }
                }
            }
        }
    }
}

pub fn project_grid(projects: &[Project]) -> Markup {
    html! {
        @if projects.is_empty() {
            p class="empty" { "Nothing here yet." }
        } @else {
            div class="grid" { @for p in projects { div class="project-tile" { (project_card(p)) (like_button(p)) } } }
        }
    }
}

pub fn format_stars(stars: Option<i64>) -> String {
    match stars {
        None => "—".to_string(),
        Some(n) if n >= 1000 => {
            let k = n as f64 / 1000.0;
            if k >= 100.0 { format!("{k:.0}k") } else { format!("{k:.1}k") }
        }
        Some(n) => n.to_string(),
    }
}

fn brand_link(state: &AppState) -> Markup {
    html! {
        a class="brand" href="/" aria-label="Built with Rust" {
            img class="wordmark-light" src=(state.asset_url("brand/wordmark-ink.svg")) alt="" width="162" height="30";
            img class="wordmark-dark" src=(state.asset_url("brand/wordmark-cream.svg")) alt="" width="162" height="30";
        }
    }
}

pub fn check_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" { path d="M12 2l2.4 2.1 3.1-.5 1 3 2.9 1.3-.6 3.1L22 13.5l-1.9 2.6.3 3.1-3.1.9-1.6 2.7L12 21.6l-3.7 1.2-1.6-2.7-3.1-.9.3-3.1L2 13.5l1.2-2.5-.6-3.1L5.5 6.6l1-3 3.1.5L12 2zm-1.2 13.4l5.6-5.6-1.4-1.4-4.2 4.2-2-2-1.4 1.4 3.4 3.4z"; } }
}
pub fn star_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true" { path d="M12 3l2.8 5.7 6.2.9-4.5 4.4 1.1 6.2L12 17.3 6.4 20.2l1.1-6.2L3 9.6l6.2-.9L12 3z"; } }
}
// SVG children need explicit closing tags (`{}`): the HTML parser nests anything
// after an unclosed SVG element inside it, where it is not drawn.
pub fn fork_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" { circle cx="6" cy="5" r="2" {} circle cx="18" cy="5" r="2" {} circle cx="12" cy="19" r="2" {} path d="M6 7v2a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V7M12 12v5" {} } }
}
pub fn commit_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" { circle cx="12" cy="12" r="3.5" {} path d="M2 12h6.5M15.5 12H22" {} } }
}
pub fn scale_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" { path d="M12 3v18M4 7h16M6 7l-3 7a3 3 0 0 0 6 0L6 7zM18 7l-3 7a3 3 0 0 0 6 0l-3-7"; } }
}
pub fn folder_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true" { path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6z"; } }
}
pub fn sun_icon() -> Markup {
    html! { svg class="icon icon-sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" { circle cx="12" cy="12" r="4" {} path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" {} } }
}
pub fn moon_icon() -> Markup {
    html! { svg class="icon icon-moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true" { path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"; } }
}
pub fn external_icon() -> Markup {
    html! { svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" { path d="M14 4h6v6M20 4l-9 9M19 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1h5"; } }
}
mod csv_discovery;
mod design_guide;

fn like_button(p: &Project) -> Markup {
    html! {
        button type="button" class="like-btn" data-like=(p.slug) aria-pressed="false"
            aria-label={ "Like " (p.name) } title="Like and save in this browser" disabled {
            svg viewBox="0 0 24 24" width="17" height="17" aria-hidden="true" stroke="currentColor" stroke-width="2" fill="none" {
                path d="M12 21 3.5 12.5C-2 6 6 0 12 6 18 0 26 6 20.5 12.5Z" {}
            }
            span { (p.likes) }
        }
    }
}

pub fn saved_projects(projects: &[Project]) -> Markup {
    html! {
        @for (rank,p) in projects.iter().enumerate() {
            li class="saved-row" data-rank=(rank) data-name=(p.name) data-stars=(p.stars.unwrap_or(-1)) {
                a href={ "/projects/" (p.slug) }
                    data-ph-capture-attribute-bwr-action="project_open"
                    data-ph-capture-attribute-bwr-project=(p.slug)
                    data-ph-capture-attribute-bwr-surface="liked"
                    data-ph-capture-attribute-bwr-schema="1" {
                    img class="logo" src=(p.logo()) alt="" width="44" height="44" loading="lazy";
                    div {
                        h2 {
                            (p.name)
                            @if p.is_verified() { span class="badge-verified" title="Verified" { (check_icon()) } }
                        }
                        p { (p.tagline) }
                        div class="saved-meta" {
                            @if let Some(category) = &p.category_name { span { (category) } }
                            @if p.stars.is_some() { span title="GitHub stars" { (star_icon()) (format_stars(p.stars)) } }
                        }
                    }
                }
                (like_button(p))
            }
        }
    }
}
