//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const START: &str = "https://v2.tauri.app/start/";
const WEBVIEWS: &str = "https://v2.tauri.app/reference/webview-versions/";
const STRUCTURE: &str = "https://v2.tauri.app/start/project-structure/";
const CALLING_RUST: &str = "https://v2.tauri.app/develop/calling-rust/";
const CREATE_APP: &str = "https://github.com/tauri-apps/create-tauri-app";

const COMMAND: &str = "#[tauri::command]
fn greet(name: &str) -> String {
    format!(\"Hello, {}! You've been greeted from Rust!\", name)
}";

const INVOKE: &str = "const { invoke } = window.__TAURI__.core;
greetMsgEl.textContent = await invoke(\"greet\", { name: greetInputEl.value });";

pub fn context() -> Markup {
    html! {
        section class="task-guide prose tauri-context" aria-labelledby="tauri-rust" {
            h2 id="tauri-rust" { "Is Tauri written in Rust?" }
            p {
                "The framework is, and so is your app's backend. Tauri's runtime, its window library ("
                a href="https://github.com/tauri-apps/tao" { "TAO" } "), its webview layer ("
                a href="https://github.com/tauri-apps/wry" { "WRY" } ") and the build tooling are Rust. "
                "The interface is a web page: HTML, CSS and JavaScript, or any framework that compiles to them. "
                "It runs in the operating system's own webview instead of a bundled browser."
            }
            ul {
                li { "Windows: WebView2, which is based on Microsoft Edge and Chromium." }
                li { "macOS and iOS: WKWebView (WebKit)." }
                li { "Linux: WebKitGTK." }
                li { "Android: the system Android WebView." }
            }
            p {
                "On mobile, Tauri plugins can also include Swift and Kotlin code. Sources: "
                a href=(START) { "What is Tauri?" } " and " a href=(WEBVIEWS) { "webview versions" } "."
            }

            h3 id="tauri-new-project" { "What a new Tauri 2 project contains" }
            p {
                "We generated two starter apps with " a href=(CREATE_APP) { "create-tauri-app" }
                ": the plain JavaScript template and the Leptos template. Both depend on the " code { "tauri" } " 2 crate."
            }
            ul {
                li {
                    code { "src-tauri/" } " is a Rust crate in both. " code { "src/lib.rs" } " builds the app and defines a sample "
                    code { "greet" } " command; " code { "tauri.conf.json" } " describes the window and bundle; "
                    code { "capabilities/default.json" } " lists what the main window's frontend is allowed to call."
                }
                li {
                    "In the JavaScript template, the interface lives in " code { "src/" } " as " code { "index.html" } ", "
                    code { "main.js" } " and " code { "styles.css" } ". The generated Rust is two short files, 20 lines in total."
                }
                li {
                    "In the Leptos template, the interface is Rust as well. " code { "src/app.rs" }
                    " is compiled to WebAssembly with Trunk before the app is bundled, and still runs inside the system webview."
                }
            }
            p { "The frontend reaches Rust through commands. The generated Rust function:" }
            pre { code { (COMMAND) } }
            p {
                "It is registered with " code { "tauri::generate_handler![greet]" } ", and the JavaScript starter calls it like this:"
            }
            pre { code { (INVOKE) } }
            p {
                "The Leptos starter calls the same command through " code { "wasm-bindgen" } ". See "
                a href=(STRUCTURE) { "project structure" } " and " a href=(CALLING_RUST) { "calling Rust from the frontend" } "."
            }

            h3 id="tauri-before-choosing" { "Check before you choose Tauri" }
            ol {
                li {
                    strong { "Test in the webviews your users have. " }
                    "Your interface is rendered by WebKit on macOS and Linux, not only by Chromium. Check the CSS and browser APIs you depend on in each."
                }
                li {
                    strong { "Install the system packages first. " }
                    "On Linux, the generator warned that it needs the WebKitGTK and librsvg development packages before the app can build. "
                    "Follow the " a href="https://v2.tauri.app/start/prerequisites/" { "prerequisites" } " for each platform you target."
                }
                li {
                    strong { "Decide whether you want a web interface at all. " }
                    "If you would rather draw the whole interface in Rust without a webview, compare "
                    a href="/projects/egui" { "egui" } " and other " a href="/categories/frameworks" { "Rust frameworks" } "."
                }
            }

            h3 id="tauri-apps" { "Apps in this directory built with Tauri" }
            p {
                "Each of these depends on Tauri 2 in its desktop app's Cargo manifests: "
                a href="/projects/en-croissant" { "En Croissant" } " for chess analysis, "
                a href="/projects/vibe" { "Vibe" } " for on-device transcription, "
                a href="/projects/modrinth-app" { "Modrinth App" } " for Minecraft mods, and the "
                a href="/projects/rqbit" { "rqbit" } " BitTorrent desktop app."
            }
            p { a href="/?stack=tauri" { "Browse every listing tagged with Tauri →" } }
            p class="muted" {
                "Starters generated "
                time datetime="2026-12-09" { "December 9, 2026" }
                " with create-tauri-app 4.8.0. We read the generated files but did not build or run them. App manifests checked the same day."
            }
        }
    }
}
