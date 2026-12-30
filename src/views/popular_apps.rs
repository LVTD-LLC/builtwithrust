//! Homepage answer to "which apps are written in Rust?": well-known desktop apps
//! by job, the systems they run on, and Rust's share of each repository.
//! Platforms are checked by hand (`CHECKED`); shares and stars come from the catalog.

use super::format_stars;
use super::language_share::{percent, repository_share};
use crate::db::Project;
use maud::{Markup, html};

struct App {
    slug: &'static str,
    job: &'static str,
    runs_on: &'static str,
}

struct Group {
    title: &'static str,
    apps: &'static [App],
}

const CHECKED: &str = "2026-12-23";
const CHECKED_LABEL: &str = "December 23, 2026";
const ALL_THREE: &str = "Windows, macOS, Linux";

const GROUPS: &[Group] = &[
    Group {
        title: "Code editors and terminals",
        apps: &[
            App { slug: "zed", job: "code editor with live collaboration", runs_on: ALL_THREE },
            App { slug: "lapce", job: "code editor", runs_on: ALL_THREE },
            App { slug: "helix", job: "modal text editor that runs in a terminal", runs_on: ALL_THREE },
            App { slug: "alacritty", job: "terminal emulator", runs_on: "Windows, macOS, Linux, BSD" },
            App { slug: "warp", job: "terminal with AI agents", runs_on: ALL_THREE },
            App {
                slug: "wezterm",
                job: "terminal emulator with panes and tabs; its latest stable release is from February 2024",
                runs_on: ALL_THREE,
            },
        ],
    },
    Group {
        title: "Photos, video and design",
        apps: &[
            App {
                slug: "photocraft",
                job: "photo editor that opens layered PSD files",
                runs_on: "Windows, macOS, Linux, FreeBSD, browser",
            },
            App { slug: "concat", job: "video editor, in beta", runs_on: "Windows, macOS, Linux, Android" },
            App {
                slug: "graphite",
                job: "vector graphics editor, in alpha",
                runs_on: "Browser; desktop apps are release candidates",
            },
            App { slug: "cap", job: "screen recorder with share links", runs_on: ALL_THREE },
            App { slug: "solidcraft", job: "3D CAD", runs_on: "Windows, macOS, Linux, browser" },
            App { slug: "rnote", job: "handwritten notes and sketches", runs_on: ALL_THREE },
            App { slug: "gyroflow", job: "video stabilizer", runs_on: "Windows, macOS, Linux, Android, iOS" },
        ],
    },
    Group {
        title: "Everyday desktop tools",
        apps: &[
            App { slug: "rustdesk", job: "remote desktop", runs_on: "Windows, macOS, Linux, Android, iOS" },
            App { slug: "jan", job: "chat with AI models on your own computer", runs_on: ALL_THREE },
            App { slug: "krokiet", job: "duplicate file and similar image finder", runs_on: ALL_THREE },
            App { slug: "sniffnet", job: "network traffic monitor", runs_on: ALL_THREE },
            App { slug: "yaak", job: "API client", runs_on: ALL_THREE },
            App { slug: "espanso", job: "text expander", runs_on: ALL_THREE },
            App { slug: "psst", job: "Spotify client; needs Spotify Premium", runs_on: ALL_THREE },
            App { slug: "ludusavi", job: "PC game save backup", runs_on: ALL_THREE },
        ],
    },
];

/// Other popular apps whose repositories are mostly another language.
const PARTLY_RUST: &[&str] = &["appflowy", "dbx", "anki"];

/// Closed-source products: there is no repository to measure.
const CLOSED_SOURCE: &[&str] = &["discord", "figma", "1password"];

fn project_link(p: &Project) -> Markup {
    html! {
        a href={ "/projects/" (p.slug) }
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(p.slug)
            data-ph-capture-attribute-bwr-surface="popular_apps"
            data-ph-capture-attribute-bwr-schema="1" { (p.name) }
    }
}

