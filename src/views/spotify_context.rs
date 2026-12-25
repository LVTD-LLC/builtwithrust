//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const DESKTOP_POST: &str = "https://engineering.atspotify.com/2021/04/building-the-future-of-our-desktop-apps";
const RESOLVER: &str = "https://github.com/spotify/confidence-resolver";
const RUST_SDK: &str = "https://github.com/spotify/confidence-sdk-rust";
const SOLOIST: &str = "https://github.com/spotify/soloist";
const LIBRESPOT: &str = "https://github.com/librespot-org/librespot";
const CLIENT_ID: &str = "https://github.com/aome510/spotify-player/blob/v0.26.0/README.md#client-id-and-rate-limits";
const API_ACCESS: &str = "https://developer.spotify.com/personal/documentation/web-api/concepts/apps";
const API_QUOTA: &str = "https://developer.spotify.com/blog/2026-07-23-web-api-quota-updates";

/// Listings whose readers may be choosing between the same clients.
const SIBLINGS: &[&str] = &["ncspot", "psst", "spotifyd", "sonora"];

/// A listed client: opens its page here.
fn listed(slug: &str, name: &str) -> Markup {
    html! {
        a href={ "/projects/" (slug) } data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="spotify_rust_clients"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose spotify-context" aria-labelledby="spotify-rust" {
            h2 id="spotify-rust" { "Is Spotify itself written in Rust?" }
            p {
                "Not that Spotify has said. spotify_player is an independent project, and we found no announcement of a Rust version of Spotify's own apps. "
                "What Spotify has published:"
            }
            ul {
                li {
                    strong { "The desktop app. " }
                    "Its interface is a React and TypeScript web app, shown in an embedded copy of Chromium on top of Spotify's C++ code, as "
                    a href=(DESKTOP_POST) { "Spotify's engineers described it in 2021" } "."
                }
                li {
                    strong { "Open source. " }
                    "Two of the roughly 290 public repositories in Spotify's GitHub organization are mainly Rust. Both belong to Confidence, its feature-flag service: "
                    a href=(RESOLVER) { "the flag resolver" } " and " a href=(RUST_SDK) { "the Rust SDK" } "."
                }
                li {
                    strong { "Soloist. " }
                    a href=(SOLOIST) { "Spotify's official player without a screen" }
                    " runs on Linux, macOS and Windows and uses the same playback engine as its other apps. Its README doesn't name the language."
                }
            }

            h3 id="spotify-rust-clients" { "Spotify clients that are written in Rust" }
            p { "All of these are unofficial, and all need Spotify Premium to play music. Pick by where you want to control it:" }
            ul {
                li {
                    strong { "In a terminal: " }
                    "spotify_player (this page) shows synced lyrics and can control playback on your other devices. "
                    (listed("ncspot", "ncspot")) " is a simpler player with Vim keys, and also runs on the BSDs."
                }
                li {
                    strong { "In a desktop window: " }
                    a href="https://github.com/crmne/spotifast" { "Spotifast" }
                    " covers your library, podcasts, lyrics and Spotify Connect, and asks you to register your own Spotify Client ID. "
                    (listed("psst", "Psst")) " is smaller, needs your own Client ID too, and calls itself very early in development. "
                    (listed("sonora", "Sonora")) " plays other streaming services and local files as well."
                }
                li {
                    strong { "Either one: " }
                    a href="https://github.com/LargeModGames/spotatui" { "Spotatui" }
                    " has a terminal app and a desktop app that share one login, with no Client ID to set up."
                }
                li {
                    strong { "From the Spotify app on your phone: " }
                    (listed("spotifyd", "Spotifyd"))
                    " runs in the background on Linux or macOS and appears in Spotify's device list. It has no interface of its own."
                }
            }
            p {
                "Several of them, including spotify_player, ncspot and Spotifyd, play music through "
                a href=(LIBRESPOT) { "librespot" } ", an open-source Rust library that speaks Spotify's protocol."
            }

            h3 id="spotify-client-id" { "If spotify_player shows \"429 Too Many Requests\"" }
            p {
                "By default, spotify_player identifies itself to Spotify with ncspot's Client ID. Many people share that ID, so its request limit can run out even if you have barely used the app. "
                "The project " a href=(CLIENT_ID) { "recommends registering your own" } ": create an app in Spotify's developer dashboard, add "
                code { "http://127.0.0.1:8989/login" } " as a redirect URI, put the ID in " code { "client_id" } " in " code { "app.toml" }
                ", then run " code { "spotify_player authenticate" } "."
            }
            p {
                "Your account " a href=(API_ACCESS) { "needs Premium for this" } ". You can register a separate ID for each client, but since July 2026 Spotify "
                a href=(API_QUOTA) { "counts the quota per developer account" } ", so they all draw on the same one."
            }
            p class="muted" {
                "Sources checked " time datetime="2026-12-25" { "December 25, 2026" }
                ": each project's README and Spotify's own posts. We did not install or compare the clients."
            }
        }
    }
}

/// One line on the other Spotify clients' listings, pointing at the comparison.
pub fn sibling_note(slug: &str) -> Markup {
    html! {
        @if SIBLINGS.contains(&slug) {
            p {
                "Still choosing? "
                a href="/projects/spotify-player#spotify-rust-clients"
                    data-ph-capture-attribute-bwr-action="project_open"
                    data-ph-capture-attribute-bwr-project="spotify-player"
                    data-ph-capture-attribute-bwr-surface="spotify_rust_clients"
                    data-ph-capture-attribute-bwr-schema="1" { "Compare Spotify clients written in Rust" }
                "."
            }
        }
    }
}
