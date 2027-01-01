use crate::db::Project;
use maud::{Markup, html};

/// One listed framework and what its crate or repository showed when checked.
struct Entry {
    slug: &'static str,
    name: &'static str,
    note: &'static str,
    you_write: &'static str,
    latest: &'static str,
}

struct Group {
    id: &'static str,
    title: &'static str,
    intro: &'static str,
    entries: &'static [Entry],
}

const CHECKED: &str = "2026-12-21";
const CHECKED_LABEL: &str = "December 21, 2026";

const GROUPS: &[Group] = &[
    Group {
        id: "rust-frameworks-web",
        title: "Web apps and backends",
        intro: "You write both the server and the pages in Rust. Leptos and Dioxus focus on the interface; Loco and Laravel for Rust give you a backend with a database layer and background jobs.",
        entries: &[
            Entry {
                slug: "leptos",
                name: "Leptos",
                note: "reactive web interfaces. Render in the browser with WebAssembly, on the server, or both (server rendering with hydration), and call server-only code from components through server functions. Ships integrations for Axum and Actix Web.",
                you_write: "Rust",
                latest: "0.8.23, October 2026; 0.9 is in release candidates",
            },
            Entry {
                slug: "dioxus",
                name: "Dioxus",
                note: "one Rust codebase for web, desktop and mobile apps. Its fullstack server is built on Axum.",
                you_write: "Rust",
                latest: "0.7.10 on crates.io, July 2026; 0.8 is in alpha",
            },
            Entry {
                slug: "loco",
                name: "Loco",
                note: "Rails-style framework for side projects and startups: Axum for HTTP, SeaORM for the database, plus background jobs.",
                you_write: "Rust",
                latest: "1.4.0, November 2026",
            },
            Entry {
                slug: "laravel-for-rust",
                name: "Laravel for Rust",
                note: "the Laravel team’s Rust framework, with Laravel’s conventions for the ORM, migrations, queues and Inertia frontends. Also built on Axum. It is new: the repository opened in October 2026.",
                you_write: "Rust",
                latest: "v0.4.0 tag, December 2026",
            },
            Entry {
                slug: "ratzilla",
                name: "Ratzilla",
                note: "terminal-style web pages: Ratatui widgets compiled to WebAssembly.",
                you_write: "Rust",
                latest: "0.3.1, June 2026",
            },
        ],
    },
    Group {
        id: "rust-frameworks-no-rust",
        title: "Rust underneath, SQL or TypeScript on top",
        intro: "These run on a Rust server, but you build your app in another language.",
        entries: &[
            Entry {
                slug: "sqlpage",
                name: "SQLPage",
                note: "write .sql files and it turns the query results into web pages. The server is Rust, on Actix Web.",
                you_write: "SQL",
                latest: "0.48.0, November 2026",
            },
            Entry {
                slug: "rari",
                name: "rari",
                note: "a React framework: you write React Server Components in TypeScript, and rari runs them on a Rust server with an embedded V8 engine (deno_core) instead of Node.",
                you_write: "TypeScript (React)",
                latest: "rari 0.18.4, December 2026",
            },
        ],
    },
    Group {
        id: "rust-frameworks-desktop",
        title: "Desktop and mobile apps",
        intro: "Dioxus, above, also builds desktop and mobile apps from the same code.",
        entries: &[
            Entry {
                slug: "tauri",
                name: "Tauri",
                note: "a Rust backend with the interface built in any web framework and shown in the operating system’s webview. Desktop, plus iOS and Android.",
                you_write: "Rust, plus HTML, CSS and JavaScript",
                latest: "2.13.1, December 2026; 3.0 is in alpha",
            },
            Entry {
                slug: "egui",
                name: "egui",
                note: "immediate-mode GUI: you describe the whole interface in code each frame instead of keeping widget objects around. Runs natively and in the browser.",
                you_write: "Rust",
                latest: "0.38.1, December 2026",
            },
        ],
    },
    Group {
        id: "rust-frameworks-games",
        title: "Games",
        intro: "For more games and engines, see the Games category.",
        entries: &[Entry {
            slug: "bevy",
            name: "Bevy",
            note: "data-driven 2D and 3D game engine built on an entity component system (ECS).",
            you_write: "Rust",
            latest: "0.20.1, October 2026",
        }],
    },
];

