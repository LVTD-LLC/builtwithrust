use super::{check_icon, external_icon, format_stars, project_grid};
use crate::db::Project;
use maud::{Markup, html};

pub fn show(
    p: &Project,
    related: &[Project],
    site_url: &str,
    payments_enabled: bool,
    newsletter: Option<&crate::config::NewsletterConfig>,
    twitter: Option<&str>,
) -> Markup {
    let stack = p.stack_list();
    html! {
        article class="project project-profile" {
            @if let (Some(slug), Some(name)) = (&p.category_slug, &p.category_name) {
                nav class="project-path" aria-label="Breadcrumb" {
                    a href="/categories" { "Categories" }
                    span aria-hidden="true" { "/" }
                    a href={ "/categories/" (slug) } { (name) }
                }
            }
            div class="project-head" {
                img class="logo logo-lg" src=(p.logo()) alt="" width="56" height="56" decoding="async";
                div {
                    h1 {
                        (p.name)
                        @if p.is_verified() { span class="badge-verified" title="Verified: confirmed built with Rust" { (check_icon()) } }
                        @if p.is_featured() { span class="pill pill-featured" { "Featured" } }
                    }
                    p class="tagline-lg" { (p.tagline) }
                }
                div class="project-actions" {
                    (super::like_button(p))
                    @if p.slug == "rqbit" && p.website_url.trim_end_matches('/') == "https://github.com/ikatson/rqbit"
                        && p.repo_url.as_deref().map(|url| url.trim_end_matches('/')) == Some("https://github.com/ikatson/rqbit") {
                        a class="btn btn-primary" href="https://github.com/ikatson/rqbit/releases/latest?ref=builtwithrust.com"
                            rel="noopener nofollow" target="_blank"
                            data-ph-capture-attribute-bwr-action="release_visit"
                            data-ph-capture-attribute-bwr-project=(p.slug)
                            data-ph-capture-attribute-bwr-surface="project_detail"
                            data-ph-capture-attribute-bwr-schema="1" { "Desktop and CLI downloads" (external_icon()) }
                    } @else if p.slug == "shadowsocks-rust" && p.website_url.trim_end_matches('/') == "https://github.com/shadowsocks/shadowsocks-rust"
                        && p.repo_url.as_deref().map(|url| url.trim_end_matches('/')) == Some("https://github.com/shadowsocks/shadowsocks-rust") {
                        a class="btn btn-primary" href="https://github.com/shadowsocks/shadowsocks-rust/releases/latest?ref=builtwithrust.com"
                            rel="noopener nofollow" target="_blank"
                            data-ph-capture-attribute-bwr-action="release_visit"
                            data-ph-capture-attribute-bwr-project=(p.slug)
                            data-ph-capture-attribute-bwr-surface="project_detail"
                            data-ph-capture-attribute-bwr-schema="1" { "Release binaries" (external_icon()) }
                    } @else {
                        a class="btn btn-primary" href=(p.outbound_url()) rel="noopener nofollow" target="_blank"
                            data-ph-capture-attribute-bwr-action="website_visit"
                            data-ph-capture-attribute-bwr-project=(p.slug)
                            data-ph-capture-attribute-bwr-surface="project_detail"
                            data-ph-capture-attribute-bwr-schema="1" { "Visit " (p.domain()) (external_icon()) }
                    }
                    @if let Some(profile) = twitter {
                        a class="btn" href=(profile) rel="noopener nofollow" target="_blank" { "Twitter/X" (external_icon()) }
                    }
                    @if let Some(repo) = &p.repo_url {
                        a class="btn" href=(repo) rel="noopener nofollow" target="_blank"
                            data-ph-capture-attribute-bwr-action="repository_visit"
                            data-ph-capture-attribute-bwr-project=(p.slug)
                            data-ph-capture-attribute-bwr-surface="project_detail"
                            data-ph-capture-attribute-bwr-schema="1" { "Repository" (external_icon()) }
                    }
                }
            }
            div class="project-body" {
                div class="project-story" {
                    div class="prose" {
                        h2 { "Overview" }
                        @if p.description.is_empty() {
                            p { (p.name) " is built with Rust." }
                        } @else {
                            @for para in p.description.split("\n\n") { p { (para.trim()) } }
                        }
                        @if p.slug == "octasine" {
                            h2 { "Why did my session reopen on the first patch?" }
                            p {
                                "A patch bank stores the sounds; the selected patch tells OctaSine which one to play. In a CLAP state test with OctaSine v0.9.1 for Linux, a fresh instance restored both the eighth patch and its edited parameter. With the selection missing from the same bank, the plug-in opened on the first patch instead. The edit was still there in the eighth slot."
                            }
                            p {
                                "If a session opens with the wrong sound, check the original patch slot before recreating it. To check recall in your own workstation, select a patch other than the first, change one control, save a copy of the session, then reopen it and check both the slot and the control."
                            }
                            p { a href="https://github.com/greatest-ape/OctaSine/releases/tag/v0.9.1" { "OctaSine v0.9.1 patch-recall release notes" } }
                        }
                        @if p.slug == "spotify-player" {
                            h2 { "Where will the music play?" }
                            p {
                                "To hear music on the computer running the terminal, use a build with an audio backend. In v0.26.0, the default Cargo build includes Rodio and registers spotify-player as a Spotify Connect device."
                            }
                            p {
                                "If music should come from another device, open Spotify on that device. In the terminal, press " kbd { "D" } " to list devices, then select it with " kbd { "Enter" } ". This is the playback path for the project's v0.26.0 Docker image: it can control another player, but it is built without local streaming."
                            }
                            p {
                                a href="https://github.com/aome510/spotify-player/blob/v0.26.0/README.md#streaming" { "Audio backend options" }
                                " · "
                                a href="https://github.com/aome510/spotify-player/blob/v0.26.0/Dockerfile" { "Docker build settings" }
                            }
                        }
                        (super::spotify_context::sibling_note(&p.slug))
                        (super::lrclib_context::player_note(&p.slug))
                        @if p.slug == "figma" {
                            p {
                                "Read Figma Engineering on the "
                                a href="https://www.figma.com/blog/rust-in-production-at-figma/" { "multiplayer server rewrite" }
                                " and on how the "
                                a href="https://www.figma.com/blog/how-figma-draws-inspiration-from-the-gaming-world/" { "browser canvas and UI fit together" }
                                "."
                            }
                        }
                    }
                    (super::language_share::section(p))
                    (reading(p))
                }
                aside class="project-meta" {
                    h2 { "Project details" }
                    dl {
                        dt { "Stars" } dd { (format_stars(p.stars)) }
                        @if let Some(forks) = p.forks {
                            dt { "Forks" } dd { (format_stars(Some(forks))) }
                        }
                        @if let (Some(at), Some(date)) = (&p.last_commit_at, p.last_commit_date()) {
                            dt { "Last commit" } dd { time datetime=(at) { (date) } }
                        }
                        @if !super::language_share::has_answer(p) && let Some(share) = super::language_share::rust_percent(p) {
                            dt { "Rust code" } dd { (share) }
                        }
                        dt { "License" } dd { (p.license.as_deref().unwrap_or("Unknown")) }
                        dt { "Listed" } dd { (p.created_at.get(..10).unwrap_or(&p.created_at)) }
                    }
                    @if !stack.is_empty() {
                        h3 { "Rust stack" }
                        div class="pills" { @for s in &stack { span class="pill" { (s) } } }
                    }
                    @if payments_enabled {
                        form method="post" action="/api/checkout" {
                            input type="hidden" name="project_slug" value=(p.slug);
                            button type="submit" class="btn btn-small" { "Feature this project" }
                            p class="small muted" { "$299 once · 7 days of highlighted placement and one newsletter feature." }
                        }
                    }
                }
            }
            @if p.slug == "meilisearch" || p.slug == "surrealdb" {
                section class="task-guide prose database-context" aria-labelledby="source-scope-title" {
                    h2 id="source-scope-title" { "Source and deployment scope" }
                    @if p.slug == "meilisearch" {
                        p {
                            "Community and Enterprise code have different license terms. Read the "
                            a href="https://github.com/meilisearch/meilisearch/blob/541dd6e94c5d6101684610b1af1b50c5aa4e2915/LICENSE" { "repository license summary" }
                            " and the license files for your chosen version; the catalog label is not a hosted-service plan."
                        }
                    } @else {
                        p {
                            "FoundationDB support ended in 3.0.0; older deployment advice may describe 2.x. Check the "
                            a href="https://surrealdb.com/docs/reference/cli/db/commands/start" { "current storage-backend documentation" }
                            " and " a href="https://surrealdb.com/docs/manage/self-hosted/deployment-models" { "edition-specific deployment models" }
                            " before planning a deployment."
                        }
                    }
                    p {
                        a href="/categories/databases-search#database-workflows" { "Choose by task: application search or document and graph storage →" }
                    }
                    p class="muted" { "Sources checked " time datetime="2026-10-17" { "October 17, 2026" } "." }
                }
            }
            @if p.slug == "bottom" {
                (super::bottom_context::process_filter(site_url))
            }
            @if p.slug == "niri" {
                (super::niri_context::context(site_url))
            }
            @if p.slug == "rustdesk" {
                section class="task-guide" aria-labelledby="niri-desktop-context" {
                    h2 id="niri-desktop-context" { "Evaluating a Niri desktop?" }
                    p { "Keep compositor setup, screen capture and remote-control requirements separate. This checklist does not establish RustDesk compatibility with a particular desktop configuration." }
                    a href="/projects/niri#niri-compatibility" { "Check Niri applications and desktop services →" }
                    p class="small muted" { "Checklist added November 16, 2026." }
                }
            }
            @if p.slug == "rustpad" {
                (super::rustpad_context::context())
            }
            @if p.slug == "regreet" {
                (super::regreet_context::context())
            }
            @if p.slug == "shadowsocks-rust" {
                (super::shadowsocks_context::context())
            }
            @if p.slug == "tauri" {
                (super::tauri_context::context())
            }
            @if p.slug == "zed" {
                (super::zed_context::context())
            }
            @if p.slug == "winit" {
                (super::winit_context::context())
            }
            @if p.slug == "rustup" {
                (super::rustup_context::context())
            }
            @if p.slug == "pingora" {
                (super::pingora_context::context())
            }
            @if p.slug == "neothesia" {
                (super::neothesia_context::context())
            }
            @if p.slug == "typst" {
                (super::typst_context::context())
            }
            @if p.slug == "dust" {
                (super::dust_context::context())
            }
            @if p.slug == "discord" {
                (super::discord_context::context())
            }
            @if p.slug == "jujutsu" {
                (super::jujutsu_context::context())
            }
            @if p.slug == "starship" {
                (super::starship_context::context())
            }
            @if p.slug == "spotify-player" {
                (super::spotify_context::context())
            }
            @if p.slug == "zola" {
                (super::zola_context::context())
            }
            @if p.slug == "lrclib" {
                (super::lrclib_context::context())
            }
            @if p.slug == "rustscan" {
                (super::rustscan_context::context())
            }
            @if p.slug == "fd" {
                section class="task-guide prose" aria-labelledby="fd-content-search" {
                    h2 id="fd-content-search" { "Searching for text rather than a filename?" }
                    p { "Use fd to find paths by name. To look inside files instead, "
                        a href="/guides/ripgrep-hidden-ignored-files" { "see which files ripgrep includes in a text search" } "." }
                }
            }
            @if p.slug == "rustic" {
                section class="task-guide prose" aria-labelledby="rustic-repository-safety" {
                    h2 id="rustic-repository-safety" { "Check repository access before switching backup tools" }
                    p {
                        "Using the same repository format is not a guarantee that two clients can write safely at the same time. "
                        "Read the "
                        a href="https://rustic.cli.rs/docs/FAQ.html#can-i-use-rustic-with-my-existing-restic-repositories" {
                            "official mixed-client locking and pruning guidance"
                        }
                        " before using rustic with an existing restic repository. Keep restic prune from overlapping any rustic writes."
                    }
                    p {
                        "For a first trial, use a separate disposable repository and restore into a separate directory. "
                        "Compare the restored files with the originals before deciding whether the tool fits your backup workflow. "
                        "A completed backup command alone is not a restore check."
                    }
                    p class="muted" { "Source checked " time datetime="2026-10-27" { "October 27, 2026" } "." }
                }
            }
            @if p.slug == "warp" {
                section class="task-guide prose warp-context" aria-labelledby="warp-tools-title" {
                    h2 id="warp-tools-title" { "Warp terminal or the warp web framework?" }
                    p {
                        "This listing is for Warp’s terminal and development environment. "
                        "If you want to build an HTTP server in Rust, the separate "
                        a href="https://docs.rs/warp/latest/warp/" { "warp web framework" }
                        " is the project to look at. Sharing a name does not make them the same tool."
                    }
                    p {
                        "For the terminal client’s licensing boundaries, read the "
                        a href="https://github.com/warpdotdev/warp#licensing" { "official repository’s licensing section" }
                        ". Do not treat the client’s open-source licenses as a promise that every hosted feature is free or open source."
                    }
                    p {
                        "Choosing a command-line setup? "
                        a href="/guides/rust-terminal-tools" { "Compare terminal, shell, history and file-manager roles →" }
                    }
                    p class="muted" { "Sources checked " time datetime="2026-10-15" { "October 15, 2026" } "." }
                }
            }
            @if p.slug == "fish" {
                section class="task-guide prose fish-context" aria-labelledby="fish-tools-title" {
                    h2 id="fish-tools-title" { "Fish, fish-lsp or rust-analyzer?" }
                    p {
                        "The shell and the language server are different projects. Fish 4.0 moved the shell’s C++ implementation to Rust; "
                        "that does not make its scripts, supporting tools or editor integrations Rust programs. "
                        a href="https://fishshell.com/blog/rustport/" { "Read the Fish team’s account of the port." }
                    }
                    ul {
                        li {
                            strong { "Want an interactive shell? " }
                            "Use Fish for running commands, with built-in autosuggestions and tab completion. "
                            "After installing it, try a session by running " code { "fish" } "; use " code { "exit" }
                            " to return to your previous shell. You do not need to change your login shell for this trial. "
                            a href="https://fishshell.com/docs/current/index.html#starting-and-exiting" { "Fish setup instructions" }
                        }
                        li {
                            strong { "Editing .fish scripts? " }
                            a href="https://www.fish-lsp.dev/docs/introduction" { "fish-lsp" }
                            " adds editor features for the Fish language. It is a separate "
                            a href="https://www.fish-lsp.dev/docs/how-it-works" { "TypeScript language server" }
                            ", not the Rust rewrite of the shell. Follow its client-specific setup; Fish’s interactive completions are a different feature."
                        }
                        li {
                            strong { "Editing Rust source files? " }
                            a href="https://rust-analyzer.github.io/" { "rust-analyzer" }
                            " provides language-server support for Rust code. Choose the server for the language you are editing, not the language your shell was built with."
                        }
                    }
                    p {
                        "Choosing the rest of your command-line setup? "
                        a href="/guides/rust-terminal-tools" { "Compare terminal, shell, history and file-manager roles →" }
                    }
                    p class="muted" { "Sources checked " time datetime="2026-10-14" { "October 14, 2026" } "." }
                }
            }
            @if p.slug == "polars" {
                (super::csv_discovery::polars_context())
            }
            @if let Some(newsletter) = newsletter {
                (super::pages::newsletter_form(newsletter, None, ""))
            }
            @if !related.is_empty() {
                section class="related" {
                    h2 { "More like this" }
                    (project_grid(related))
                }
            }
        }
    }
}

