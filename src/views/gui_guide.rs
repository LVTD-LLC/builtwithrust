//! Native, cached editorial guide: one small app built with six Rust GUI frameworks and measured on Linux.
//! The six sources live in assets/examples/gui-frameworks-v1. Numbers were measured on `CHECKED`.
use maud::{Markup, PreEscaped, html};

pub const TITLE: &str = "Rust GUI frameworks compared: one app built six ways";
pub const DESCRIPTION: &str = "We built the same desktop app with Tauri, Dioxus, egui, Iced, Slint and GPUI, then compared app size, memory, startup and screen-reader support.";
const CHECKED: &str = "2026-12-31";
const CHECKED_LABEL: &str = "December 31, 2026";
const SOURCE: &str = "https://github.com/LVTD-LLC/builtwithrust/tree/main/assets/examples/gui-frameworks-v1";

/// What one framework's build of the test app measured.
struct Result {
    id: &'static str,
    name: &'static str,
    version: &'static str,
    /// Release build with symbols stripped, then the size-tuned profile, in MB (10^6 bytes).
    size: &'static str,
    small: &'static str,
    /// Median proportional memory of the whole process tree, in MB (10^6 bytes), with 20 and 5,000 rows.
    mem_20: &'static str,
    mem_5000: &'static str,
    /// Median milliseconds until the task list was on screen.
    start_20: &'static str,
    start_5000: &'static str,
    crates: &'static str,
}

const RESULTS: &[Result] = &[
    Result {
        id: "tauri",
        name: "Tauri",
        version: "2.13.1",
        size: "7.2",
        small: "3.6",
        mem_20: "181",
        mem_5000: "221",
        start_20: "236",
        start_5000: "584",
        crates: "254",
    },
    Result {
        id: "dioxus",
        name: "Dioxus",
        version: "0.7.10",
        size: "5.7",
        small: "3.5",
        mem_20: "184",
        mem_5000: "235",
        start_20: "246",
        start_5000: "630",
        crates: "349",
    },
    Result {
        id: "egui",
        name: "egui",
        version: "0.38.1",
        size: "21.3",
        small: "12.0",
        mem_20: "117",
        mem_5000: "118",
        start_20: "135",
        start_5000: "139",
        crates: "282",
    },
    Result {
        id: "iced",
        name: "Iced",
        version: "0.14.0",
        size: "15.9",
        small: "8.6",
        mem_20: "110",
        mem_5000: "135",
        start_20: "136",
        start_5000: "175",
        crates: "244",
    },
    Result {
        id: "slint",
        name: "Slint",
        version: "1.19.1",
        size: "24.9",
        small: "14.0",
        mem_20: "120",
        mem_5000: "124",
        start_20: "155",
        start_5000: "179",
        crates: "347",
    },
    Result {
        id: "gpui",
        name: "GPUI",
        version: "0.3.0",
        size: "40.7",
        small: "20.4",
        mem_20: "139",
        mem_5000: "139",
        start_20: "189",
        start_5000: "189",
        crates: "518",
    },
];

const PROFILE: &str = r#"[profile.release]
opt-level = "s"
lto = true
codegen-units = 1
panic = "abort"
strip = true"#;

