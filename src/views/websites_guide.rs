use super::language_share::{percent, repository_share};
use crate::db::Project;
use maud::{Markup, html};

/// One listed website and which part of it is Rust, read from its source or its maker's own pages.
struct Entry {
    slug: &'static str,
    name: &'static str,
    note: &'static str,
    /// What the Rust part is built with.
    stack: &'static str,
}

struct Group {
    id: &'static str,
    title: &'static str,
    intro: &'static str,
    entries: &'static [Entry],
}

const CHECKED: &str = "2026-12-24";
const CHECKED_LABEL: &str = "December 24, 2026";

const GROUPS: &[Group] = &[
    Group {
        id: "rust-websites-server",
        title: "Rust writes the HTML",
        intro: "A Rust server fills in templates and sends finished pages, so the text is there before any JavaScript runs.",
        entries: &[
            Entry {
                slug: "docs-rs",
                name: "Docs.rs",
                note: "hosts the documentation of crates published on crates.io. Rust also runs the workers that build it. More than 40% of the repository is sample files in Erlang, Perl, C# and other languages for its syntax highlighter, which is why its Rust share looks low.",
                stack: "Axum and Askama",
            },
            Entry {
                slug: "redlib",
                name: "Redlib",
                note: "shows Reddit pages without Reddit’s JavaScript. You can run your own copy.",
                stack: "Hyper and Askama",
            },
            Entry {
                slug: "wastebin",
                name: "wastebin",
                note: "a pastebin you can host yourself, with snippets kept in SQLite.",
                stack: "Axum and Askama",
            },
            Entry {
                slug: "websurfx",
                name: "Websurfx",
                note: "a metasearch engine you can host yourself. Release 1.31.1 uses Actix Web; the development branch has moved to xitca-web.",
                stack: "Actix Web and Maud",
            },
            Entry {
                slug: "builtwithrust",
                name: "Built with Rust",
                note: "the directory you are reading. Each page is rendered once, compressed and kept in memory until a listing changes.",
                stack: "Axum, Maud and SQLite",
            },
        ],
    },
    Group {
        id: "rust-websites-api",
        title: "Rust runs the server, JavaScript draws the page",
        intro: "The pages come from a JavaScript app, and Rust does the work behind it.",
        entries: &[
            Entry {
                slug: "crates-io",
                name: "crates.io",
                note: "the Rust package registry. Its pages are a SvelteKit app with server rendering turned off; the Rust server sends it the files and the data.",
                stack: "Axum and Diesel",
            },
            Entry {
                slug: "rust-playground",
                name: "Rust Playground",
                note: "a React editor. The Rust server runs your code in Docker containers.",
                stack: "Axum",
            },
            Entry {
                slug: "lrclib",
                name: "LRCLIB",
                note: "a lyrics database with a public API. The repository holds the Rust API server, not the web app you see at lrclib.net.",
                stack: "Axum, SQLite and Tantivy",
            },
            Entry {
                slug: "ainave",
                name: "AINave",
                note: "an AI product directory. Its founder moved the backend from Rails to Rust in November 2026 and reports average response times falling from 32 ms to 10.3 ms, compared with an untuned Rails app. The code is not public.",
                stack: "Axum and Loco",
            },
            Entry {
                slug: "blockrotate",
                name: "BlockRotate",
                note: "a trading service with a Next.js site. The company says its trade execution engine is Rust. The code is not public.",
                stack: "Framework not published",
            },
        ],
    },
    Group {
        id: "rust-websites-static",
        title: "Rust builds the pages ahead of time",
        intro: "A Rust program writes plain HTML files, and any static host can serve them.",
        entries: &[Entry {
            slug: "whatbpm",
            name: "WhatBPM",
            note: "daily tempo and key trends for music producers. GitHub Actions runs the Rust program once a day and publishes the result to GitHub Pages.",
            stack: "Tera",
        }],
    },
    Group {
        id: "rust-websites-wasm",
        title: "Rust runs in your browser",
        intro: "Rust is compiled to WebAssembly and downloaded with the page.",
        entries: &[Entry {
            slug: "sword-coast-map",
            name: "The Sword Coast",
            note: "a hand-inked 3D fantasy map. The Rust program is a 1.6 MB WebAssembly file that draws the map. The code is not public.",
            stack: "WebAssembly and WebGL2",
        }],
    },
];

