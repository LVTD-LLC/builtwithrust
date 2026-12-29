//! Native, cached editorial guide: software rewritten in Rust, what it was before and what changed.
//! Dates come from release tags and commits; claims about closed products from their makers (`CHECKED`).
use maud::{Markup, PreEscaped, html};

pub const TITLE: &str = "Apps rewritten in Rust: 42 checked, before and after";
pub const DESCRIPTION: &str = "Discord, the Xbox app, Bun, fish and 38 more: what each was written in, whether the Rust version is out, and what to check before you upgrade.";
const CHECKED: &str = "2026-12-29";
const CHECKED_LABEL: &str = "December 29, 2026";

/// Well-known software whose rewrite its own maker has described.
struct Known {
    name: &'static str,
    slug: Option<&'static str>,
    before: &'static str,
    status: &'static str,
    source: &'static str,
    source_label: &'static str,
}

const KNOWN: &[Known] = &[
    Known {
        name: "Discord",
        slug: Some("discord"),
        before: "Electron (desktop), React Native (phones)",
        status: "In testing since December 10. Nitro subscribers can opt in",
        source: "https://discord.com/blog/discord-patch-notes-december-14-2026",
        source_label: "Discord",
    },
    Known {
        name: "Xbox app for PC",
        slug: None,
        before: "React Native for Windows",
        status: "Preview for Xbox Insiders",
        source: "https://www.techspot.com/news/114980-xbox-pc-app-rewritten-rust-launches-17-seconds.html",
        source_label: "TechSpot",
    },
    Known {
        name: "OpenCode Desktop",
        slug: None,
        before: "Electron",
        status: "Released in 2.6.0, December 17",
        source: "https://opencode.ai/changelog/v2.6.0",
        source_label: "OpenCode",
    },
    Known {
        name: "Ray 4",
        slug: None,
        before: "Electron and React",
        status: "Released November 24",
        source: "https://spatie.be/blog/ray-is-getting-rusty",
        source_label: "Spatie",
    },
    Known {
        name: "Proton Mail for iPhone and Android",
        slug: None,
        before: "Separate iPhone and Android code",
        status: "Released. Rust runs the shared logic; the screens are still Swift and Kotlin",
        source: "https://proton.me/blog/next-generation-proton-mail-mobile-apps",
        source_label: "Proton",
    },
    Known {
        name: "Bun",
        slug: None,
        before: "Zig",
        status: "Released in 1.4.0, August 20. It still contains C++, including the JavaScript engine",
        source: "https://github.com/oven-sh/bun/releases/tag/bun-v1.4.0",
        source_label: "Bun",
    },
    Known {
        name: "pnpm",
        slug: None,
        before: "TypeScript",
        status: "Released in 12.0, August 26",
        source: "https://pnpm.io/blog/releases/12.0",
        source_label: "pnpm",
    },
    Known {
        name: "mold",
        slug: None,
        before: "C++",
        status: "Released in 3.0.0, October 5",
        source: "https://github.com/rui314/mold/releases/tag/v3.0.0",
        source_label: "mold",
    },
    Known {
        name: "Codex CLI",
        slug: None,
        before: "TypeScript",
        status: "Released. The TypeScript code was removed in August 2025",
        source: "https://github.com/openai/codex/pull/2048",
        source_label: "OpenAI",
    },
    Known {
        name: "GitHub Copilot’s agent runtime",
        slug: None,
        before: "TypeScript",
        status: "Released piece by piece, finished in August",
        source: "https://github.blog/ai-and-ml/generative-ai/migrating-the-github-copilot-runtime-to-rust-using-copilot/",
        source_label: "GitHub",
    },
];

/// A project in this directory whose early code was another language.
struct Moved {
    slug: &'static str,
    name: &'static str,
    job: &'static str,
    before: &'static str,
    version: &'static str,
    date: &'static str,
}

const fn moved(
    slug: &'static str,
    name: &'static str,
    job: &'static str,
    before: &'static str,
    version: &'static str,
    date: &'static str,
) -> Moved {
    Moved { slug, name, job, before, version, date }
}

