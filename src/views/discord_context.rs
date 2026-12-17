//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const PATCH_NOTES: &str = "https://discord.com/blog/discord-patch-notes-december-14-2026";
const CTO_POST: &str = "https://x.com/svishnevskiy/status/2118081920194203799";
const INFOQ: &str = "https://www.infoq.com/news/2026/11/discord-rust-rewrite-gpui-zed/";
const GPUI: &str = "https://github.com/zed-industries/gpui";
const ELIXIR_NIF: &str = "https://discord.com/blog/using-rust-to-scale-elixir-for-11-million-concurrent-users";
const READ_STATES: &str = "https://discord.com/blog/why-discord-is-switching-from-go-to-rust";
const MESSAGES: &str = "https://discord.com/blog/how-discord-stores-trillions-of-messages";

pub fn context() -> Markup {
    html! {
        section class="task-guide prose discord-context" aria-labelledby="discord-rust" {
            h2 id="discord-rust" { "Is Discord written in Rust?" }
            p {
                "Partly, and a lot more of it is about to be. Discord has used Rust since at least 2019, "
                "but only in specific places: a few backend services, its message storage layer, and performance-critical parts of the app. "
                "The apps most people use today are built on Electron on desktop and React Native on mobile. "
                "In December 2026 Discord began testing Phoenix, a version of the apps rewritten in Rust."
            }

            h3 id="discord-phoenix" { "Discord Phoenix: the apps rewritten in Rust" }
            ul {
                li {
                    strong { "What it is. " }
                    "Discord calls Phoenix \"our Rust rewrite of the clients\". It released Phoenix to Nitro Early Access on "
                    time datetime="2026-12-10" { "December 10, 2026" }
                    ", rolling out to desktop, iOS and Android ("
                    a href=(PATCH_NOTES) { "Discord patch notes, December 14, 2026" } ")."
                }
                li {
                    strong { "How to try it. " }
                    "If you have Nitro, update the app, search your settings for \"Phoenix\" and opt in. "
                    "For now, Discord offers the opt-in to Nitro users only."
                }
                li {
                    strong { "What it is built with. " }
                    "Discord's CTO, Stanislav Vishnevskiy, "
                    a href=(CTO_POST) { "said" }
                    " that Electron and React Native both go away. The desktop app draws its interface with "
                    a href=(GPUI) { "GPUI" } ", the GPU-accelerated Rust UI framework made for the "
                    a href="/projects/zed" { "Zed" } " editor. It is not " a href="/projects/tauri" { "Tauri" }
                    ", which would show a web interface in the system webview. "
                    "On phones, the interface stays native and shares Rust app code with desktop (quoted by "
                    a href=(INFOQ) { "InfoQ" } ")."
                }
                li {
                    strong { "Is it faster? " }
                    "Discord says Phoenix performs significantly better than the current apps. "
                    "We have not measured it, and Discord's notes give no date for when it reaches everyone."
                }
            }

            h3 id="discord-rust-timeline" { "Where Discord already used Rust" }
            p { "Each item is from Discord's own engineering blog." }
            ol {
                li {
                    strong { time datetime="2019-05-17" { "May 2019" } ". " }
                    "A Rust data structure (a sorted set, called from Elixir through "
                    a href="https://github.com/rusterlium/rustler" { "Rustler" }
                    ") sped up the member list, the column of people beside every chat. Discord wrote that it powered every server, while its core services stayed in Elixir. "
                    a href=(ELIXIR_NIF) { "Using Rust to Scale Elixir" } "."
                }
                li {
                    strong { time datetime="2020-02-04" { "February 2020" } ". " }
                    "The Read States service, which tracks which messages you have read, was moved from Go to Rust "
                    "because Go's garbage collector caused latency spikes roughly every two minutes. It runs on Tokio. "
                    "The same post lists Rust in the game SDK, video capture and encoding for Go Live, and several backend services. "
                    a href=(READ_STATES) { "Why Discord is switching from Go to Rust" } "."
                }
                li {
                    strong { time datetime="2023-03-06" { "March 2023" } ". " }
                    "When Discord moved its messages from Cassandra to ScyllaDB, it put new data services written in Rust between its API and the database, "
                    "and wrote the tool that migrated the messages in Rust too. "
                    a href=(MESSAGES) { "How Discord Stores Trillions of Messages" } "."
                }
                li {
                    strong { time datetime="2026-12-10" { "December 2026" } ". " }
                    "Phoenix, the Rust apps, reach Nitro Early Access."
                }
            }

            h3 id="discord-not-rust" { "What is not Rust" }
            ul {
                li { "The current desktop app (Electron) and mobile apps (React Native), until Phoenix replaces them." }
                li { "Discord's real-time core, which it described as Elixir-based when it explained the Rust sorted set." }
                li { "Discord does not publish its source code, so the stack shown on this page lists only libraries Discord has named." }
            }
            p {
                "Other Rust apps that talk to people: the " a href="/categories/communication" { "communication category" }
                ", including " a href="/projects/halloy" { "Halloy" } " for IRC. For desktop apps with a Rust interface, see "
                a href="/projects/zed" { "Zed" } " and the " a href="/categories/frameworks" { "Rust frameworks" } "."
            }
            p class="muted" {
                "Sources checked "
                time datetime="2026-12-17" { "December 17, 2026" }
                ". Phoenix details come from Discord's patch notes and its CTO's public post; we have not run Phoenix."
            }
        }
    }
}