/// Which listed Rust framework fits which job, rendered only on the canonical first page
/// of the Frameworks category.
pub fn chooser(site_url: &str, projects: &[Project]) -> Markup {
    let listed = |slug: &str| projects.iter().any(|p| p.slug == slug);
    let groups: Vec<(&Group, Vec<&Entry>)> = GROUPS
        .iter()
        .map(|g| (g, g.entries.iter().filter(|e| listed(e.slug)).collect::<Vec<_>>()))
        .filter(|(_, entries)| !entries.is_empty())
        .collect();
    let shown: usize = groups.iter().map(|(_, e)| e.len()).sum();
    if shown < 3 {
        return html! {};
    }

    let title = "Which Rust framework should you use?";
    let category = format!("{site_url}/categories/frameworks");
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebPageElement",
        "@id": format!("{category}#rust-frameworks"),
        "name": title,
        "dateModified": CHECKED,
        "isPartOf": { "@id": category, "@type": "CollectionPage" }
    });
    html! {
        section id="rust-frameworks" aria-labelledby="rust-frameworks-title" {
            h2 id="rust-frameworks-title" { (title) }
            p class="guide-intro" {
                "Start with what you are building, then check what you will actually write: two of these frameworks never ask you to write Rust. "
                "We checked each one’s latest release on crates.io or GitHub on "
                time datetime=(CHECKED) { (CHECKED_LABEL) } "."
            }
            nav class="guide-jump" aria-label="Framework types" {
                @for (group, _) in &groups {
                    a href={ "#" (group.id) } { (group.title) }
                    " · "
                }
                a href="#rust-frameworks-not-listed" { "Axum, Actix Web and Rocket" }
            }
            @for (group, entries) in &groups {
                h3 id=(group.id) { (group.title) }
                p {
                    @if group.id == "rust-frameworks-games" {
                        "For more games and engines, see the " a href="/categories/games" { "Games category" } "."
                    } @else {
                        (group.intro)
                    }
                }
                ul class="rust-share-list" {
                    @for entry in entries {
                        li {
                            a href={ "/projects/" (entry.slug) }
                                data-ph-capture-attribute-bwr-action="project_open"
                                data-ph-capture-attribute-bwr-project=(entry.slug)
                                data-ph-capture-attribute-bwr-surface="frameworks_chooser"
                                data-ph-capture-attribute-bwr-schema="1" { strong { (entry.name) } }
                            ": " (entry.note) " "
                            span class="muted" { "You write " (entry.you_write) " · latest " (entry.latest) }
                        }
                    }
                }
            }
            h3 id="rust-frameworks-not-listed" { "Looking for Axum, Actix Web or Rocket?" }
            p {
                "Most Rust web backends start from one of these server frameworks. They are not listed here yet, but several listings above are built on them."
            }
            ul class="rust-share-list" {
                li {
                    a href="https://github.com/tokio-rs/axum" { strong { "Axum" } }
                    ": routing and request handling from the Tokio project. Loco, Laravel for Rust and the Dioxus fullstack server use it. "
                    span class="muted" { "0.8.9, April 2026" }
                }
                li {
                    a href="https://github.com/actix/actix-web" { strong { "Actix Web" } }
                    ": the server under SQLPage, and one of the two servers Leptos integrates with. "
                    span class="muted" { "4.24.2, December 2026" }
                }
                li {
                    a href="https://github.com/rwf2/Rocket" { strong { "Rocket" } }
                    ": " span class="muted" { "0.5.4 is the current stable release; 0.6.0-rc.1 came out on " time datetime="2026-11-21" { "November 21, 2026" } "." }
                }
            }
            p {
                "Choosing a frontend framework? " a href="/guides/rust-frontend-frameworks" { "We built the same web app with Leptos, Dioxus, Yew and Sycamore" } " and compared download size, load time and update speed. "
                "Building a desktop app? " a href="/guides/rust-gui-frameworks" { "We built the same one with Tauri, Dioxus, egui, Iced, Slint and GPUI" } " and compared size, memory, startup and screen-reader support. "
                "For native desktop interfaces without a webview, "
                a href="https://github.com/iced-rs/iced" { "Iced" } " (0.14.0, December 2025) and "
                a href="https://github.com/slint-ui/slint" { "Slint" } " (1.19.1, November 2026) are also widely used. "
                "Built something with one of them? "
                a href="/submit" data-ph-capture-attribute-bwr-action="submit_open" data-ph-capture-attribute-bwr-surface="frameworks_chooser" data-ph-capture-attribute-bwr-schema="1" { "Submit your project" } "."
            }
            p class="small muted source-links" {
                "How we checked: versions are the newest non-prerelease on crates.io, except Laravel for Rust (Git tag) and rari (GitHub release). "
                "“Built on” comes from each project’s Cargo.toml. "
                "Sources: "
                a href="https://github.com/loco-rs/loco/blob/master/Cargo.toml" { "Loco Cargo.toml" } ", "
                a href="https://github.com/laravel/rust-framework" { "Laravel for Rust repository" } ", "
                a href="https://github.com/DioxusLabs/dioxus/blob/main/packages/fullstack/Cargo.toml" { "Dioxus fullstack Cargo.toml" } ", "
                a href="https://github.com/sqlpage/SQLPage/blob/main/Cargo.toml" { "SQLPage Cargo.toml" } ", "
                a href="https://github.com/leptos-rs/leptos/tree/main/integrations" { "Leptos integrations" } ", "
                a href="https://github.com/rari-build/rari" { "rari README" } "."
            }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}

#[cfg(test)]
mod tests {
    use super::GROUPS;

    #[test]
    fn covers_each_listed_framework_once() {
        let mut slugs: Vec<&str> = GROUPS.iter().flat_map(|g| g.entries.iter().map(|e| e.slug)).collect();
        slugs.sort_unstable();
        assert_eq!(
            slugs,
            ["bevy", "dioxus", "egui", "laravel-for-rust", "leptos", "loco", "rari", "ratzilla", "sqlpage", "tauri"]
        );
    }
}
