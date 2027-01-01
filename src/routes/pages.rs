//! Public HTML pages. Everything here is read-only and cached.

use super::{AppError, cached_html, html_now, page};
use crate::SharedState;
use crate::db;
use crate::views::pages as v;
use crate::views::project as vp;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

pub async fn home(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Query(mut browse): Query<crate::directory::Browse>,
) -> Result<Response, AppError> {
    browse.normalize();
    if !browse.is_default() {
        return Ok(html_now(directory_page(&state, &browse, "/").await?));
    }
    cached_html(&state, &headers, "/".into(), || directory_page(&state, &browse, "/")).await
}

const FRAMEWORKS_DESCRIPTION: &str = "Rust frameworks for web apps, desktop and mobile apps and games: what each one is for, what you write in it, what it is built on and its latest release.";

const WEBSITES_DESCRIPTION: &str = "Real websites that use Rust, from crates.io and Docs.rs to Redlib: which part of each one is Rust, what it is built with and where to read the source code.";

const GAMES_DESCRIPTION: &str = "Open-source games written in Rust, Rust rewrites of Cave Story and Minecraft, and emulators, with each repository's Rust share and latest release.";

async fn directory_page(
    state: &SharedState,
    browse: &crate::directory::Browse,
    path: &str,
) -> Result<maud::Markup, AppError> {
    let mut projects = db::list_projects(&state.pool, None, None).await?;
    let total = projects.len() as i64;
    let facets = crate::directory::Facets::from_projects(&projects);
    let categories = db::categories_with_counts(&state.pool).await?;
    browse.apply(&mut projects);
    let is_landing = path == "/";
    if is_landing && browse.sort.is_empty() {
        projects.sort_by_cached_key(|p| std::cmp::Reverse((p.is_featured(), p.created_at.clone(), p.id)));
    }
    if !browse.q.is_empty() {
        state.posthog.capture("search", "server", serde_json::json!({ "query": browse.q, "results": projects.len() }));
    }
    let active = categories.iter().find(|c| c.slug == browse.category);
    let show_guide = path == "/categories/developer-tools"
        && *browse == crate::directory::Browse { category: "developer-tools".into(), ..Default::default() };
    let show_games_guide = path == "/categories/games"
        && *browse == crate::directory::Browse { category: "games".into(), ..Default::default() };
    let show_frameworks_guide = path == "/categories/frameworks"
        && *browse == crate::directory::Browse { category: "frameworks".into(), ..Default::default() };
    let show_websites_guide = path == "/categories/websites"
        && *browse == crate::directory::Browse { category: "websites".into(), ..Default::default() };
    let body = v::home(v::HomeData {
        show_music_tasks: path == "/categories/music-and-audio"
            && *browse == crate::directory::Browse { category: "music-and-audio".into(), ..Default::default() },
        developer_guide_site_url: show_guide.then_some(state.cfg.site_url.as_str()),
        data_guide_site_url: (path == "/categories/data-and-ai"
            && *browse == crate::directory::Browse { category: "data-and-ai".into(), ..Default::default() })
        .then_some(state.cfg.site_url.as_str()),
        database_guide_site_url: (path == "/categories/databases-search"
            && *browse == crate::directory::Browse { category: "databases-search".into(), ..Default::default() })
        .then_some(state.cfg.site_url.as_str()),
        infrastructure_guide_site_url: (path == "/categories/infrastructure"
            && *browse == crate::directory::Browse { category: "infrastructure".into(), ..Default::default() })
        .then_some(state.cfg.site_url.as_str()),
        design_guide_site_url: (path == "/categories/design"
            && *browse == crate::directory::Browse { category: "design".into(), ..Default::default() })
        .then_some(state.cfg.site_url.as_str()),
        document_guide_site_url: (path == "/categories/productivity"
            && *browse == crate::directory::Browse { category: "productivity".into(), ..Default::default() })
        .then_some(state.cfg.site_url.as_str()),
        games_guide_site_url: show_games_guide.then_some(state.cfg.site_url.as_str()),
        frameworks_guide_site_url: show_frameworks_guide.then_some(state.cfg.site_url.as_str()),
        websites_guide_site_url: show_websites_guide.then_some(state.cfg.site_url.as_str()),
        path,
        is_landing,
        projects: &projects,
        categories: &categories,
        total,
        newsletter: state.cfg.newsletter.as_ref(),
        query: (!browse.q.is_empty()).then_some(browse.q.as_str()),
        active_category: active,
        browse,
        facets: &facets,
    });
    let heading = active.map(|c| v::category_heading(&c.slug, &c.name));
    let title = if show_games_guide {
        "Games made with Rust"
    } else if show_frameworks_guide {
        "Rust frameworks for web, desktop and games"
    } else if show_websites_guide {
        "Websites built in Rust: real examples"
    } else {
        heading.as_deref().unwrap_or("Explore projects")
    };
    let description = if show_games_guide {
        GAMES_DESCRIPTION.to_string()
    } else if show_frameworks_guide {
        FRAMEWORKS_DESCRIPTION.to_string()
    } else if show_websites_guide {
        WEBSITES_DESCRIPTION.to_string()
    } else {
        heading.as_deref().map_or_else(
        || "Discover websites, apps and tools built with Rust.".to_string(),
        |h| format!("{h}. Compare projects, GitHub stars, licenses and crates, then visit their websites or source repositories."),
        )
    };
    // Paginated catalog pages are distinct documents, not duplicates of page one.
    let canonical = if browse.page_number(projects.len()) > 1 && !browse.page_url(path, 1).contains('?') {
        format!("{path}?page={}", browse.page_number(projects.len()))
    } else {
        path.to_string()
    };
    Ok(page(state, title, &description, &canonical, body))
}

