use crate::db::Project;
use maud::{Markup, html};

/// One listed game-category project and what its repository showed when checked.
struct Entry {
    slug: &'static str,
    name: &'static str,
    note: &'static str,
    languages: &'static str,
    latest: &'static str,
}

struct Group {
    id: &'static str,
    title: &'static str,
    intro: &'static str,
    entries: &'static [Entry],
}

const CHECKED: &str = "2026-12-20";
const CHECKED_LABEL: &str = "December 20, 2026";

const GROUPS: &[Group] = &[
    Group {
        id: "rust-games-original",
        title: "Original games written in Rust",
        intro: "Games designed from scratch, with almost all of their code in Rust. Several are still updated; others are finished or dormant, so check the latest release before you expect fixes.",
        entries: &[
            Entry {
                slug: "veloren",
                name: "Veloren",
                note: "multiplayer voxel RPG. Most of the non-Rust code is Fluent translation files.",
                languages: "Rust 74.8%, Fluent 23.5%",
                latest: "v0.18.0, January 2026 (GitLab)",
            },
            Entry {
                slug: "jumpy",
                name: "Fish Folk: Jumpy",
                note: "pixel-art multiplayer 2D shooter.",
                languages: "Rust 96.1%",
                latest: "v0.12.2, September 2024",
            },
            Entry {
                slug: "sulis",
                name: "Sulis",
                note: "turn-based tactical RPG. Campaign scripting is in Lua.",
                languages: "Rust 84.1%, Lua 15.9%",
                latest: "1.0.0, July 2023",
            },
            Entry {
                slug: "mk48",
                name: "Mk48.io",
                note: "multiplayer naval combat in the browser.",
                languages: "Rust 94.6%",
                latest: "no recent release; last push August 2025",
            },
            Entry {
                slug: "minesweeper-io",
                name: "Minesweeper-io",
                note: "solo or multiplayer Minesweeper with replays.",
                languages: "Rust 88.4%, CSS 9.8%",
                latest: "v0.0.1, April 2026",
            },
            Entry {
                slug: "dose-response",
                name: "Dose Response",
                note: "open-world roguelike about addiction.",
                languages: "Rust 97.4%",
                latest: "last push December 2026",
            },
            Entry {
                slug: "recwars",
                name: "RecWars",
                note: "top-down vehicle shooter for desktop and browser.",
                languages: "Rust 98.2%",
                latest: "v0.1.5, July 2023",
            },
            Entry {
                slug: "abstreet",
                name: "A/B Street",
                note: "traffic simulation game for redesigning real streets. Since 2025 its developers work on newer planning tools instead.",
                languages: "Rust 98.0%",
                latest: "v0.3.49, January 2024; last push September 2025",
            },
            Entry {
                slug: "citybound",
                name: "Citybound",
                note: "experimental multiplayer city builder. Its interface runs in a browser, which accounts for most of the JavaScript and TypeScript.",
                languages: "Rust 84.0%, JavaScript 7.4%, TypeScript 6.9%",
                latest: "no GitHub release; last push January 2023",
            },
            Entry {
                slug: "zemeroth",
                name: "Zemeroth",
                note: "turn-based hexagonal tactics.",
                languages: "Rust 99.7%",
                latest: "no GitHub release; last push March 2024",
            },
            Entry {
                slug: "rusted-ruins",
                name: "Rusted Ruins",
                note: "pixel-art exploration and crafting.",
                languages: "Rust 97.6%",
                latest: "no GitHub release; last push April 2023",
            },
            Entry {
                slug: "punchy",
                name: "Fish Folk: Punchy",
                note: "early-stage beat-em-up built with Bevy.",
                languages: "Rust 91.2%",
                latest: "v0.3.0, January 2023",
            },
            Entry {
                slug: "fish-game",
                name: "Fish Game (Macroquad)",
                note: "networking demo. The repository is archived.",
                languages: "Rust 95.5%",
                latest: "archived; last push May 2022",
            },
        ],
    },
    Group {
        id: "rust-games-rebuilt",
        title: "Classic games rebuilt in Rust",
        intro: "Rust reimplementations of existing games. The engine is new Rust code, but the client rewrites below need game files you already own; they do not include the original game.",
        entries: &[
            Entry {
                slug: "doukutsu-rs",
                name: "doukutsu-rs",
                note: "Cave Story engine. Needs the freeware data files or a supported copy of Cave Story+.",
                languages: "Rust 98.6%",
                latest: "1.0.0, June 2026",
            },
            Entry {
                slug: "horizon",
                name: "Horizon",
                note: "Minecraft: Java Edition rewrite. Needs your own copy of Java Edition; it ships no Minecraft files.",
                languages: "Rust 86.8%, Python 10.1%",
                latest: "launcher 0.2.110, December 2026",
            },
            Entry {
                slug: "vange-rs",
                name: "Vange-rs",
                note: "Vangers engine. Needs the original game data.",
                languages: "Rust 87.9%",
                latest: "last push December 2026",
            },
            Entry {
                slug: "pumpkin",
                name: "Pumpkin",
                note: "Minecraft server, not a client. Players join it with a Java Edition client; Bedrock support is a work in progress.",
                languages: "Rust 99.9%",
                latest: "0.3.0, December 2026",
            },
        ],
    },
    Group {
        id: "rust-games-emulators",
        title: "Emulators and players",
        intro: "These run games made for other systems. The emulator is Rust; the games are not.",
        entries: &[
            Entry {
                slug: "ruffle",
                name: "Ruffle",
                note: "Flash player for desktop and web. The ActionScript and TypeScript are its built-in Flash classes and web extension.",
                languages: "Rust 80.1%, ActionScript 7.6%, TypeScript 5.0%",
                latest: "v0.8.0, November 2026",
            },
            Entry {
                slug: "tetanes",
                name: "TetaNES",
                note: "NES emulator for desktop and browser.",
                languages: "Rust 99.6%",
                latest: "1.0.0, November 2026",
            },
            Entry {
                slug: "jgenesis",
                name: "jgenesis",
                note: "multi-console emulator for Sega, Nintendo and PC Engine systems.",
                languages: "Rust 97.9%",
                latest: "v0.15.1, November 2026",
            },
            Entry {
                slug: "boytacean",
                name: "Boytacean",
                note: "Game Boy and Game Boy Color in the browser.",
                languages: "Rust 80.3%, TypeScript 10.9%",
                latest: "0.16.1, December 2026",
            },
        ],
    },
    Group {
        id: "rust-games-tools",
        title: "Tools for games, not games",
        intro: "Useful if you play, but you do not play them. Two are Tauri apps, so a large share of their code is a web interface.",
        entries: &[
            Entry {
                slug: "arnis",
                name: "Arnis",
                note: "generates Minecraft worlds of real places.",
                languages: "Rust 92.1%",
                latest: "v3.5.0, November 2026",
            },
            Entry {
                slug: "modrinth-app",
                name: "Modrinth App",
                note: "Minecraft mod launcher. Its repository also holds Modrinth's website, so the share is for the whole monorepo.",
                languages: "Rust 44.7%, Vue 31.2%, TypeScript 21.6%",
                latest: "v0.25.0, December 2026",
            },
            Entry {
                slug: "en-croissant",
                name: "En Croissant",
                note: "chess analysis app. Rust runs the Tauri backend; the interface is TypeScript.",
                languages: "TypeScript 76.3%, Rust 20.4%",
                latest: "v0.16.2, December 2026",
            },
            Entry {
                slug: "ferium",
                name: "Ferium",
                note: "command-line Minecraft mod manager.",
                languages: "Rust 99.8%",
                latest: "v4.7.1, September 2024",
            },
            Entry {
                slug: "genact",
                name: "genact",
                note: "prints fake computer activity in a terminal. Fun, but not a game.",
                languages: "Rust 98.3%",
                latest: "v1.6.0, October 2026",
            },
        ],
    },
];