fn link(slug: &str, name: &str) -> Markup {
    html! {
        a href=(format!("/projects/{slug}"))
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="gui_guide"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

fn links(apps: &[(&str, &str)]) -> Markup {
    html! {
        @for (i, (slug, name)) in apps.iter().enumerate() {
            @if i > 0 { @if i + 1 == apps.len() { " and " } @else { ", " } }
            (link(slug, name))
        }
    }
}

/// `shot` maps a framework id to the cache-busted URL of its screenshot.
pub fn body(site_url: &str, shot: impl Fn(&str) -> String) -> Markup {
    let url = format!("{site_url}/guides/rust-gui-frameworks");
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
            {"@type": "Article", "@id": url, "url": url, "headline": TITLE,
             "datePublished": CHECKED, "dateModified": CHECKED,
             "author": {"@type": "Organization", "name": "Built with Rust editorial", "url": site_url}},
            {"@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Projects", "item": site_url},
                {"@type": "ListItem", "position": 2, "name": "Guides", "item": format!("{site_url}/guides")},
                {"@type": "ListItem", "position": 3, "name": "Rust GUI frameworks", "item": url}]}
        ]
    });
    html! {
           article class="python-guide gui-guide page" {
               nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
               h1 { (TITLE) }
               p class="small muted" { "Built with Rust editorial · " time datetime=(CHECKED) { (CHECKED_LABEL) } }
               p class="guide-lead" {
                   "Tauri and Dioxus made the smallest programs, 6 to 7 MB. egui, Iced and Slint used the least memory and opened fastest. GPUI, the framework behind the Zed editor, made the largest program at 41 MB. "
                   "The biggest difference wasn’t speed: the Iced app gave screen readers nothing to work with."
               }

               h2 id="which" { "Which one to choose" }
               ul {
                   li { strong { "Tauri" } " if you already write HTML, CSS and JavaScript, or need Windows, macOS, Linux, iOS and Android from one project." }
                   li { strong { "Dioxus" } " if you like building interfaces with HTML and CSS but want to write the logic in Rust instead of JavaScript." }
                   li { strong { "egui" } " for internal tools, editors and anything that redraws often. Ours was one of the shortest to write." }
                   li { strong { "Slint" } " if you want a separate design language, a stable 1.x API, or the same interface on embedded devices. Check its license first." }
                   li { strong { "Iced" } " if you like the Elm style of state and messages, and your users don’t rely on a screen reader." }
                   li { strong { "GPUI" } " for a demanding app such as a code editor, if you can live with breaking changes before 1.0." }
               }

               h2 id="the-app" { "The app we built" }
               p {
                   "It is a task list: a text field, an Add button, a counter and a scrolling list of checkboxes, in an 800 × 600 window. We used each framework’s own widgets and default look, with a few lines of CSS for the layout in Tauri and Dioxus. "
                   "GPUI has few ready-made controls, so we added " a href="https://github.com/longbridge/gpui-kit" { "GPUI Kit" } " 1.2.0, a separate project."
               }
               div class="gui-shots" {
                   @for r in RESULTS {
                       figure {
                           img src=(shot(r.id)) alt={ "The task list app built with " (r.name) } width="465" height="332" loading="lazy" decoding="async";
                           figcaption class="small muted" { (r.name) }
                       }
                   }
               }
               p { a href=(SOURCE) { "The source of all six apps" } " is on GitHub. Each is one short Rust file; Tauri’s also has an HTML page." }

               h2 id="results" { "Size, memory and startup" }
               p class="python-table-hint small muted" { "Scroll the table sideways to see every column." }
               div class="task-table-wrap" tabindex="0" role="region" aria-label="Results for each framework, scroll horizontally" {
                   table class="task-table" {
                       thead { tr {
                           th scope="col" { "Framework" } th scope="col" { "Program size, stripped" } th scope="col" { "Tuned for size" }
                           th scope="col" { "Memory, 20 tasks" } th scope="col" { "Time to show 20 tasks" } th scope="col" { "Crates compiled" }
                       } }
                       tbody { @for r in RESULTS {
                           tr {
                               th scope="row" { (r.name) " " span class="muted" { (r.version) } }
                               td { (r.size) " MB" } td { (r.small) " MB" } td { (r.mem_20) " MB" } td { (r.start_20) " ms" } td { (r.crates) }
                           }
                       } }
                   }
               }
               p {
                   "Tauri and Dioxus are small because they use a browser engine that is already on the computer instead of including one. Running it is probably also why they used the most memory. "
                   "On Linux that engine is WebKitGTK, a separate package that your app has to list as a requirement. The other four draw their own window contents, so they carry that code in the program."
    }
               p { "“Stripped” means a normal release build with its debug symbols removed. A plain " code { "cargo build --release" } " file is larger: 11.4 MB for Tauri and 29.3 MB for egui, for example. The “tuned for size” column uses these settings in " code { "Cargo.toml" } ". They made the six programs another 39% to 50% smaller:" }
               pre { code { (PROFILE) } }

               h2 id="long-lists" { "What happens with 5,000 rows" }
               div class="task-table-wrap" tabindex="0" role="region" aria-label="Results with 5,000 tasks, scroll horizontally" {
                   table class="task-table" {
                       thead { tr { th scope="col" { "Framework" } th scope="col" { "Time to show the list" } th scope="col" { "Memory" } th scope="col" { "Rows it builds" } } }
                       tbody { @for r in RESULTS {
                           tr {
                               th scope="row" { (r.name) } td { (r.start_5000) " ms" } td { (r.mem_5000) " MB" }
                               td { @if matches!(r.id, "egui" | "slint" | "gpui") { "Only the visible ones" } @else { "All 5,000" } }
                           }
                       } }
                   }
               }
               p {
                   "egui, Slint and GPUI come with a list that only builds the rows on screen, so 5,000 tasks cost about the same as 20. In Iced we used the standard column inside a scroll area, and in Tauri and Dioxus ordinary HTML. "
                   "Those build every row. Iced coped well. In Tauri and Dioxus, plan on building only the visible rows yourself, or with a library, when a list gets long."
    }

               h2 id="screen-readers" { "Can a screen reader use it?" }
               p {
                   "Screen readers depend on what an app tells the operating system about its controls. We asked each app for that description on Linux, with five tasks in the list:"
               }
               ul {
                   li { strong { "Tauri, Dioxus, egui and Slint" } " described the text field, the button, the counter and all five checkboxes. In Tauri and Dioxus the counter was a section without a name, and we didn’t check whether its text could be read." }
                   li { strong { "GPUI" } " described the text field, the button and the checkboxes. Our counter was missing, because we had added it as plain text. GPUI has a separate " code { "text!" } " macro for text that screen readers should see." }
                   li { strong { "Iced" } " described nothing. Screen-reader support has been " a href="https://github.com/iced-rs/iced/issues/552" { "an open request since 2020" } "." }
               }
               p {
                   "This is a first check, not a promise that an app is accessible. Give controls names, and try your app with a real screen reader on each system you support."
    }

               h2 id="platforms" { "Platforms, licenses and stability" }
               div class="task-table-wrap" tabindex="0" role="region" aria-label="Platforms and licenses, scroll horizontally" {
                   table class="task-table" {
                       thead { tr { th scope="col" { "Framework" } th scope="col" { "Also runs on" } th scope="col" { "License" } th scope="col" { "Before you commit" } } }
                       tbody {
                           tr { th scope="row" { "Tauri" } td { "iOS, Android" } td { "MIT or Apache 2.0" } td { "2.x is stable; 3.0 is in alpha." } }
                           tr { th scope="row" { "Dioxus" } td { "Web, iOS, Android" } td { "MIT or Apache 2.0" } td { "0.8 is in alpha. A renderer without the webview is experimental." } }
                           tr { th scope="row" { "egui" } td { "Web, Android" } td { "MIT or Apache 2.0" } td { a href="https://github.com/emilk/egui#state" { "Expect breaking changes" } " in new releases." } }
                           tr { th scope="row" { "Iced" } td { "Web" } td { "MIT" } td { "It " a href="https://github.com/iced-rs/iced" { "calls itself experimental" } ". The latest release is from December 2025." } }
                           tr { th scope="row" { "Slint" } td { "iOS, Android, embedded; web with limits" } td { "GPLv3, royalty-free or paid" } td { "Closed-source apps are free only if they " a href="https://github.com/slint-ui/slint/blob/master/LICENSE.md" { "say they use Slint" } ". Closed-source embedded devices need the paid license." } }
                           tr { th scope="row" { "GPUI" } td { "Web; iOS is experimental" } td { "Apache 2.0" } td { a href="https://github.com/zed-industries/gpui" { "Pre-1.0" } ", and it changes along with the Zed editor." } }
                       }
                   }
               }
               p { "All six run on Windows, macOS and Linux." }

               h2 id="apps" { "Apps built with each one" }
               p {
                   "An established app is a good sign that a framework can handle more than a demo. We searched the Cargo files of the projects in this directory that are on GitHub. The numbers count projects that list the framework as a dependency, including forks of GPUI, and sometimes for only one of their apps or tools."
               }
               ul {
                   li { strong { "Tauri" } " (31 projects): " (links(&[("yaak", "Yaak"), ("jan", "Jan"), ("en-croissant", "En Croissant"), ("modrinth-app", "Modrinth App"), ("vibe", "Vibe")])) "." }
                   li { strong { "egui" } " (27): " (links(&[("rerun", "Rerun"), ("photocraft", "PhotoCraft"), ("solidcraft", "SolidCraft"), ("rustgis", "RustGIS"), ("ruffle", "Ruffle’s desktop player")])) "." }
                   li { strong { "Iced" } " (13): " (links(&[("sniffnet", "Sniffnet"), ("halloy", "Halloy"), ("ludusavi", "Ludusavi"), ("liana", "Liana")])) ". Four of them, including " (link("cosmic-files", "COSMIC Files")) ", use " a href="https://github.com/pop-os/libcosmic" { "libcosmic" } ", a toolkit based on Iced." }
                   li { strong { "GPUI" } " (9): " (links(&[("zed", "Zed"), ("sonora", "Sonora"), ("kopuz", "Kopuz")])) ". Discord’s new Rust desktop app, " (link("discord", "now in early access")) ", uses it too." }
                   li { strong { "Slint" } " (3): " (links(&[("concat", "Concat"), ("szyszka", "Szyszka"), ("hoardling", "Hoardling")])) "." }
                   li { strong { "Dioxus" } " (1): " (link("josh", "Josh")) ", for its window that shows changes and diffs. More Dioxus apps belong here: " a href="/submit" data-ph-capture-attribute-bwr-action="submit_open" data-ph-capture-attribute-bwr-surface="gui_guide" data-ph-capture-attribute-bwr-schema="1" { "submit yours" } "." }
               }
               p { "Building a website or a game instead? See " a href="/categories/frameworks#rust-frameworks" { "which Rust framework fits which job" } ", or read more about " (link("tauri", "Tauri")) ", " (link("dioxus", "Dioxus")) " and " (link("egui", "egui")) "." }

               h2 id="method" { "How we tested" }
               p {
                   "We used Rust 1.100.1 on a 12-core Linux server, which was also running other work, and each framework’s default features. Times and memory are the middle of seven runs of the normal release build. "
                   "The clock stopped when the task list appeared on screen. Memory covers every process the app started, five seconds later, and counts shared libraries in proportion."
               }
               p {
                   "The server has no graphics card, so everything was drawn by the processor on a virtual screen. For Tauri and Dioxus we also had to turn off one WebKit graphics feature. "
                   "Expect different times and memory on a normal computer, and treat small gaps as ties. We didn’t test Windows or macOS, where Tauri and Dioxus use a different browser engine, and we didn’t try the apps with a real screen reader."
               }
               script type="application/ld+json" { (PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
           }
       }
}
