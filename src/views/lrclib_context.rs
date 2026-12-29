//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const SITE: &str = "https://lrclib.net";
const DOCS: &str = "https://lrclib.net/docs";
const RATE_LIMITS: &str = "https://lrclib.net/docs#implementation-requirements-rate-limiting";
const DUMPS: &str = "https://lrclib.net/db-dumps";
const LRCGET: &str = "https://github.com/tranxuanthang/lrcget";
const README: &str = "https://github.com/tranxuanthang/lrclib#database-configuration";
/// Listed players whose source code calls LRCLIB.
const PLAYERS: [&str; 3] = ["sonora", "kopuz", "musicat"];

const LOOKUP: &str = "curl -sG https://lrclib.net/api/get \\
  -A 'MyPlayer/1.0 (https://example.com)' \\
  --data-urlencode 'artist_name=Toto' \\
  --data-urlencode 'track_name=Africa' \\
  -d duration=295 \\
  | jq -r '.syncedLyrics // empty' > 'Toto - Africa.lrc'";
const SEARCH: &str = "curl -sG https://lrclib.net/api/v2/search \\
  -A 'MyPlayer/1.0 (https://example.com)' \\
  --data-urlencode 'q=toto africa'";
const SELF_HOST: &str = "git clone https://github.com/tranxuanthang/lrclib
cd lrclib
cargo build --release
./target/release/lrclib serve --database db.sqlite3";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="lrclib"
            data-ph-capture-attribute-bwr-surface="lrclib_usage"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

fn listed(slug: &str, name: &str) -> Markup {
    html! {
        a href={ "/projects/" (slug) }
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="lrclib_usage"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose lrclib-context" aria-labelledby="lrclib-find" {
            h2 id="lrclib-find" { "Three ways to get lyrics from LRCLIB" }
            ul {
                li { strong { "For one song, " } "search on " (outbound(SITE, "website_visit", "lrclib.net")) ". You don't need an account." }
                li {
                    strong { "For a folder of music files, " } "use " (outbound(LRCGET, "repository_visit", "LRCGET"))
                    ", a free desktop app by the same developer. It looks up each song and saves an " code { ".lrc" } " file next to it."
                }
                li {
                    strong { "While you listen, " } "use a player that finds lyrics for you. "
                    (listed("sonora", "Sonora")) ", " (listed("kopuz", "Kopuz")) " and " (listed("musicat", "Musicat"))
                    " use LRCLIB as one of their sources, and all three are in this directory."
                }
            }

            h2 id="lrclib-api" { "Get synced lyrics from the API" }
            p {
                "Send the artist, the title and the length in seconds. This saves the lyrics as an " code { ".lrc" } " file (you need "
                code { "curl" } " and " code { "jq" } "):"
            }
            pre { code { (LOOKUP) } }
            p {
                "Put your own app's name and link after " code { "-A" } ". LRCLIB asks every app to identify itself. If the file is empty, there was no match, or that song has no synced lyrics."
            }
            p {
                strong { "Always send the length. " } "We looked up 20 well-known songs in three ways:"
            }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Lookup results for 20 songs, scroll horizontally" {
                table class="task-table" {
                    thead { tr { th scope="col" { "What we sent" } th scope="col" { "Songs found" } th scope="col" { "What came back" } } }
                    tbody {
                        tr { th scope="row" { "Artist and title" } td { "20 of 20" } td { "At least 3 were a different recording. For Toto's \"Africa\" we got a version of 8:19 instead of 4:55, so the lyrics would not line up." } }
                        tr { th scope="row" { "Artist, title and length" } td { "20 of 20" } td { "Every one was within 2 seconds of the length we sent" } }
                        tr { th scope="row" { "The same, plus an album name we made up (\"My Playlist\")" } td { "1 of 20" } td { "The rest failed with a 404 error. The one that worked really is stored under that album name too." } }
                    }
                }
            }

            h2 id="lrclib-404" { "If you get \"Failed to find specified track\"" }
            ol {
                li {
                    strong { "Leave out the album name. " } "It has to match LRCLIB's record, so \"Greatest Hits\" and \"Greatest Hits (Remastered)\" count as different albums. Capital letters don't matter."
                }
                li {
                    strong { "Check the length. " } "It can be off by up to 2 seconds. Send seconds, not milliseconds: "
                    code { "295000" } " gives the error \"must be between 1 and 3600\"."
                }
                li {
                    strong { "Search instead, " } "then pick the result with the right length and get its lyrics from " code { "/api/get/" } " plus its " code { "id" } ":"
                }
            }
            pre { code { (SEARCH) } }
            p {
                "This newer search is still in beta and leaves out the lyrics text. For our 20 songs, a typical answer was 4.5 KB, against 229 KB from the older " code { "/api/search" }
                ". Both return at most 20 results. With separate fields instead of " code { "q" } ", " code { "artist_name" } " on its own returns nothing: add " code { "track_name" } "."
            }
            p {
                "Looking up a whole library? Send one request at a time. The limit is "
                (outbound(RATE_LIMITS, "docs_visit", "about 90 requests a minute"))
                " if your app identifies itself and about 45 if it doesn't. After a 429 error, wait the number of seconds in the " code { "Retry-After" } " header. The "
                (outbound(DOCS, "docs_visit", "API documentation")) " covers the rest, including how to add lyrics."
            }

            h2 id="lrclib-self-host" { "Run your own LRCLIB server" }
            p { "With Rust installed, this builds the server and starts it on port 3300:" }
            pre { code { (SELF_HOST) } }
            ul {
                li {
                    strong { "It starts with no lyrics. " } "To fill it, download a " (outbound(DUMPS, "download_visit", "copy of LRCLIB's database"))
                    ". The December 12, 2026 one is 34 GB with only the latest lyrics, or 79 GB with older versions and word-by-word timing. Unpack the file first, then pass it to " code { "--database" } ". You need more disk space than those sizes, because they are compressed."
                }
                li {
                    strong { "Keep it off the public internet, or put a proxy in front. " } "It accepts connections from other computers by default, and the request limits on lrclib.net are not part of the public code."
                }
                li {
                    strong { "On a small server, lower the memory settings. " } "The defaults suit a large one: up to 256 MB of cache for each of up to 16 database connections. The "
                    (outbound(README, "docs_visit", "README")) " lists the settings to change, but the default values it gives are out of date."
                }
                li {
                    strong { "New lyrics can take a while to show up. " } "The server remembers failed lookups for up to a day: when we added a song it had just failed to find, the same request still failed until we restarted it. Search picks up new songs every 5 minutes, and it also remembers earlier results."
                }
            }
            p class="muted" {
                "Tested on " time datetime="2026-12-29" { "December 29, 2026" }
                " against lrclib.net, and on a server built from the code of December 12, 2026. We tested our own server with one song and did not download the database copies."
            }
        }
    }
}

/// One line on the listed music players that use LRCLIB.
pub fn player_note(slug: &str) -> Markup {
    html! {
        @if PLAYERS.contains(&slug) {
            p {
                "It can get lyrics from "
                a href="/projects/lrclib"
                    data-ph-capture-attribute-bwr-action="project_open"
                    data-ph-capture-attribute-bwr-project="lrclib"
                    data-ph-capture-attribute-bwr-surface="lrclib_player_note"
                    data-ph-capture-attribute-bwr-schema="1" { "LRCLIB" }
                ", a free lyrics database whose server is also written in Rust."
            }
        }
    }
}