pub async fn categories(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/categories".into(), || async {
        let cats = db::categories_with_counts(&state.pool).await?;
        Ok(page(&state, "Categories", "Browse Rust-built projects by category.", "/categories", v::categories(&cats)))
    })
    .await
}

pub async fn guides(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides".into(), || async {
        Ok(page(
            &state,
            "Rust tool guides",
            "Research-backed guides to Rust-powered tools. Compare workflows, run practical checks and choose an application by the job you need to do.",
            "/guides",
            crate::views::guides::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn polars_csv_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/polars-csv-schema-inference".into(), || async {
        Ok(page(
            &state,
            "Polars CSV schema: preserve IDs",
            "Keep leading-zero IDs and late mixed values in Polars CSV imports. Run a disposable Python exercise with schema_overrides and inference controls.",
            "/guides/polars-csv-schema-inference",
            crate::views::polars_csv_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn rewrites_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/apps-rewritten-in-rust".into(), || async {
        Ok(page(
            &state,
            crate::views::rewrites_guide::TITLE,
            crate::views::rewrites_guide::DESCRIPTION,
            "/guides/apps-rewritten-in-rust",
            crate::views::rewrites_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn frontend_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/rust-frontend-frameworks".into(), || async {
        Ok(page(
            &state,
            crate::views::frontend_guide::TITLE,
            crate::views::frontend_guide::DESCRIPTION,
            "/guides/rust-frontend-frameworks",
            crate::views::frontend_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn gui_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/rust-gui-frameworks".into(), || async {
        Ok(page(
            &state,
            crate::views::gui_guide::TITLE,
            crate::views::gui_guide::DESCRIPTION,
            "/guides/rust-gui-frameworks",
            crate::views::gui_guide::body(&state.cfg.site_url, |id| state.asset_url(&format!("guides/gui/{id}.png"))),
        ))
    })
    .await
}

pub async fn windows_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/rust-apps-for-windows".into(), || async {
        Ok(page(
            &state,
            crate::views::windows_guide::TITLE,
            crate::views::windows_guide::DESCRIPTION,
            "/guides/rust-apps-for-windows",
            crate::views::windows_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn spanish_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    use crate::views::spanish_guide::{DESCRIPTION, PATH, TITLE, body};
    cached_html(&state, &headers, PATH.into(), || async {
        Ok(page(&state, TITLE, DESCRIPTION, PATH, body(&state.cfg.site_url)))
    })
    .await
}

pub async fn self_hosted_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/self-hosted-rust-apps".into(), || async {
        Ok(page(
            &state,
            crate::views::self_hosted_guide::TITLE,
            "We measured 12 self-hosted servers written in Rust, idle and after a scripted task: 4 to 124 MB. Pick one by job and see what it needs.",
            "/guides/self-hosted-rust-apps",
            crate::views::self_hosted_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn vaultwarden_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/vaultwarden-backup-restore".into(), || async {
        Ok(page(
            &state,
            "Vaultwarden backup and restore: what to copy",
            "Copying db.sqlite3 alone lost every item in our Vaultwarden 1.37.5 test. Back up the database, attachments and rsa_key.pem, then check the restore.",
            "/guides/vaultwarden-backup-restore",
            crate::views::vaultwarden_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn fclones_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/fclones-duplicate-cleanup".into(), || async {
        Ok(page(
            &state,
            "fclones: control which duplicate survives",
            "fclones keeps the copy its report lists first. Use a disposable Linux lab to protect originals, quarantine duplicates and measure the space freed.",
            "/guides/fclones-duplicate-cleanup",
            crate::views::fclones_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn uv_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/uv-lock-check-vs-sync".into(), || async {
        Ok(page(
            &state,
            "uv lock --check vs uv sync: what each proves",
            "See what uv checks in pyproject.toml, uv.lock and .venv. Use an offline Python project to compare locked and frozen syncs before choosing a CI check.",
            "/guides/uv-lock-check-vs-sync",
            crate::views::uv_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn ripgrep_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/ripgrep-hidden-ignored-files".into(), || async {
        Ok(page(
            &state,
            "ripgrep: search hidden and ignored files",
            "Diagnose missing ripgrep matches with a disposable search tree. Compare hidden paths, ignore rules and binary detection before widening a search.",
            "/guides/ripgrep-hidden-ignored-files",
            crate::views::ripgrep_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn pueue_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/pueue-task-queue".into(), || async {
        Ok(page(
            &state,
            "Pueue task queue: verify success",
            "Check a Pueue task queue with six disposable tasks. Separate enqueue, completion and success, catch masked pipelines, and validate output files.",
            "/guides/pueue-task-queue",
            crate::views::pueue_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn file_server_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/dufs-vs-miniserve".into(), || async {
        Ok(page(
            &state,
            "Dufs vs miniserve: who can write?",
            "Compare Dufs vs miniserve permissions with a reproducible 14-check exercise. Choose by account rules, browser uploads and WebDAV writes.",
            "/guides/dufs-vs-miniserve",
            crate::views::file_server_guide::body(&state.cfg.site_url),
        ))
    }).await
}

pub async fn rustic_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/rustic-backup-restore".into(), || async {
        Ok(page(
            &state,
            "Rustic backup restore: verify the files",
            "Try a disposable rustic backup and restore exercise. Compare restored bytes, test a failed check and keep live backup repositories out of the trial.",
            "/guides/rustic-backup-restore",
            crate::views::rustic_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn qsv_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/qsv-csv-validation".into(), || async {
        Ok(page(
            &state,
            "qsv CSV validation: check before import",
            "Try qsv CSV validation with six reproducible cases. Check schema rules, quarantine files and exit codes before authorizing an import.",
            "/guides/qsv-csv-validation",
            crate::views::qsv_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn difftastic_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/difftastic-vs-git-diff".into(), || async {
        Ok(page(
            &state,
            "Difftastic vs git diff: keep both views",
            "Compare Difftastic vs git diff with four reproducible cases. Try syntax-aware review without global config, and keep a verified native patch workflow.",
            "/guides/difftastic-vs-git-diff",
            crate::views::difftastic_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn python_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/rust-python-tools".into(), || async {
        Ok(page(
            &state,
            "Rust Python tools: uv, Ruff and Polars",
            "Choose Rust-powered Python tools by task: uv for projects and dependencies, Ruff for linting and formatting, and Polars for DataFrame workloads.",
            "/guides/rust-python-tools",
            crate::views::python_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn terminal_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/rust-terminal-tools".into(), || async {
        Ok(page(
            &state,
            "Rust terminal tools: choose your next step",
            "Compare Alacritty, Nushell, Atuin and Yazi by task: terminal emulator, shell, history and file manager. Choose one change and test it in your workflow.",
            "/guides/rust-terminal-tools",
            crate::views::terminal_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn editor_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/zed-vs-lapce".into(), || async {
        Ok(page(
            &state,
            "Zed vs Lapce: choose by workflow",
            "Compare Zed and Lapce by language support, remote development and collaboration. Use a reversible trial to choose a Rust-built editor.",
            "/guides/zed-vs-lapce",
            crate::views::editor_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn hurl_guide(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/guides/hurl-http-tests".into(), || async {
        Ok(page(
            &state,
            "Hurl HTTP tests: catch a false green",
            "Try Hurl with a local HTTP fixture. Check status, headers and JSON, then deliberately break the response to verify your test catches it.",
            "/guides/hurl-http-tests",
            crate::views::hurl_guide::body(&state.cfg.site_url),
        ))
    })
    .await
}

pub async fn category(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(mut browse): Query<crate::directory::Browse>,
) -> Result<Response, AppError> {
    browse.normalize();
    // The route owns the category; a conflicting query parameter cannot escape it.
    browse.category.clear();
    let filtered = !browse.is_default();
    let path = format!("/categories/{slug}");
    if !filtered && let Some(hit) = state.cache.get(&path) {
        return Ok(hit.respond(&headers));
    }
    if db::category_by_slug(&state.pool, &slug).await?.is_none() {
        return Ok(not_found(State(state)).await);
    }
    browse.category = slug;
    if filtered {
        return Ok(html_now(directory_page(&state, &browse, &path).await?));
    }
    cached_html(&state, &headers, path.clone(), || directory_page(&state, &browse, &path)).await
}

pub async fn project(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let path = format!("/projects/{slug}");
    if let Some(hit) = state.cache.get(&path) {
        return Ok(hit.respond(&headers));
    }
    let Some(p) = db::project_by_slug(&state.pool, &slug).await?.filter(|p| p.published != 0) else {
        return Ok(not_found(State(state)).await);
    };
    cached_html(&state, &headers, path.clone(), || async {
        let twitter = db::approved_twitter_url(&state.pool, p.id).await?;
        let related = db::related_projects(&state.pool, &p).await?;
        let (title, desc) = if p.slug == "rqbit" {
            (
                "rqbit: BitTorrent desktop app & web UI",
                "rqbit is a Rust BitTorrent client with a Tauri desktop app, CLI and web UI. Explore streaming support, source code and official project links.".to_string(),
            )
        } else if p.slug == "shadowsocks-rust" {
            (
                "shadowsocks-rust: sslocal, ssserver & binaries",
                "shadowsocks-rust is the Rust Shadowsocks client and server. See what sslocal, ssserver and ssurl do, get release binaries and test both ends locally first.".to_string(),
            )
        } else if p.slug == "tauri" {
            (
                "Tauri: Rust desktop & mobile app framework",
                "Is Tauri Rust? Its core and app backend are Rust; the UI is a web frontend in the system webview. See a starter project's files and apps built with Tauri.".to_string(),
            )
        } else if p.slug == "zed" {
            (
                "Zed: the Rust code editor & its GPUI framework",
                "Is Zed written in Rust? Yes: the editor, its GPUI framework and collab server. See what GPUI renders with and how Zed picks rust-analyzer for Rust projects.".to_string(),
            )
        } else if p.slug == "pingora" {
            (
                "Pingora: Cloudflare's Rust proxy library & a tested load balancer",
                "Pingora is a Rust library, not a ready-made proxy. A load balancer tested on 0.9.1, plus the CMake, TLS, logging and 300-second SIGTERM gotchas we hit.".to_string(),
            )
        } else if p.slug == "discord" {
            (
                "Is Discord written in Rust? Phoenix & where Discord uses Rust",
                "Partly. Discord Phoenix, a Rust rewrite of the apps, reached Nitro early access on Dec 10, 2026. Where Discord already ran Rust since 2019, with sources.".to_string(),
            )
        } else if p.slug == "spotify-player" {
            (
                "Spotify in Rust: spotify_player & other Rust clients",
                "Spotify hasn't announced a Rust app, but independent clients are written in Rust. Compare spotify_player, ncspot, Spotifast, Psst, Sonora and Spotifyd.".to_string(),
            )
        } else if p.slug == "lrclib" {
            (
                "LRCLIB: free synced lyrics, API & self-hosting",
                "LRCLIB is a free, open lyrics database with no API key. Tested: which request finds the right version of a song, fixes for 404 errors, and self-hosting.".to_string(),
            )
        } else if p.slug == "rustscan" {
            (
                "RustScan: commands, Nmap options & speed vs Nmap",
                "RustScan is a port scanner written in Rust that passes open ports to Nmap. Commands tested on 2.4.1 and 4.0.1, the \"Host seems down\" fix and scan times.".to_string(),
            )
        } else if p.slug == "zola" {
            (
                "Zola: Rust static site generator, starter blog & 0.23 fixes",
                "Zola builds websites from Markdown with one Rust binary. A tested starter blog, fixes for errors from pre-0.23 tutorials, and which themes still work.".to_string(),
            )
        } else if p.slug == "starship" {
            (
                "Starship vs Oh My Zsh: use both, setup & prompt speed",
                "Starship draws only the prompt; Oh My Zsh is a Zsh framework. Tested on 1.28.1: the .zshrc order that works, startup cost and fixing slow prompts.".to_string(),
            )
        } else if p.slug == "jujutsu" {
            (
                "Jujutsu (jj) version control on a Git repo",
                "jj is a Rust version control system that works on existing Git repos. Tested on 0.48.0: setup, pushing, conflicts and the Git habits that trip you up.".to_string(),
            )
        } else if p.slug == "dust" {
            (
                "Dust, the Rust du alternative: install, sizes & -X",
                "Dust (du + Rust) shows what fills your disk as a tree. Install it as du-dust, why its sizes differ from ls, and how -X really matches paths. Tested on 1.2.8.".to_string(),
            )
        } else if p.slug == "neothesia" {
            (
                "Neothesia: free MIDI piano visualizer, downloads & MP4 export",
                "Neothesia shows MIDI songs as falling notes on a piano. Which download to pick, how to get sound, and how to render an MP4 with neothesia-cli.".to_string(),
            )
        } else if p.slug == "typst" {
            (
                "Typst in Rust: the compiler, self-hosting & the typst crate",
                "Is Typst written in Rust? The open-source compiler is. What you can self-host, and a tested example that turns a Typst template into a PDF from Rust.".to_string(),
            )
        } else if p.slug == "rustup" {
            (
                "rustup, the Rust toolchain installer: ~/.rustup & overrides",
                "rustup installs and switches Rust toolchains. What ~/.rustup and ~/.cargo hold, which toolchain wins (override, rust-toolchain.toml) and CI pinning.".to_string(),
            )
        } else if p.slug == "winit" {
            (
                "Winit Rust crate: 0.30 example & 0.31 beta",
                "Winit opens windows and delivers input events in Rust. A compiled 0.30 ApplicationHandler example, what the 0.31 beta changes, and apps that use Winit.".to_string(),
            )
        } else if p.slug == "caligula" {
            (
                "Caligula: Rust disk imaging for USB & SD",
                "Caligula writes disk images to USB drives and SD cards from a Rust terminal UI, with input-hash checks and post-write verification. Explore its source.".to_string(),
            )
        } else if p.slug == "rustpad" {
            (
                "Rustpad: collaborative code editor",
                "Explore Rustpad’s Rust-powered browser editor, source code and self-hosting options. Check default memory-only storage versus optional SQLite persistence.".to_string(),
            )
        } else if p.slug == "regreet" {
            (
                "ReGreet: Linux login greeter for greetd",
                "ReGreet is a Rust GTK4 login greeter for greetd under Wayland. Check its config file, CSS theming, demo mode and Cage setup before switching.".to_string(),
            )
        } else if p.slug == "pueue" {
            (
                "Pueue: Rust task queue for shell commands",
                "Pueue queues shell commands sequentially or in parallel. Inspect task output and control a single-user queue with its Rust client and background daemon.".to_string(),
            )
        } else {
            (p.name.as_str(), format!("{}: {} Built with Rust.", p.name, p.tagline))
        };
        let body = vp::show(
            &p,
            &related,
            &state.cfg.site_url,
            state.cfg.payments_enabled(),
            state.cfg.newsletter.as_ref(),
            twitter.as_deref(),
        );
        Ok(page(&state, title, &desc, &path, body))
    })
    .await
}

pub async fn jobs(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Query(filters): Query<crate::views::jobs::Filters>,
) -> Result<Response, AppError> {
    let render = || async {
        let jobs = db::list_jobs(&state.pool).await?;
        let count = jobs.len();
        let list = crate::views::jobs::index(&jobs, &state.cfg.site_url, &filters);
        let body = maud::html! {
            (list)
            @if let Some(newsletter) = &state.cfg.newsletter {
                section class="page" { (v::newsletter_form(newsletter, None, "")) }
            }
        };
        let description = if count == 0 {
            "Rust jobs at companies hiring Rust engineers. Each opening links to the employer's own posting."
                .to_string()
        } else {
            format!(
                "{count} Rust job{} at companies hiring Rust engineers. Each opening links to the employer's own posting.",
                if count == 1 { "" } else { "s" }
            )
        };
        Ok(page(&state, "Rust jobs", &description, "/jobs", body))
    };
    if filters.active() {
        Ok(html_now(render().await?))
    } else {
        cached_html(&state, &headers, "/jobs".into(), render).await
    }
}

pub async fn job(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let path = format!("/jobs/{slug}");
    if let Some(hit) = state.cache.get(&path) {
        return Ok(hit.respond(&headers));
    }
    let Some(j) = db::job_by_slug(&state.pool, &slug).await?.filter(|j| j.is_live()) else {
        return Ok(not_found(State(state)).await);
    };
    cached_html(&state, &headers, path.clone(), || async {
        let related = db::related_jobs(&state.pool, &j).await?;
        let title = format!("{} at {}", j.title, j.company);
        let desc = format!(
            "{} at {}{}. {} Apply on the employer's site.",
            j.title,
            j.company,
            j.location.as_deref().map(|l| format!(" in {l}")).unwrap_or_default(),
            j.description.split("\n\n").next().unwrap_or("").chars().take(220).collect::<String>()
        );
        let body = crate::views::jobs::show(
            &j,
            &related,
            &state.cfg.site_url,
            state.stripe.is_some() && std::env::var("STRIPE_JOB_PRICE_ID").is_ok(),
        );
        Ok(page(&state, &title, &desc, &path, body))
    })
    .await
}

pub async fn submit(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/submit".into(), || async {
        Ok(page(
            &state,
            "Submit a site",
            "Submit a website, app or tool built with Rust for review.",
            "/submit",
            v::submit_form(None, &Default::default(), state.cfg.payments_enabled()),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub struct SuccessQuery {
    pub session_id: Option<String>,
}

pub async fn feature_success(
    State(state): State<SharedState>,
    Query(q): Query<SuccessQuery>,
) -> Result<Response, AppError> {
    let project = match q.session_id.as_deref() {
        Some(sid) => match db::payment_project_slug(&state.pool, sid).await? {
            Some(slug) => db::project_by_slug(&state.pool, &slug).await?,
            None => None,
        },
        None => None,
    };
    let body = v::feature_success(project.as_ref());
    Ok(html_now(page(&state, "Payment complete", "Your project is featured.", "/feature/success", body)))
}

pub async fn feature_cancel(State(state): State<SharedState>) -> Response {
    html_now(page(&state, "Payment cancelled", "No charge was made.", "/feature/cancel", v::feature_cancel()))
}

pub async fn not_found(State(state): State<SharedState>) -> Response {
    let mut resp = html_now(page(&state, "Not found", "Page not found.", "/404", v::not_found()));
    *resp.status_mut() = StatusCode::NOT_FOUND;
    resp.into_response()
}

pub async fn liked(State(state): State<SharedState>, headers: HeaderMap) -> Result<Response, AppError> {
    cached_html(&state, &headers, "/liked".into(), || async {
        Ok(page(
            &state,
            "Liked projects",
            "Projects saved in this browser.",
            "/liked",
            maud::html! {
                div class="saved-wrap" {
                    a class="saved-back" href="/" { "← All projects" }
                    p id="liked-loading" role="status" { "Loading your likes…" }
                    section id="collection" hidden {
                        div class="saved-head" {
                            h1 { "Liked projects" span id="liked-count" {} }
                            select id="liked-sort" aria-label="Sort liked projects" {
                                option value="recent" { "Recently liked" }
                                option value="name" { "Name A–Z" }
                                option value="stars" { "Most starred" }
                            }
                        }
                        ul id="liked-projects" {}
                        p class="saved-note" { "Saved in this browser only. Select a filled heart to remove a project." }
                    }
                }
            },
        ))
    })
    .await
}
