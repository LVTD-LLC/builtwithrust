//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const INSTALL_DOCS: &str = "https://rust-lang.github.io/rustup/installation/index.html";
const OVERRIDES_DOCS: &str = "https://rust-lang.github.io/rustup/overrides.html";
const ENV_DOCS: &str = "https://rust-lang.github.io/rustup/environment-variables.html";
const WINDOWS_DOCS: &str = "https://rust-lang.github.io/rustup/installation/windows.html";
const AUTO_INSTALL_ISSUE: &str = "https://github.com/rust-lang/rustup/issues/4836";
const LICENSE_SOURCE: &str =
    "https://github.com/rust-lang/rustup/blob/8e29d6d9ea487882146a82e3615fd4a5d244edd1/Cargo.toml";

const VERSION: &str = "$ rustup --version
rustup 1.29.3 (edbc831ce 2026-11-02)
info: This is the version for the rustup toolchain manager, not the rustc compiler.";

const NO_DEFAULT: &str = "$ rustc --version
error: rustup could not choose a version of rustc to run, because one wasn't specified explicitly, and no default is configured.
help: run 'rustup default stable' to download the latest stable release of Rust and set it as your default toolchain.";

const PRECEDENCE: &str = "$ rustup show active-toolchain
stable-x86_64-unknown-linux-gnu (default)

$ printf '[toolchain]\\nchannel = \"1.98.0\"\\n' > rust-toolchain.toml
$ rustup show active-toolchain
1.98.0-x86_64-unknown-linux-gnu (overridden by '~/app/rust-toolchain.toml')

$ rustup override set stable
info: override toolchain for ~/app set to stable-x86_64-unknown-linux-gnu
$ rustup show active-toolchain
stable-x86_64-unknown-linux-gnu (directory override for '~/app')

$ RUSTUP_TOOLCHAIN=1.98.0 rustup show active-toolchain
1.98.0-x86_64-unknown-linux-gnu (overridden by environment variable RUSTUP_TOOLCHAIN)

$ RUSTUP_TOOLCHAIN=1.98.0 rustc +stable --version
rustc 1.100.1 (20ddd0171 2026-11-25)

$ rustup override unset
info: override toolchain for '~/app' removed
$ rustc --version
rustc 1.98.0 (88d9e12ae 2026-08-18)";

const AUTO_INSTALL: &str =
    "warn: the missing active toolchain `1.96.0-x86_64-unknown-linux-gnu` has been auto-installed
warn: auto-installation is deprecated for most `rustup` commands
warn: scripts relying on this behavior in `rustup` may stop working in the future
warn: to install the active toolchain, use `rustup install` instead
warn: see <https://github.com/rust-lang/rustup/issues/4836> for more info";

const CI_PIN: &str = "$ RUSTUP_AUTO_INSTALL=0 cargo --version
error: toolchain '1.97.0-x86_64-unknown-linux-gnu' is not installed
help: run `rustup toolchain install` to install it
$ rustup install
info: syncing channel updates for 1.97.0-x86_64-unknown-linux-gnu
info: latest update on 2026-07-09 for version 1.97.0 (2d8144b78 2026-07-07)
info: downloading 3 components
info: the active toolchain `1.97.0-x86_64-unknown-linux-gnu` has been installed
info: it's active because: overridden by '~/app/rust-toolchain.toml'
info: checking for self-update (current version: 1.29.3)";

