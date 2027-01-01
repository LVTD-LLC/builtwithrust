//! Native, cached editorial guide: one small web app built with four Rust frontend frameworks, plus React for reference.
//! The sources live in assets/examples/frontend-frameworks-v1. Numbers were measured on `CHECKED`.
use maud::{Markup, PreEscaped, html};

pub const TITLE: &str = "Rust frontend frameworks compared: one app, four ways";
pub const DESCRIPTION: &str = "We built the same web app with Leptos, Dioxus, Yew and Sycamore, then compared download size, load time and update speed, with React next to them.";
const CHECKED: &str = "2027-01-01";
const CHECKED_LABEL: &str = "January 1, 2027";
const SOURCE: &str = "https://github.com/LVTD-LLC/builtwithrust/tree/main/assets/examples/frontend-frameworks-v1";

/// What one framework's build of the test app measured.
struct Result {
    name: &'static str,
    version: &'static str,
    /// JavaScript plus WebAssembly after Brotli, in KB (10^3 bytes): normal release build, then the size-tuned one.
    size: &'static str,
    small: &'static str,
    /// Median seconds until 20 tasks were painted on a throttled connection and processor.
    load: &'static str,
    /// Median milliseconds from ticking a task to the counter changing, with 1,000 and 5,000 rows.
    tick_1000: &'static str,
    tick_5000: &'static str,
}

const RESULTS: &[Result] = &[
    Result {
        name: "Sycamore",
        version: "0.9.4",
        size: "40",
        small: "34",
        load: "0.56",
        tick_1000: "0.2",
        tick_5000: "0.4",
    },
    Result {
        name: "Leptos",
        version: "0.8.24",
        size: "56",
        small: "47",
        load: "0.63",
        tick_1000: "0.8",
        tick_5000: "1.6",
    },
    Result {
        name: "Yew",
        version: "0.23.0",
        size: "70",
        small: "51",
        load: "0.65",
        tick_1000: "4.2",
        tick_5000: "14.9",
    },
    Result {
        name: "Dioxus",
        version: "0.7.10",
        size: "185",
        small: "156",
        load: "1.22",
        tick_1000: "2.7",
        tick_5000: "9.3",
    },
];
const REACT: Result = Result {
    name: "React",
    version: "19.3.1",
    size: "58",
    small: "",
    load: "0.73",
    tick_1000: "5.2",
    tick_5000: "13.9",
};

const PROFILE: &str = r#"[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort""#;
const TRUNK: &str = r#"<link data-trunk rel="rust" data-wasm-opt="z" />"#;
const DIOXUS: &str = r#"dioxus = { version = "0.7.10", default-features = false, features = ["minimal", "web"] }"#;

