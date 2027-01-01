//! Native editorial discovery; rendered and compressed through the page cache.
use maud::{Markup, PreEscaped, html};

pub const GUIDES: &[(&str, &str, &str, &str)] = &[
    (
        "rust-frontend-frameworks",
        super::frontend_guide::TITLE,
        "2027-01-01",
        "Pick a framework for a web app. Compare download size, load time and update speed in Leptos, Dioxus, Yew and Sycamore, next to React.",
    ),
    (
        "rust-gui-frameworks",
        super::gui_guide::TITLE,
        "2026-12-31",
        "Pick a framework for a desktop app. Compare size, memory, startup and screen-reader support in the same small app built six times.",
    ),
    (
        "apps-rewritten-in-rust",
        super::rewrites_guide::TITLE,
        "2026-12-29",
        "See what each app was written in, whether its Rust version is out, and what to check before you upgrade.",
    ),
    (
        "rust-apps-for-windows",
        super::windows_guide::TITLE,
        "2026-12-28",
        "Pick a Windows app written in Rust. See which installers are signed, which are in winget and which run on ARM64.",
    ),
    (
        "self-hosted-rust-apps",
        super::self_hosted_guide::TITLE,
        "2026-12-22",
        "Pick a server for passwords, files, calendars, chat or search. See its memory idle and after use, and what else it needs.",
    ),
    (
        "vaultwarden-backup-restore",
        "Vaultwarden backup and restore: what to copy",
        "2026-12-15",
        "Back up the SQLite database without losing its WAL, keep attachments and keys, and check a restore before trusting it.",
    ),
    (
        "fclones-duplicate-cleanup",
        "fclones: control which duplicate survives",
        "2026-12-08",
        "Protect originals, quarantine duplicates and measure freed space with a disposable duplicate-cleanup lab.",
    ),
    (
        "uv-lock-check-vs-sync",
        "uv lock --check vs uv sync: what each proves",
        "2026-12-01",
        "Test whether the lockfile is current and the Python environment contains what you expect.",
    ),
    (
        "ripgrep-hidden-ignored-files",
        "ripgrep: search hidden and ignored files",
        "2026-11-24",
        "Find out which files ripgrep skipped, and choose the narrowest search that includes the text you need.",
    ),
    (
        "pueue-task-queue",
        "Pueue task queue: verify success",
        "2026-11-17",
        "Check six disposable tasks, distinguish completion from success and verify the expected files.",
    ),
    (
        "dufs-vs-miniserve",
        "Dufs vs miniserve: who can write?",
        "2026-11-03",
        "Choose a Rust file server with a four-profile permission exercise and a reusable acceptance worksheet.",
    ),
    (
        "polars-csv-schema-inference",
        "Polars CSV schema: preserve IDs",
        "2026-11-01",
        "Preserve leading-zero identifiers and late mixed values with a disposable Python CSV inference exercise.",
    ),
    (
        "rustic-backup-restore",
        "Rustic backup restore: verify the files",
        "2026-10-28",
        "Restore a disposable backup and compare the recovered files instead of trusting a successful backup alone.",
    ),
    (
        "qsv-csv-validation",
        "qsv CSV validation: catch bad data before import",
        "2026-10-27",
        "Run six disposable cases that separate CSV structure, schema rules and import approval.",
    ),
    (
        "difftastic-vs-git-diff",
        "Difftastic vs git diff: keep both views",
        "2026-10-27",
        "Run four disposable comparison cases and keep a verified native patch path.",
    ),
    (
        "hurl-http-tests",
        "Hurl HTTP tests: catch a false green",
        "2026-10-25",
        "Check status, headers and JSON, then prove the test catches a broken response.",
    ),
    (
        "zed-vs-lapce",
        "Zed vs Lapce: choose by workflow",
        "2026-10-13",
        "Compare required editor tasks with a reversible migration worksheet.",
    ),
    (
        "rust-terminal-tools",
        "Rust terminal tools by task",
        "2026-10-11",
        "Choose between a terminal window, structured shell, history tool and file manager.",
    ),
    (
        "rust-python-tools",
        "Rust-powered Python tools by task",
        "2026-10-10",
        "Find where uv, Ruff and Polars fit without changing every layer at once.",
    ),
];
pub fn body(site_url: &str) -> Markup {
    let guides = GUIDES;
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@type": "CollectionPage",
        "url": format!("{site_url}/guides"), "name": "Rust tool guides", "dateModified": "2027-01-01",
        "mainEntity": {"@type": "ItemList", "itemListElement": guides.iter().enumerate().map(|(i,(slug,title,_,_))| serde_json::json!({
            "@type": "ListItem", "position": i+1, "name": title, "url": format!("{site_url}/guides/{slug}")
        })).collect::<Vec<_>>()}
    });
    html! {
        article class="guides-index page" {
            nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / Guides" }
            header class="guides-header" {
                div {
                    span class="eyebrow" { "The field guide" }
                    h1 { "Rust tool guides" }
                    p class="guide-lead" { "Find the right tool. Put it to work." }
                }
                p class="muted" { "Practical comparisons and hands-on walkthroughs for Rust-powered applications. Official sources, concrete checks and clear limits." }
            }
            div class="guides-list" {
                @for (index, (slug, title, date, description)) in guides.iter().enumerate() {
                    a class="guide-entry" href=(format!("/guides/{slug}")) {
                        div class="guide-entry-meta" {
                            span class="guide-number" { (format!("{:02}", index + 1)) }
                            time datetime=(date) { (date) }
                        }
                        div class="guide-entry-copy" {
                            h2 { (title) }
                            p { (description) }
                            span class="guide-read" { "Read guide" span aria-hidden="true" { " ↗" } }
                        }
                    }
                }
            }
            aside class="guides-directory" {
                div { h2 { "Looking for a specific tool?" } p class="muted" { "Explore the directory by category, stack or the job you need to do." } }
                div class="guides-directory-links" {
                    a class="btn" href="/categories" { "Browse categories →" }
                    a class="btn" href=(super::spanish_guide::PATH) hreflang="es" lang="es" { "Aplicaciones en español →" }
                }
            }
            script type="application/ld+json" { (PreEscaped(schema.to_string())) }
        }
    }
}
