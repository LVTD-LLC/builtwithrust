//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const REPO: &str = "https://github.com/bootandy/dust/tree/v1.2.8";
const RELEASE: &str = "https://github.com/bootandy/dust/releases/tag/v1.2.8";
const MAIN_SRC: &str = "https://github.com/bootandy/dust/blob/v1.2.8/src/main.rs";
const SAMPLE_CONFIG: &str = "https://github.com/bootandy/dust/blob/v1.2.8/config/config.toml";
const CRATE: &str = "https://crates.io/crates/du-dust";

const WRONG_CRATE: &str = "$ cargo install dust
  Downloaded dust v0.1.0
error: there is nothing to install in `dust v0.1.0`, because it has no binaries";
const RIGHT_CRATE: &str = "$ cargo install du-dust
   Installed package `du-dust v1.2.8` (executable `dust`)";
const FIXTURE: &str =
    "mkdir -p myapp/src myapp/target/debug/deps myapp/node_modules myapp/.git/objects/pack myapp/assets
cd myapp
head -c 48M /dev/urandom > target/debug/myapp
head -c 24M /dev/urandom > target/debug/deps/libserde.rlib
head -c 6M /dev/urandom > .git/objects/pack/pack-1.pack
for i in $(seq 1 3000); do printf x > node_modules/f$i.js; done   # 3,000 one-byte files
head -c 12K /dev/urandom > src/main.rs
truncate -s 2G assets/disk.img                 # sparse: 2 GiB long, no blocks written
head -c 3M /dev/urandom > assets/logo.png
ln assets/logo.png assets/logo-copy.png        # hard link: one file, two names
cd ..";
const DEPTH_ONE: &str = "$ dust -d 1 myapp
 16Ki   ┌── src         │█                                      │   0%
3.0Mi   ├── assets      │██                                     │   3%
6.0Mi   ├── .git        │███                                    │   6%
 11Mi   ├── node_modules│█████                                  │  13%
 72Mi   ├── target      │██████████████████████████████         │  78%
 92Mi ┌─┴ myapp         │██████████████████████████████████████ │ 100%";
const APPARENT: &str = "$ dust -s -d 1 myapp
 16Ki   ┌── src         │█                                      │   0%
 70Ki   ├── node_modules│█                                      │   0%
6.0Mi   ├── .git        │█                                      │   0%
 72Mi   ├── target      │██                                     │   3%