fn link(slug: &str, name: &str) -> Markup {
    html! {
        a href=(format!("/projects/{slug}"))
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="frontend_guide"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

pub fn body(site_url: &str) -> Markup {
    let url = format!("{site_url}/guides/rust-frontend-frameworks");
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
            {"@type": "Article", "@id": url, "url": url, "headline": TITLE,
             "datePublished": CHECKED, "dateModified": CHECKED,
             "author": {"@type": "Organization", "name": "Built with Rust editorial", "url": site_url}},
            {"@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Projects", "item": site_url},
                {"@type": "ListItem", "position": 2, "name": "Guides", "item": format!("{site_url}/guides")},
                {"@type": "ListItem", "position": 3, "name": "Rust frontend frameworks", "item": url}]}
        ]
    });
    html! {
        article class="python-guide page" {
            nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
            h1 { (TITLE) }
            p class="small muted" { "Built with Rust editorial · " time datetime=(CHECKED) { (CHECKED_LABEL) } }
            p class="guide-lead" {
                "For most new web apps, start with Leptos. Our test app was a 56 KB download, about the same as in React (58 KB), or 47 KB with settings that favor size. It also stayed fast with 5,000 rows. "
                "Sycamore was smaller still, but has far fewer downloads. Dioxus was the largest, at 156 KB with the same settings, and is the one to pick if you also want desktop and mobile apps."
            }

            h2 id="which" { "Which one to choose" }
            ul {
                li { strong { (link("leptos", "Leptos")) } " for a website or web app, above all if the server should send finished pages. Server rendering and functions that run only on the server are part of the framework." }
                li { strong { (link("dioxus", "Dioxus")) } " if one codebase should become a website, a desktop app and a phone app. It can render on the server too." }
                li { strong { a href="https://yew.rs/" { "Yew" } } " if you know React and want the same way of working: components, hooks and " code { "html!" } " markup that looks like JSX." }
                li { strong { a href="https://sycamore.dev/" { "Sycamore" } } " if download size matters most and you can solve more problems yourself." }
            }

            h2 id="results" { "Download size and load time" }
            p {
                "The app is a task list: a text field, an Add button, a counter and a list of checkboxes. "
                a href=(SOURCE) { "All the source code" } " is on GitHub, and each version is one short file."
            }
            p class="python-table-hint small muted" { "Scroll the table sideways to see every column." }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Download size and load time, scroll horizontally" {
                table class="task-table" {
                    thead { tr {
                        th scope="col" { "Framework" } th scope="col" { "Download, normal release build" } th scope="col" { "Download, tuned for size" } th scope="col" { "Time to show the app, slow connection" }
                    } }
                    tbody {
                        @for r in RESULTS { tr {
                            th scope="row" { (r.name) " " span class="muted" { (r.version) } }
                            td { (r.size) " KB" } td { (r.small) " KB" } td { (r.load) " s" }
                        } }
                        tr {
                            th scope="row" { (REACT.name) " " span class="muted" { (REACT.version) } }
                            td { (REACT.size) " KB" } td { "Same build" } td { (REACT.load) " s" }
                        }
                    }
                }
            }
            p {
                "Download means the JavaScript and WebAssembly together, compressed with Brotli. The load times are for the builds tuned for size, in Chrome limited to 1.6 Mbit/s, a 150 ms delay and a processor four times slower. "
                "A bigger app will be a bigger download in all five, so these numbers mostly show what each framework costs before you add your own code."
            }

            h3 id="smaller" { "How to make the download smaller" }
            p { "These settings in " code { "Cargo.toml" } " and one attribute in " code { "index.html" } " cut 14% to 26% from a normal release build. The attribute is for " a href="https://github.com/trunk-rs/trunk" { "Trunk" } ", a build tool that works with all four:" }
            pre { code { (PROFILE) } }
            pre { code { (TRUNK) } }
            p { "Use that line in place of your existing " code { "rel=\"rust\"" } " link, then run " code { "trunk build --release" } ". Neither setting does anything in a development build." }
            p {
                "Dioxus also turns on developer tools and logging by default. Leaving them out, along with a few other extras, took our app from 156 KB to 115 KB:"
            }
            pre { code { (DIOXUS) } }
            p { "Add back the features you use, such as " code { "asset" } " or " code { "document" } ". Whichever framework you choose, check that your server really sends compressed " code { ".wasm" } " files. Without compression the same four apps are 102 to 503 KB." }

            h2 id="updates" { "Speed with long lists" }
            p { "We ticked one task and timed how long it took until the “left” counter changed:" }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Update time, scroll horizontally" {
                table class="task-table" {
                    thead { tr { th scope="col" { "Framework" } th scope="col" { "1,000 tasks" } th scope="col" { "5,000 tasks" } } }
                    tbody { @for r in RESULTS.iter().chain([&REACT]) {
                        tr { th scope="row" { (r.name) } td { (r.tick_1000) " ms" } td { (r.tick_5000) " ms" } }
                    } }
                }
            }
            p {
                "Leptos and Sycamore change only the parts of the page that depend on the task you ticked. In our Yew, Dioxus and React versions, every tick rebuilds a description of the whole list and compares it with the last one. "
                "You can avoid much of that work by making each row its own component that is skipped when its data hasn’t changed. In React that means " code { "memo" } " and callbacks that stay the same. We didn’t do or test that."
            }
            p {
                "With 1,000 rows you are unlikely to notice the difference on a computer. At 5,000, Yew and React used most of the 16.7 ms a screen has between two frames. Opening the app with 5,000 rows took 0.20 to 0.27 seconds in all five, with no limit on the connection or processor."
            }

            h2 id="server" { "Server rendering, license and activity" }
            p {
                "Our test app is drawn in the browser, so its HTML is empty until the WebAssembly has loaded. For public pages that should show up in search or open quickly, have the server send finished HTML, which the framework then makes interactive."
            }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Server rendering, license and activity, scroll horizontally" {
                table class="task-table" {
                    thead { tr { th scope="col" { "Framework" } th scope="col" { "Server rendering" } th scope="col" { "License" } th scope="col" { "Downloads, 90 days" } th scope="col" { "Releases" } } }
                    tbody {
                        tr { th scope="row" { "Leptos" } td { a href="https://book.leptos.dev/ssr/index.html" { "Yes" } ", with server functions" } td { "MIT" } td { "2.8 million" } td { "0.8.24 on January 1, 2027; 0.9 is in release candidates" } }
                        tr { th scope="row" { "Dioxus" } td { a href="https://dioxuslabs.com/learn/0.7/essentials/fullstack/" { "Yes" } ", with server functions" } td { "MIT or Apache 2.0" } td { "1.9 million" } td { "0.7.10 in July 2026; 0.8 is in alpha" } }
                        tr { th scope="row" { "Yew" } td { a href="https://yew.rs/docs/advanced-topics/server-side-rendering" { "Yes" } "; you add the server" } td { "MIT or Apache 2.0" } td { "473,000" } td { "0.23 in March 2026" } }
                        tr { th scope="row" { "Sycamore" } td { a href="https://sycamore.dev/book/server-side-rendering" { "Yes" } "; you add the server" } td { "MIT" } td { "26,000" } td { "0.9.4 in October 2026; 0.10 is in beta" } }
                    }
                }
            }
            p { "Downloads come from crates.io and include automated builds, so use them to compare, not to count users. None of the four has reached version 1.0: expect to change some code when you upgrade." }

            h2 id="need-one" { "Do you need a frontend framework?" }
            p {
                "Not for every site. If your pages are mostly text, lists and forms, a Rust server can send plain HTML with a little JavaScript where you need it. This site works that way: "
                a href="https://github.com/LVTD-LLC/builtwithrust" { "its code" } " uses Axum and Maud, with no WebAssembly. A frontend framework earns its place when the page behaves like an app, such as an editor, a dashboard or a game."
            }

            h2 id="apps" { "Projects that use them" }
            p { "We searched up to 150 Cargo files in each project in this directory that is on GitHub:" }
            ul {
                li { strong { "Leptos" } ": " (link("minesweeper-io", "Minesweeper.io")) ", a multiplayer game." }
                li { strong { "Yew" } ": " (link("pinepods", "PinePods")) ", a podcast server with a web player, and " (link("mk48", "Mk48.io")) ", a naval combat game." }
                li { strong { "Dioxus" } ": " (link("josh", "Josh")) ", for its desktop window." }
            }
            p {
                "Built something with one of them? " a href="/submit" data-ph-capture-attribute-bwr-action="submit_open" data-ph-capture-attribute-bwr-surface="frontend_guide" data-ph-capture-attribute-bwr-schema="1" { "Submit your project" } ". "
                "For servers, games and desktop apps, see " a href="/categories/frameworks#rust-frameworks" { "which Rust framework fits which job" } " and our " a href="/guides/rust-gui-frameworks" { "desktop framework comparison" } "."
            }

            h2 id="method" { "How we tested" }
            p {
                "We used Rust 1.100.1, wasm-bindgen 0.2.132 and wasm-opt 134, and built all four Rust apps with the same steps. Trunk 0.22.3 gave the same sizes to within 0.2%. "
                "We couldn’t get Dioxus’s own tool, " code { "dx" } ", to finish a build on our server, so its output may differ. React was built with Vite 8.4.6."
            }
            p {
                "Times are the middle of seven runs for loading and nine for updates, in Chrome 161 on a shared Linux server. Update times are from the normal release builds and stop before the browser draws the change. "
                "Other browsers, real phones and server rendering weren’t tested. Treat small gaps as ties."
            }
            script type="application/ld+json" { (PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
        }
    }
}