/// Which part of each listed website is Rust, rendered only on the canonical first page
/// of the Websites category.
pub fn examples(site_url: &str, projects: &[Project]) -> Markup {
    let groups: Vec<(&Group, Vec<(&Entry, &Project)>)> = GROUPS
        .iter()
        .map(|g| {
            let listed = g.entries.iter().filter_map(|e| Some((e, projects.iter().find(|p| p.slug == e.slug)?)));
            (g, listed.collect::<Vec<_>>())
        })
        .filter(|(_, entries)| !entries.is_empty())
        .collect();
    if groups.iter().map(|(_, e)| e.len()).sum::<usize>() < 3 {
        return html! {};
    }

    let title = "Which part of these websites is Rust?";
    let category = format!("{site_url}/categories/websites");
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebPageElement",
        "@id": format!("{category}#rust-website-examples"),
        "name": title,
        "dateModified": CHECKED,
        "isPartOf": { "@id": category, "@type": "CollectionPage" }
    });
    html! {
        section id="rust-website-examples" aria-labelledby="rust-website-examples-title" {
            h2 id="rust-website-examples-title" { (title) }
            p class="guide-intro" {
                "A website can use Rust on the server, in a build step or in your browser. "
                "We read each site’s source code, or its maker’s own description when the code is private, on "
                time datetime=(CHECKED) { (CHECKED_LABEL) } "."
            }
            nav class="guide-jump" aria-label="Ways to use Rust in a website" {
                @for (group, _) in &groups {
                    a href={ "#" (group.id) } { (group.title) }
                    " · "
                }
                a href="#build-a-website-in-rust" { "Build your own" }
            }
            @for (group, entries) in &groups {
                h3 id=(group.id) { (group.title) }
                p { (group.intro) }
                ul class="rust-share-list" {
                    @for (entry, project) in entries {
                        li {
                            a href={ "/projects/" (entry.slug) }
                                data-ph-capture-attribute-bwr-action="project_open"
                                data-ph-capture-attribute-bwr-project=(entry.slug)
                                data-ph-capture-attribute-bwr-surface="website_examples"
                                data-ph-capture-attribute-bwr-schema="1" { strong { (entry.name) } }
                            ": " (entry.note) " "
                            span class="muted" {
                                (entry.stack)
                                @if let Some(share) = repository_share(project) { " · " (percent(share)) " Rust" }
                            }
                        }
                    }
                }
            }
            h3 id="build-a-website-in-rust" { "How do you build a website in Rust?" }
            p {
                "For pages that are mostly text, start like the first group: a Rust web server plus an HTML template library. "
                "If you want an interactive interface without writing JavaScript, use a framework that compiles Rust to WebAssembly, such as Leptos or Dioxus. "
                "If you already have a JavaScript frontend, keep it and write only the API in Rust. "
                a href="/categories/frameworks#rust-frameworks" { "Compare Rust web frameworks" } "."
            }
            p class="small muted source-links" {
                "The Rust share is GitHub’s count of code bytes in the whole repository, refreshed about once a day. Sources: "
                a href="https://github.com/rust-lang/crates.io/blob/main/docs/ARCHITECTURE.md" { "crates.io architecture" } ", "
                a href="https://github.com/rust-lang/rust-playground#readme" { "Rust Playground README" } ", "
                a href="https://github.com/tranxuanthang/lrclib/blob/main/ARCHITECTURE.md" { "LRCLIB architecture" } ", "
                a href="https://github.com/neon-mmd/websurfx/blob/v1.31.1/Cargo.toml" { "Websurfx 1.31.1 Cargo.toml" } ", "
                a href="https://github.com/sergree/whatbpm/blob/main/.github/workflows/website_build_deploy.yml" { "WhatBPM build workflow" } ", "
                a href="https://ainave.com/blog/rails-to-rust-migration-with-claude-code" { "AINave’s migration post" } ", "
                a href="https://blockrotate.com/" { "BlockRotate" } " and "
                a href="https://swordcoastmap.com/" { "The Sword Coast" } "."
            }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}