pub fn context() -> Markup {
    html! {
        section class="task-guide prose rustup-context" aria-labelledby="rustup-explained" {
            h2 id="rustup-explained" { "What rustup installs, and which Rust toolchain it runs" }
            p {
                "rustup is the installer and version manager for Rust, not the compiler. It downloads toolchains (each with its own "
                code { "rustc" } ", " code { "cargo" } " and standard library) and decides which one runs each time you type "
                code { "cargo" } " or " code { "rustc" } ". To install it, use the command on "
                a href="https://rustup.rs" { "rustup.rs" } ". Its own version is separate from your Rust version:"
            }
            pre { code { (VERSION) } }

            h3 id="rustup-files" { "What is in ~/.rustup and ~/.cargo" }
            p {
                "On Linux and macOS, rustup uses two directories in your home folder. You can move them by setting "
                code { "RUSTUP_HOME" } " and " code { "CARGO_HOME" } " before running the installer ("
                a href=(INSTALL_DOCS) { "installation docs" } "); you then have to keep both variables set."
            }
            ul {
                li {
                    code { "~/.cargo/bin" } " holds " code { "rustup" } " and small proxy commands: " code { "cargo" } ", "
                    code { "rustc" } ", " code { "rustfmt" } ", " code { "rust-analyzer" } " and others. "
                    "On Linux these are symlinks to the rustup binary. This is the directory that goes on your "
                    code { "PATH" } "."
                }
                li {
                    code { "~/.rustup/toolchains" } " holds one directory per installed toolchain, such as "
                    code { "stable-x86_64-unknown-linux-gnu" } ". This is where the disk space goes: in our test each toolchain took 578 to 600 MB, "
                    "even with the minimal profile. " code { "rustup toolchain list" } " shows what is installed, and "
                    code { "rustup toolchain uninstall 1.98.0" } " removes one."
                }
                li {
                    code { "~/.rustup/settings.toml" } " records your default toolchain, the install profile and any directory overrides (see below)."
                }
            }
            p {
                "Installing rustup does not install Rust until you pick a default. Until then, every proxy fails like this:"
            }
            pre { code { (NO_DEFAULT) } }
            p {
                code { "rustup self uninstall" } " deletes both directories. That includes everything else in "
                code { "~/.cargo" } ": the crate download cache, " code { "~/.cargo/config.toml" }
                " and any tool you installed with " code { "cargo install" } ". We checked this by adding a file to each before uninstalling."
            }

            h3 id="rustup-toolchain-order" { "Which toolchain runs" }
            p {
                "rustup takes the first of these that is set ("
                a href=(OVERRIDES_DOCS) { "overrides docs" } "):"
            }
            ol {
                li { "a " code { "+toolchain" } " argument, such as " code { "cargo +nightly build" } ";" }
                li { "the " code { "RUSTUP_TOOLCHAIN" } " environment variable;" }
                li { "a directory override, set with " code { "rustup override set" } ";" }
                li { "a " code { "rust-toolchain.toml" } " file in the current directory or a parent;" }
                li { "your default toolchain." }
            }
            p {
                "One exception: overrides and toolchain files are matched by walking up from the current directory, "
                "so a " code { "rust-toolchain.toml" } " in a closer directory beats an override set on a parent. "
                code { "rustup show active-toolchain" } " prints the toolchain and the reason. This is each step in a test project:"
            }
            pre { code { (PRECEDENCE) } }
            p {
                "The catch is step 3. " code { "rustup override set" } " is saved in your own "
                code { "~/.rustup/settings.toml" } ", not in the project, and it beats the "
                code { "rust-toolchain.toml" } " the project commits. If your build behaves differently from CI or a teammate's machine, run "
                code { "rustup show active-toolchain" } " in the project and remove a stale override with "
                code { "rustup override unset" } "."
            }

            h3 id="rustup-ci" { "Pinned toolchains in CI" }
            p {
                "When " code { "rust-toolchain.toml" } " names a version you do not have, rustup 1.29.3 downloads it the first time any command needs it, even "
                code { "rustup show active-toolchain" } ". It now warns that this is going away for most rustup commands ("
                a href=(AUTO_INSTALL_ISSUE) { "issue 4836" } "). In a project pinned to 1.96.0:"
            }
            pre { code { (AUTO_INSTALL) } }
            p {
                "To make the install an explicit step, set " code { "RUSTUP_AUTO_INSTALL=0" } " ("
                a href=(ENV_DOCS) { "environment variables" } ") and run " code { "rustup install" }
                " with no arguments, which installs the toolchain the project asks for:"
            }
            pre { code { (CI_PIN) } }
            p {
                "On Windows, rustup works the same way, but the default MSVC toolchain also needs Visual Studio's linker and libraries. See the "
                a href=(WINDOWS_DOCS) { "Windows notes" } ". Editors use the same rules: "
                a href="/projects/zed" { "Zed" } " asks rustup which rust-analyzer belongs to the project's toolchain."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-12" { "December 12, 2026" }
                " with rustup 1.29.3 on Linux x86_64, installed from rustup.rs into an empty home directory, with Rust 1.100.1 (stable), 1.98.0, 1.97.0 and 1.96.0 in the minimal profile. "
                "Output is copied from that run, with the home directory shown as ~. We did not test Windows or macOS. rustup is licensed "
                a href=(LICENSE_SOURCE) { "MIT OR Apache-2.0" } "."
            }
        }
    }
}