fn reading(p: &Project) -> Markup {
    let mut guides = Vec::new();
    if super::self_hosted_guide::APPS.contains(&p.slug.as_str()) {
        guides.push((
            "hosting-guide-title",
            "self-hosted-rust-apps",
            "Self-hosting 12 Rust apps",
            "Compare memory use and setup requirements.",
        ));
    }
    if super::rewrites_guide::lists(&p.slug) {
        guides.push((
            "rewrites-guide-title",
            "apps-rewritten-in-rust",
            "Apps rewritten in Rust",
            "What 42 apps and tools were written in before, and what changed.",
        ));
    }
    if matches!(p.slug.as_str(), "tauri" | "dioxus" | "egui") {
        guides.push((
            "gui-guide-title",
            "rust-gui-frameworks",
            "Rust GUI frameworks compared",
            "The same app in Tauri, Dioxus, egui, Iced, Slint and GPUI: size, memory and startup.",
        ));
    }
    if matches!(p.slug.as_str(), "leptos" | "dioxus") {
        guides.push((
            "frontend-guide-title",
            "rust-frontend-frameworks",
            "Rust frontend frameworks compared",
            "The same web app in Leptos, Dioxus, Yew and Sycamore: download size, load time and updates.",
        ));
    }
    if super::windows_guide::lists(&p.slug) {
        guides.push((
            "windows-guide-title",
            "rust-apps-for-windows",
            "Rust apps for Windows",
            "Signed installers, winget IDs and ARM64 downloads for 30 apps.",
        ));
    }
    match p.slug.as_str() {
        "uv" => guides.push((
            "uv-guide-title",
            "uv-lock-check-vs-sync",
            "When to use uv lock --check, sync --locked or sync --frozen",
            "See what each command checks before you run it in CI.",
        )),
        "vaultwarden" => guides.push((
            "backup-guide-title",
            "vaultwarden-backup-restore",
            "Back up and restore Vaultwarden",
            "What to include and how to verify a restore.",
        )),
        "fclones" => guides.push((
            "cleanup-guide-title",
            "fclones-duplicate-cleanup",
            "Remove duplicate files with fclones",
            "Choose which copy to keep before removing anything.",
        )),
        "alacritty" | "nushell" | "atuin" | "yazi" => guides.push((
            "terminal-guide-title",
            "rust-terminal-tools",
            "Rust terminal tools",
            "Compare Alacritty, Nushell, Atuin and Yazi by role.",
        )),
        "zed" | "lapce" => guides.push((
            "editor-guide-title",
            "zed-vs-lapce",
            "Zed vs Lapce",
            "Compare language support, remote work and collaboration.",
        )),
        "difftastic" | "gitui" => guides.push((
            "difftastic-guide-title",
            "difftastic-vs-git-diff",
            "Difftastic vs git diff",
            "Try structural review on a disposable change while keeping native Git output for patches.",
        )),
        "dufs" | "miniserve" => guides.push((
            "file-server-guide-title",
            "dufs-vs-miniserve",
            "Dufs vs miniserve",
            "Compare account rules, browser uploads and DAV writes across fourteen checks.",
        )),
        "qsv" => guides.push((
            "qsv-guide-title",
            "qsv-csv-validation",
            "Validate a CSV before import with qsv",
            "Test readability, schema validity and destination rules with six fixtures.",
        )),
        "polars" => guides.push((
            "polars-csv-guide-title",
            "polars-csv-schema-inference",
            "Keep leading zeros in Polars",
            "Test IDs and mixed values beyond the inference sample.",
        )),
        "hurl" => guides.push((
            "hurl-guide-title",
            "hurl-http-tests",
            "Test a local HTTP endpoint with Hurl",
            "Check status, headers and JSON, then prove the test catches a broken response.",
        )),
        "pueue" => guides.push((
            "pueue-guide-title",
            "pueue-task-queue",
            "Did the Pueue task succeed or only finish?",
            "Check task acceptance, process success and output separately.",
        )),
        "rustic" => guides.push((
            "rustic-guide-title",
            "rustic-backup-restore",
            "Test a rustic backup",
            "Restore files from a disposable repository and verify their contents.",
        )),

        _ => {}
    }
    if matches!(p.slug.as_str(), "uv" | "ruff" | "polars") {
        guides.push((
            "python-guide-title",
            "rust-python-tools",
            "Rust-powered Python tools: uv, Ruff and Polars",
            "Where each fits in a Python workflow.",
        ));
    }
    html! {
        @if !guides.is_empty() {
            section class="project-reading" aria-labelledby="related-guides" {
                h2 id="related-guides" { "Related guides" }
                @for (id, path, title, note) in guides {
                    a id=(id) href={ "/guides/" (path) } {
                        svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true" {
                            path d="M5 19V5a2 2 0 0 1 2-2h12v14H7a2 2 0 0 0 0 4h12v-4M9 7h6M9 10h4" {}
                        }
                        span { strong { (title) } span { (note) } }
                        span aria-hidden="true" { "→" }
                    }
                }
                @if matches!(p.slug.as_str(), "zed" | "lapce") {
                    p {
                        "Only need to edit a short example together in a browser? "
                        a href="/projects/rustpad#rustpad-evaluation" { "Evaluate Rustpad as a shared scratchpad" }
                        "; check document retention rather than treating a pad as a replacement for your project editor."
                    }
                }
            }
        }
    }
}