2.0Gi   ├── assets      │█████████████████████████████████████  │  96%
2.1Gi ┌─┴ myapp         │██████████████████████████████████████ │ 100%";
const EXCLUDE: &str = "dust -X target myapp           # skips myapp/target: total 20Mi
dust -X target/debug myapp     # skips myapp/target/debug
dust -X myapp/target myapp     # skips nothing: looks for myapp/myapp/target
dust -X debug myapp            # skips nothing: there is no myapp/debug
dust -v '/node_modules/' myapp # regex: skips node_modules at any depth";
const CONFIG: &str = "# ~/.config/dust/config.toml
reverse=true
depth=1
no-bars=true                  # the flag is --no-percent-bars
display-apparent-size=true    # the flag is --apparent-size";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="dust"
            data-ph-capture-attribute-bwr-surface="dust_rust"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose dust-context" aria-labelledby="dust-rust" {
            h2 id="dust-rust" { "Dust is du, rewritten in Rust" }
            p {
                "The name is " code { "du" } " + Rust. Run " code { "dust" } " in a directory and it prints the biggest files and folders as a tree, "
                "with a bar showing each one's share of the total. You don't need " code { "sort" } " or " code { "head" } ": "
                "Dust picks the largest entries itself and shows about as many as fit on your screen."
            }
            ul {
                li { "Current version: " (outbound(RELEASE, "release_visit", "1.2.8")) ", released November 25, 2026, with binaries for Linux, macOS and Windows." }
                li { "License: Apache-2.0. Source: " (outbound(REPO, "repository_visit", "bootandy/dust")) "." }
            }

            h3 id="dust-install" { "Install du-dust, not dust" }
            p {
                "On crates.io the package is " (outbound(CRATE, "package_visit", "du-dust")) ". It installs a binary called " code { "dust" } ". "
                "A crate named " code { "dust" } " also exists: an unrelated library last published in 2018. Installing that one fails:"
            }
            pre { code { (WRONG_CRATE) } }
            pre { code { (RIGHT_CRATE) } }
            p {
                "Package managers use either name. Homebrew, Scoop and Snap call it " code { "dust" } ". Fedora (" code { "dnf" } ") and the "
                code { ".deb" } " files on the release page call it " code { "du-dust" } ". "
                "The README warns that the Snap version can only read files under " code { "/home" } "."
            }

            h3 id="dust-sizes" { "Why Dust's sizes don't match ls or your file manager" }
            p { "We made a small test folder with three things in it that usually cause confusion: thousands of tiny files, a sparse file and a hard link." }
            pre { code { (FIXTURE) } }
            p { "By default Dust counts the disk space each file uses, like " code { "du" } " does:" }
            pre { code { (DEPTH_ONE) } }
            ul {
                li {
                    strong { "Small files take a whole block. " }
                    "The 3,000 one-byte files hold 3,000 bytes of data but use 11 MiB of disk, because each takes a 4 KiB block on this filesystem."
                }
                li {
                    strong { "A sparse file can use no space at all. " }
                    "The 2 GiB disk image has no blocks written, so " code { "assets" } " is just the 3 MiB logo."
                }
                li {
                    strong { "A hard link is counted once. " }
                    "Only one of the logo's two names is counted, so " code { "assets" } " is 3 MiB, not 6."
                }
            }
            p {
                "Dust's total, 97,341,440 bytes (" code { "dust -o b" } "), matched " code { "du -sB1" } " exactly. "
                "With " code { "-s" } " Dust counts file length instead, which is what " code { "ls -l" } " shows:"
            }
            pre { code { (APPARENT) } }
            p {
                "Now the disk image is 96% of the total and " code { "node_modules" } " is 70 KiB. In this mode Dust also counts the hard-linked logo under both names. "
                "Its byte total was 3,252,224 higher than " code { "du -sb" } ": 3,145,728 bytes for the logo's second name, "
                "and 106,496 bytes for the folders themselves, which Dust counted and " code { "du" } " did not here."
            }
            p {
                "Neither number tells you exactly what deleting something will free. Deleting one name of a hard-linked file frees nothing, "
                "and a sparse file frees only the blocks it uses. Before you delete anything, check which mode you are looking at."
            }

            h3 id="dust-exclude" { "-X takes a path, not a name" }
            p {
                "The README describes " code { "-X ignore" } " as skipping every file and folder named " code { "ignore" } ". In 1.2.8 it works differently: "
                "a relative path given to " code { "-X" } " is joined to each folder you scan (" (outbound(MAIN_SRC, "repository_visit", "src/main.rs")) "), "
                "and an absolute path is matched as it is. A path that matches nothing is ignored without a warning. On our test folder:"
            }
            pre { code { (EXCLUDE) } }
            p {
                "So " code { "-X node_modules" } " skips only the " code { "node_modules" } " folder at the top of the folder you scan, not ones nested deeper. "
                "To skip them all, use the regex option " code { "-v" } ", which matches anywhere in the path."
            }

            h3 id="dust-flags" { "Flags you will use most" }
            ul {
                li { code { "-n 30" } ": show the 30 largest entries instead of a screenful." }
                li { code { "-d 2" } ": show only two levels of folders." }
                li { code { "-F" } ": files only, so you see the largest files wherever they are. " code { "-D" } " shows folders only." }
                li { code { "-z 10M" } ": leave out anything smaller than 10M." }
                li { code { "-t" } ": group by file extension. On the test folder, " code { ".img" } " came out as 0B, because the sparse file uses no blocks." }
                li { code { "-f" } ": count files instead of bytes. Useful for finding folders full of tiny files." }
                li { code { "--collapse node_modules" } ": show the folder's total but don't open it." }
                li { code { "-x" } ": stay on one filesystem, like " code { "du -x" } "." }
                li { code { "-j" } ": print the tree as JSON. The help text says it writes to the current directory, but in our test it printed to standard output and created no file." }
            }
            p {
                "You can set defaults in " code { "~/.config/dust/config.toml" } ". The README says keys are the long flag names, but some aren't. "
                "We tried " code { "apparent-size=true" } " and " code { "no-percent-bars=true" } ": neither did anything, and Dust gave no error. "
                "The names that work are in the " (outbound(SAMPLE_CONFIG, "repository_visit", "sample config file")) ":"
            }
            pre { code { (CONFIG) } }
            p {
                "Comparing Dust with dua? The " a href="/categories/productivity#disk-usage-workflows" { "disk usage section of the productivity directory" }
                " runs both on the same hard links and sparse files. See also " a href="/projects/dua-cli" { "dua" } " and "
                a href="/guides/rust-terminal-tools" { "other Rust terminal tools" } "."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-16" { "December 16, 2026" }
                " with the Dust 1.2.8 Linux x86_64 (musl) release binary, whose SHA-256 matched the digest GitHub lists, and with "
                code { "cargo install du-dust" } " on Rust 1.99.1. The filesystem used 4 KiB blocks. "
                "We ran Dust with " code { "-c -P -w 70" } " so the output fits this page. We did not test macOS, Windows, the Snap package or network filesystems."
            }
        }
    }
}