const APPS: &[Moved] = &[
    moved("arnis", "Arnis", "Builds real places in Minecraft", "Python", "2.0.0", "Sep 2024"),
    moved("authenticator", "Authenticator", "Two-factor codes on Linux", "Python", "4.0.0", "Feb 2021"),
    moved("flying-carpet", "Flying Carpet", "File transfer between devices", "Go", "7.0 (desktop)", "Apr 2023"),
    moved("fragments", "Fragments", "BitTorrent client for GNOME", "Vala", "2.0", "Feb 2022"),
    moved("health", "Health", "Health tracking for GNOME", "Vala", "0.92.0", "Mar 2021"),
    moved("kooha", "Kooha", "Screen recorder for Linux", "Python", "2.0.0", "Sep 2021"),
    moved("mousai", "Mousai", "Song recognition for Linux", "Python", "0.7.0", "Apr 2023"),
    moved("mk48", "Mk48", "Naval combat game in the browser", "Go", "No version number", "Sep 2021"),
];

const COMMAND_LINE: &[Moved] = &[
    moved("fish", "fish", "Shell", "C++", "4.0", "Feb 2025"),
    moved("asciinema", "asciinema", "Terminal recorder", "Python", "3.0.0", "Sep 2025"),
    moved("viddy", "Viddy", "Reruns a command and shows changes", "Go", "1.0.0", "Aug 2024"),
    moved("dekit", "dekit", "Runs several commands side by side (formerly mprocs)", "OCaml", "0.1.0", "Apr 2022"),
    moved("gping", "gping", "Ping with a graph", "Python", "0.1", "Nov 2020"),
    moved("genact", "genact", "Fake activity generator", "Python", "0.2.0", "Jan 2018"),
    moved("av1an", "Av1an", "Splits video encoding into parallel jobs", "Python", "0.2.0", "Nov 2021"),
    moved("svgcleaner", "svgcleaner", "Shrinks SVG files", "C++", "0.6.90", "Sep 2016"),
    moved("texlab", "TexLab", "LaTeX support for code editors", "Kotlin", "1.0.0", "Jul 2019"),
    moved("dprint", "dprint", "Code formatter", "TypeScript", "0.4.0", "Jun 2020"),
];

const SERVERS: &[Moved] = &[
    moved("influxdb-3-core", "InfluxDB 3 Core", "Time series database", "Go", "3.0.0", "Apr 2025"),
    moved("surrealdb", "SurrealDB", "Database", "Go", "1.0 beta 1", "Jul 2022"),
    moved("synctv", "SyncTV", "Watch videos together", "Go", "1.0.0", "Aug 2026"),
    moved("pinepods", "PinePods", "Podcast server", "Python", "0.8.0 (server)", "Sep 2025"),
];

const GROUPS: &[(&str, &str, &[Moved])] = &[
    ("apps-games", "Desktop apps and games", APPS),
    ("command-line", "Command-line and developer tools", COMMAND_LINE),
    ("servers", "Databases and servers", SERVERS),
];

/// Changed language before the first proper release: slug, name, old language.
const EARLY: &[(&str, &str, &str)] = &[
    ("deno", "Deno", "Go"),
    ("lapce", "Lapce", "Go"),
    ("neothesia", "Neothesia", "C++"),
    ("biome", "Biome", "TypeScript"),
];

/// Rust took over part of the program: slug, name.
const PARTLY: &[(&str, &str)] = &[
    ("anki", "Anki"),
    ("chroma", "Chroma"),
    ("jan", "Jan"),
    ("nodoka", "Nodoka"),
    ("openfoot-manager", "Openfoot Manager"),
    ("tectonic", "Tectonic"),
];

pub fn lists(slug: &str) -> bool {
    KNOWN.iter().any(|k| k.slug == Some(slug))
        || GROUPS.iter().any(|(_, _, rows)| rows.iter().any(|m| m.slug == slug))
        || EARLY.iter().any(|(s, _, _)| *s == slug)
        || PARTLY.iter().any(|(s, _)| *s == slug)
}

const CONVERT: &str = "asciinema convert -f asciicast-v2 new.cast old-format.cast";