/// `a, b and c`.
fn sentence_list(items: &[Markup]) -> Markup {
    html! {
        @for (i, item) in items.iter().enumerate() {
            @if i > 0 { @if i + 1 == items.len() { " and " } @else { ", " } }
            (item)
        }
    }
}

/// A listed app with its catalog entry and Rust share.
type Measured<'a> = (&'a App, &'a Project, f64);

/// Rendered only on the unfiltered homepage, below the project list.
pub fn section(projects: &[Project]) -> Markup {
    let find = |slug: &str| projects.iter().find(|p| p.slug == slug);
    // An app stays in the list only while at least half of its repository is Rust.
    let groups: Vec<(&Group, Vec<Measured>)> = GROUPS
        .iter()
        .map(|g| {
            let apps = g.apps.iter().filter_map(|a| {
                let p = find(a.slug)?;
                repository_share(p).filter(|share| *share >= 50.0).map(|share| (a, p, share))
            });
            (g, apps.collect::<Vec<_>>())
        })
        .filter(|(_, apps)| !apps.is_empty())
        .collect();
    if groups.iter().map(|(_, apps)| apps.len()).sum::<usize>() < 3 {
        return html! {};
    }
    // Shares move with every push, so a listed app that dips under half is named here instead of vanishing.
    let partly: Vec<Markup> = GROUPS
        .iter()
        .flat_map(|g| g.apps.iter().map(|a| a.slug))
        .chain(PARTLY_RUST.iter().copied())
        .filter_map(|slug| {
            let p = find(slug)?;
            let share = repository_share(p).filter(|share| *share < 50.0)?;
            Some(html! { (project_link(p)) " (" (percent(share)) ")" })
        })
        .collect();
    let closed: Vec<Markup> = CLOSED_SOURCE.iter().filter_map(|slug| find(slug)).map(project_link).collect();

    html! {
        section class="category-guides popular-apps" id="popular-rust-apps" aria-labelledby="popular-rust-apps-title" {
            h2 id="popular-rust-apps-title" { "Popular apps written in Rust" }
            p {
                "Open-source apps you can install or open in a browser, where Rust is at least half of the code in the repository. "
                "We checked where each one runs on " time datetime=(CHECKED) { (CHECKED_LABEL) } "."
            }
            div class="popular-apps-groups" {
                @for (group, apps) in &groups {
                    div {
                        h3 { (group.title) }
                        ul class="rust-share-list" {
                            @for (app, p, share) in apps {
                                li {
                                    strong { (project_link(p)) } ": " (app.job) ". "
                                    span class="muted" {
                                        (app.runs_on) " · " (percent(*share)) " Rust"
                                        @if p.stars.is_some() { " · " (format_stars(p.stars)) " stars" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p {
                "On Windows? " a href="/guides/rust-apps-for-windows" { "See which of 30 Rust apps have signed installers, winget packages and ARM64 versions" } ". "
                "Some apps started in another language: see " a href="/guides/apps-rewritten-in-rust" { "which ones were rewritten in Rust" } ". "
                a href=(super::spanish_guide::PATH) hreflang="es" lang="es" { "Aplicaciones hechas en Rust, en español" } "."
            }
            @if !partly.is_empty() {
                p { "Rust does part of the work in some other popular apps, but it is less than half of the repository: " (sentence_list(&partly)) "." }
            }
            @if !closed.is_empty() {
                p { "Closed-source products use Rust too. There is no public code to measure, so their pages explain which parts are Rust: " (sentence_list(&closed)) "." }
            }
            p {
                "Looking for something else? See "
                a href="/categories/games" { "games made with Rust" } ", "
                a href="/categories/developer-tools" { "developer tools" } ", "
                a href="/categories/websites" { "websites" } " or "
                a href="/guides/self-hosted-rust-apps" { "servers you can host yourself" } "."
            }
            p class="small muted" {
                "The Rust share is GitHub’s count of code bytes in the whole repository, which can include a website or a mobile app. It is not a measure of the app you download."
            }
        }
    }
}