/// Which listed games are actually written in Rust, grouped by what a player can do with them.
/// Rendered only on the canonical first page of the Games category.
pub fn rust_share(site_url: &str, projects: &[Project]) -> Markup {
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

    let title = "Which of these games are written in Rust?";
    let category = format!("{site_url}/categories/games");
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebPageElement",
        "@id": format!("{category}#games-made-with-rust"),
        "name": title,
        "dateModified": CHECKED,
        "isPartOf": { "@id": category, "@type": "CollectionPage" }
    });
    html! {
        section id="games-made-with-rust" aria-labelledby="games-made-with-rust-title" {
            h2 id="games-made-with-rust-title" { (title) }
            p class="guide-intro" {
                "Every listing here uses Rust, but not every one is a game you play from scratch. "
                "Some rebuild a classic and need your own game files, some emulate old consoles, and some are tools for players. "
                "We checked each repository’s language breakdown and latest release on "
                time datetime=(CHECKED) { (CHECKED_LABEL) } "."
            }
            nav class="guide-jump" aria-label="Game types" {
                @for (i, (group, _)) in groups.iter().enumerate() {
                    @if i > 0 { " · " }
                    a href={ "#" (group.id) } { (group.title) }
                }
            }
            @for (group, entries) in &groups {
                h3 id=(group.id) { (group.title) }
                p { (group.intro) }
                ul class="rust-share-list" {
                    @for entry in entries {
                        li {
                            a href={ "/projects/" (entry.slug) }
                                data-ph-capture-attribute-bwr-action="project_open"
                                data-ph-capture-attribute-bwr-project=(entry.slug)
                                data-ph-capture-attribute-bwr-surface="games_rust_share"
                                data-ph-capture-attribute-bwr-schema="1" { strong { (entry.name) } }
                            ": " (entry.note) " "
                            span class="muted" { (entry.languages) " · " (entry.latest) }
                        }
                    }
                }
            }
            h3 id="rust-the-survival-game" { "Looking for Rust, the survival game?" }
            p {
                "Facepunch’s "
                em { "Rust" }
                " is not written in the Rust programming language. It was built on Unity, which uses C#. On "
                time datetime="2026-12-03" { "December 3, 2026" }
                ", Facepunch said it is moving the game to its own engine, where “practically everything uses .NET 11”. "
                "So it is not listed here."
            }
            p class="small muted source-links" {
                "How we measured: the share is the byte count per language that GitHub (or GitLab, for Veloren) reports for each repository’s default branch. "
                "It counts translation files, scripts and web interfaces too, so it shows how much of the repository is Rust, not how much of the game you download. "
                "Sources: "
                a href="https://rust.facepunch.com/news/skin-deep" { "Facepunch’s December 2026 devblog" } ", "
                a href="https://en.wikipedia.org/wiki/Rust_(video_game)" { "Rust (video game) on Wikipedia" } ", "
                a href="https://github.com/doukutsu-rs/doukutsu-rs#data-files" { "doukutsu-rs data files" } ", "
                a href="https://github.com/horizon-rust/horizon" { "Horizon README" } ", "
                a href="https://github.com/kvark/vange-rs" { "vange-rs README" } "."
            }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}
