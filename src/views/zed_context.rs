//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const ZED_REV: &str = "https://github.com/zed-industries/zed/tree/9d8742092a526bc4ed23267ffca6d72cbbd701bf";
const ZED_README: &str =
    "https://github.com/zed-industries/zed/blob/9d8742092a526bc4ed23267ffca6d72cbbd701bf/README.md#licensing";
const GPUI_REPO: &str = "https://github.com/zed-industries/gpui";
const GPUI_REV: &str = "https://github.com/zed-industries/gpui/tree/72729192efec27c9f1072f5fba3c272dc38ee2fa";
const ZED_RUST_DOCS: &str = "https://zed.dev/docs/languages/rust";
const ZED_RA_SOURCE: &str =
    "https://github.com/zed-industries/zed/blob/9d8742092a526bc4ed23267ffca6d72cbbd701bf/crates/languages/src/rust.rs";

const CHECK: &str = "cd your-project
rustup which rust-analyzer
rust-analyzer --help";

const MISSING: &str = "$ rustup which rust-analyzer
error: unknown binary 'rust-analyzer' in toolchain '1.99.1-x86_64-unknown-linux-gnu'
$ rust-analyzer --help
error: Unknown binary 'rust-analyzer' in official toolchain '1.99.1-x86_64-unknown-linux-gnu'.";

const SCOPED_CHECK: &str = r#"{
  "lsp": {
    "rust-analyzer": {
      "initialization_options": {
        "cargo": { "allTargets": false },
        "check": { "workspace": false }
      }
    }
  }
}"#;

const DEBUG: &str = r#"[
  {
    "label": "Build & Debug native binary",
    "adapter": "CodeLLDB",
    "build": { "command": "cargo", "args": ["build"] },
    "sourceLanguages": ["rust"]
  }
]"#;

pub fn context() -> Markup {
    html! {
        section class="task-guide prose zed-context" aria-labelledby="zed-rust" {
            h2 id="zed-rust" { "Is Zed written in Rust?" }
            p {
                "Yes. GitHub counts about 98% of the bytes in Zed's repository as Rust. The "
                a href=(ZED_REV) { "workspace" } " we read on December 10, 2026 has 246 Cargo packages. "
                "They include the editor app (" code { "crates/zed" } ") and the collaboration server ("
                code { "crates/collab" } "), which is an Axum service on Tokio."
            }
            p {
                "Zed draws its interface with GPUI, its own GPU-accelerated UI framework. GPUI now lives in a "
                a href=(GPUI_REPO) { "separate repository" } ", and Zed pins it to a specific commit. "
                "GPUI is Apache-2.0, while most of Zed is GPL-3.0-or-later ("
                a href=(ZED_README) { "Zed's licensing note" } ")."
            }

            h3 id="zed-gpui-platforms" { "What GPUI renders with on each platform" }
            ul {
                li { "macOS: Metal." }
                li { "Windows: Direct3D 11." }
                li { "Linux and FreeBSD, on Wayland or X11: " a href="/?stack=wgpu" { "wgpu" } "." }
            }
            p {
                "Read from the platform crates at "
                a href=(GPUI_REV) { "the GPUI commit Zed pins" } ". "
                "To build your own app on GPUI, its README says to depend on " code { "gpui" } " and "
                code { "gpui_platform" } " pinned to the same Git commit, and to start from the "
                code { "hello_world" } " example."
            }

            h3 id="zed-for-rust" { "Using Zed for Rust development" }
            p {
                "Rust support is built in: Tree-sitter for syntax, rust-analyzer for completions and diagnostics, and CodeLLDB or GDB for debugging ("
                a href=(ZED_RUST_DOCS) { "Zed's Rust docs" } "). Three things are worth checking before you rely on it."
            }
            p {
                strong { "1. Which rust-analyzer it runs. " }
                "In " a href=(ZED_RA_SOURCE) { "Zed's source" } ", a project with " code { "rust-toolchain.toml" }
                " or " code { "rust-toolchain" } " at its root first gets the rust-analyzer that rustup selects for that toolchain. "
                "Otherwise Zed uses the one on your " code { "PATH" } ". Either is used only if "
                code { "rust-analyzer --help" } " succeeds; if neither works, Zed downloads its own stable rust-analyzer. "
                "Run this in the project root to see what Zed will find:"
            }
            pre { code { (CHECK) } }
            p {
                "On a rustup install without the rust-analyzer component, the " code { "rust-analyzer" }
                " on the PATH is a rustup proxy, and both commands fail:"
            }
            pre { code { (MISSING) } }
            p {
                "Zed then uses its downloaded copy, which may not match your pinned toolchain. Run "
                code { "rustup component add rust-analyzer" }
                " in the project directory to install it for that toolchain, then repeat the check."
            }
            p {
                strong { "2. What happens on save. " }
                "By default, rust-analyzer runs " code { "cargo check --workspace --all-targets" }
                " every time you save. On a large workspace, Zed's docs suggest narrowing it in " code { "settings.json" } ":"
            }
            pre { code { (SCOPED_CHECK) } }
            p {
                "Cargo then checks the current package instead of the whole workspace, and skips the extra targets such as tests, benches and examples. Add "
                code { "\"checkOnSave\": false" } " to the same " code { "initialization_options" } " block to turn the check off."
            }
            p {
                strong { "3. How you debug. " }
                "Start a preconfigured debug task with " code { "debugger: start" } " from the command palette, or add your own to "
                code { ".zed/debug.json" } ". With CodeLLDB, " code { "sourceLanguages" } " must include " code { "\"rust\"" }
                ". When the build command is " code { "cargo build" } " or " code { "cargo test" }
                ", Zed can work out which binary to debug:"
            }
            pre { code { (DEBUG) } }
            p class="muted" {
                "Source read "
                time datetime="2026-12-10" { "December 10, 2026" }
                " at Zed commit 9d87420 (Zed v1.32.0 was the latest release) and GPUI commit 7272919. "
                "We ran the rustup checks with rustup 1.29.3 and Rust 1.99.1, with and without the rust-analyzer component. "
                "We did not run the Zed app itself."
            }
        }
    }
}