fn link(slug: &str, name: &str) -> Markup {
    html! {
        a href=(format!("/projects/{slug}"))
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="rewrites_guide"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

fn known_table() -> Markup {
    html! {
        div class="task-table-wrap" tabindex="0" role="region" aria-label="Well-known rewrites, scroll horizontally" {
            table class="task-table" {
                thead { tr { th scope="col" { "App" } th scope="col" { "Before" } th scope="col" { "Is the Rust version out?" } th scope="col" { "Source" } } }
                tbody { @for k in KNOWN {
                    tr {
                        th scope="row" { @if let Some(slug) = k.slug { (link(slug, k.name)) } @else { (k.name) } }
                        td { (k.before) }
                        td { (k.status) }
                        td { a href=(k.source) { (k.source_label) } }
                    }
                } }
            }
        }
    }
}

fn moved_table(title: &str, rows: &[Moved]) -> Markup {
    html! {
        div class="task-table-wrap" tabindex="0" role="region" aria-label={ (title) ", scroll horizontally" } {
            table class="task-table" {
                thead { tr { th scope="col" { "Project" } th scope="col" { "Before" } th scope="col" { "What it does" } th scope="col" { "First Rust version" } th scope="col" { "Date" } } }
                tbody { @for m in rows {
                    tr {
                        th scope="row" { (link(m.slug, m.name)) }
                        td { (m.before) }
                        td { (m.job) }
                        td { (m.version) }
                        td { (m.date) }
                    }
                } }
            }
        }
    }
}

pub fn body(site_url: &str) -> Markup {
    let url = format!("{site_url}/guides/apps-rewritten-in-rust");
    let listed = || {
        GROUPS
            .iter()
            .flat_map(|(_, _, rows)| rows.iter().map(|m| (m.slug, m.name)))
            .chain(EARLY.iter().map(|(slug, name, _)| (*slug, *name)))
            .chain(PARTLY.iter().copied())
    };
    let before = |language: &str| {
        GROUPS.iter().flat_map(|(_, _, rows)| rows.iter()).filter(|m| m.before == language).count()
            + EARLY.iter().filter(|(_, _, l)| *l == language).count()
    };
    let full = listed().count() - PARTLY.len();
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
            {"@type": "Article", "@id": url, "url": url, "headline": TITLE,
             "datePublished": CHECKED, "dateModified": CHECKED,
             "author": {"@type": "Organization", "name": "Built with Rust editorial", "url": site_url}},
            {"@type": "ItemList", "name": "Open-source projects that moved to Rust", "numberOfItems": listed().count(),
             "itemListElement": listed().enumerate().map(|(i, (slug, name))| serde_json::json!({
                "@type": "ListItem", "position": i + 1, "name": name, "url": format!("{site_url}/projects/{slug}")
             })).collect::<Vec<_>>()},
            {"@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Projects", "item": site_url},
                {"@type": "ListItem", "position": 2, "name": "Guides", "item": format!("{site_url}/guides")},
                {"@type": "ListItem", "position": 3, "name": "Apps rewritten in Rust", "item": url}]}
        ]
    });
    html! {
        article class="python-guide rewrites-guide page" {
            nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
            h1 { (TITLE) }
            p class="small muted" { "Built with Rust editorial · " time datetime=(CHECKED) { (CHECKED_LABEL) } }
            p class="guide-lead" {
                "Discord and Microsoft’s Xbox app for PC both have Rust versions in testing this month. Bun, pnpm, the fish shell and OpenAI’s Codex CLI have already switched."
            }
            p {
                "We also looked at the early code of 387 open-source projects in this directory. " "At least " (full) " of them began in another language and are now written mainly in Rust, and "
                (PARTLY.len()) " more moved an important part. Most came from Python (" (before("Python")) ") or Go (" (before("Go")) ")."
            }
            p class="python-table-hint small muted" { "Scroll the tables sideways to see every column." }

            h2 id="well-known" { "Well-known apps rewritten in Rust" }
            (known_table())
            p { "Dates without a year are 2026. Bun’s developers explain the switch, and the C++ that stays, " a href="https://bun.com/blog/bun-in-rust" { "in their own post" } ". More on Discord, including the parts that already used Rust: " a href="/projects/discord" { "is Discord written in Rust?" } }

            h2 id="open-source" { "Open-source projects that switched" }
            p { "Each name opens our page for that project, with its current Rust share and links to the source code. The date is the first finished Rust release we found, not counting earlier test versions. SurrealDB’s is a beta, and Mk48’s is when its Rust code was published." }
            @for (id, title, rows) in GROUPS {
                h3 id=(id) { (title) }
                (moved_table(title, rows))
            }
            p {
                "PinePods moved in two steps: its web app in the 0.5.0 beta (April 2024), then its server. Flying Carpet’s phone apps are written in Kotlin and Swift."
            }
            p {
                "Four more changed language before their first proper release. "
                (link("deno", "Deno")) " began as " a href="https://github.com/denoland/deno/blob/main/Releases.md" { "a Go prototype" } ", " (link("lapce", "Lapce")) " also started in Go, and " (link("neothesia", "Neothesia")) " in C++. "
                (link("biome", "Biome")) " continues Rome, a TypeScript project that " a href="https://web.archive.org/web/20230103070108/https://rome.tools/blog/2021/09/21/rome-will-be-rewritten-in-rust/" { "announced its Rust rewrite in 2021" } "."
            }

            h3 id="partly" { "Partly rewritten" }
            ul {
                li { strong { (link("anki", "Anki")) } ": " a href="https://github.com/ankitects/anki/blob/main/docs/architecture.md" { "most of the backend logic is now Rust" } ". The desktop interface still uses Python and web code." }
                li { strong { (link("chroma", "Chroma")) } ": " a href="https://github.com/chroma-core/chroma/releases/tag/1.0.0" { "version 1.0" } " (April 2025) put " a href="https://www.trychroma.com/project/1.0.0" { "a Rust core" } " under the same Python API." }
                li { strong { (link("jan", "Jan")) } ": " a href="https://github.com/janhq/jan/releases/tag/v0.6.0" { "version 0.6.0" } " (June 2025) replaced Electron with Tauri, which has a Rust backend. The interface is still TypeScript." }
                li { strong { (link("nodoka", "Nodoka")) } ": this audiobook player moved from C++ to Rust in February 2026. Its interface has since been rebuilt in TypeScript." }
                li { strong { (link("openfoot-manager", "Openfoot Manager")) } ": the Python game was replaced in March 2026 by " a href="https://github.com/openfootmanager/openfootmanager/releases/tag/v0.1.0" { "a new version" } " with a Rust core and a TypeScript interface." }
                li { strong { (link("tectonic", "Tectonic")) } ": the program around the typesetting engine is Rust, but the engine is still mostly C." }
            }

            h2 id="upgrade" { "What to check before you upgrade" }
            p { "Some of these rewrites changed file formats, removed options or started again from an empty install." }
            ul {
                li { strong { "SyncTV" } " can’t be upgraded from 0.x to 1.x. Its " a href="https://github.com/synctv-org/synctv/releases/tag/v1.0.0" { "release notes" } " ask for a fresh installation." }
                li { strong { "InfluxDB" } " 1 and 2 are still written in Go and still get releases: 2.10.3 came out on December 8, 2026. A new version of those is not the Rust database." }
                li { strong { "Viddy" } " 1.0 " a href="https://github.com/sachaos/viddy/releases/tag/v1.0.0" { "removed" } " the " code { "--clockwork" } " and " code { "--pty" } " options." }
                li { strong { "fish" } " 4.0 dropped Cygwin, a Unix-like environment for Windows. " a href="https://github.com/fish-shell/fish-shell/releases/tag/4.1.0" { "Version 4.1" } " brought it back seven months later." }
                li { strong { "asciinema" } " 3 records in a new format. When we opened such a file in version 2.4, it refused: “only asciicast v1 and v2 formats can be opened”. Converting it with version 3 first worked:" }
            }
            pre { code { (CONVERT) } }

            h2 id="faster" { "Does a Rust rewrite make an app faster?" }
            p { "Often. In these examples, the biggest gains came in apps that also dropped Electron, React Native or Python." }
            ul {
                li { strong { "Xbox app:" } " in the preview, the home screen loads in 1.7 seconds, against 4.6 for November’s redesign and 10.7 for the version most people have. Those are Microsoft’s own tests on one handheld PC, " a href="https://www.techspot.com/news/114980-xbox-pc-app-rewritten-rust-launches-17-seconds.html" { "reported by TechSpot" } "." }
                li { strong { "Ray:" } " about a quarter of the idle memory of the Electron version, measured by its maker." }
                li { strong { "mold:" } " linking speed is “on par” with the C++ version. The aim was better compatibility, and damaged input files are now handled more safely." }
                li { strong { "fish:" } " usually slightly quicker, but 8 MB of memory at rest instead of 7, " a href="https://fishshell.com/blog/rustport/" { "according to its developers" } "." }
            }
            p { "We compared three projects ourselves, using the last release before the switch and a Rust one:" }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Our before and after measurements, scroll horizontally" {
                table class="task-table" {
                    thead { tr { th scope="col" { "Project" } th scope="col" { "What we measured" } th scope="col" { "Before" } th scope="col" { "Rust" } } }
                    tbody {
                        tr { th scope="row" { "asciinema" } td { "Time to print its version" } td { "About 105 ms (2.4.0, Python)" } td { "About 1.4 ms (3.2.1)" } }
                        tr { th scope="row" { "Viddy" } td { "Time to print its version" } td { "About 55 ms (0.4.0, Go)" } td { "About 4 ms (1.0.0)" } }
                        tr { th scope="row" { "Viddy" } td { "Linux download" } td { "3.5 MB (0.4.0, Go)" } td { "3.6 MB (1.0.0)" } }
                        tr { th scope="row" { "TexLab" } td { "Linux download" } td { "39.5 MB, and it needed Java (0.4.2, Kotlin)" } td { "9.5 MB (1.0.0)" } }
                    }
                }
            }
            p { "Go already produces a single program file, so Viddy’s download stayed about the same size. TexLab no longer needs Java. The times cover startup only, not how fast each tool does its job." }

            h2 id="going-back" { "Do projects ever leave Rust?" }
            p {
                "Yes. Turn On, a Linux app that wakes computers over the network, changed language three times in 2026. "
                a href="https://codeberg.org/swsnr/turnon/releases/tag/v3.0.0" { "Version 3.0.0" } " moved it from Rust to Python in April. "
                a href="https://codeberg.org/swsnr/turnon/releases/tag/v3.1.0" { "Version 3.1.0" } " restored the Rust code in May. "
                a href="https://codeberg.org/swsnr/turnon/releases/tag/v2026.11" { "Version 2026.11" } " replaced it with a KDE app written in C++ in November, for now without network scanning or a command line."
            }

            h2 id="alternatives" { "Rewrites and Rust alternatives" }
            p {
                "A rewrite replaces a project’s own code. Tools such as ripgrep, " (link("bat", "bat")) " and " (link("eza", "eza"))
                " are separate projects that do a similar job to grep, cat and ls, so we left them out. Ubuntu’s move to " a href="https://discourse.ubuntu.com/t/adopting-sudo-rs-by-default-in-ubuntu-25-10/60583" { "sudo-rs in version 25.10" }
                " is also a swap: sudo-rs is a separate project, and the original sudo continues. For tools like these, see our " a href="/guides/rust-terminal-tools" { "guide to Rust terminal tools" } "."
            }

            h2 id="method" { "How we checked" }
            p {
                "For the open-source projects, we counted code by language at two early points in each repository’s history, then looked for the release where Rust took over. We ignored bundled third-party folders. "
                "A project can be missing if it switched very early, moved to a new repository or doesn’t publish its code. “Written in Rust” means the main program: many of these still include scripts, web pages or phone apps in other languages."
            }
            p {
                "For the well-known apps, we relied on what each maker published. We didn’t install or test them. "
                "Startup times are the middle result of 41 runs, done twice, on a shared Linux server that was running other work. Download sizes are the 64-bit Linux files on GitHub, except TexLab’s old version, which was one file for every system."
            }
            p {
                "To check another project, search for it in " a href="/" { "the directory" } ". Its page shows how much of the repository is Rust today. You can also browse "
                a href="/categories/games" { "games rewritten in Rust" } " or " a href="/guides/rust-apps-for-windows" { "Rust apps for Windows" } "."
            }

            script type="application/ld+json" { (PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
        }
    }
}
