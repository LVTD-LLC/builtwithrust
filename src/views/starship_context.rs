//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const RELEASE: &str = "https://github.com/starship/starship/releases/tag/v1.28.1";
const REPO: &str = "https://github.com/starship/starship/tree/v1.28.1";
const CONFIG_DOCS: &str = "https://starship.rs/config/";
const OMZ_PLUGIN: &str = "https://github.com/ohmyzsh/ohmyzsh/tree/master/plugins/starship";
const OMP_DOCS: &str = "https://ohmyposh.dev/docs/configuration/general";

const INIT_LINES: &str = "eval \"$(starship init zsh)\"     # end of ~/.zshrc
eval \"$(starship init bash)\"    # end of ~/.bashrc
starship init fish | source     # end of ~/.config/fish/config.fish";
const OMZ_RC: &str = "export ZSH=\"$HOME/.oh-my-zsh\"
ZSH_THEME=\"\"                     # no Oh My Zsh theme: Starship draws the prompt
plugins=(git)
source $ZSH/oh-my-zsh.sh
eval \"$(starship init zsh)\"      # after Oh My Zsh, not before";
const OMZ_PLUGIN_RC: &str = "plugins=(git starship)           # the plugin unsets ZSH_THEME and runs starship init";
const TIMINGS: &str = "$ starship timings
 Here are the timings of modules in your prompt (>=1ms or output):
 git_status  -   2ms  -   \"[!] \"
 directory   -  <1ms  -   \"rustapp \"
 git_branch  -  <1ms  -   \"on  main \"
 package     -  <1ms  -   \"is 📦 v0.1.0 \"
 rust        -  <1ms  -   \"via 🦀 v1.99.1 \"";
const BIG_DIR: &str = "$ starship timings              # a folder with 300,000 files
 docker_context  -  1494ms  -   \"\"
 pulumi          -   134ms  -   \"\"
 directory       -    <1ms  -   \"~/proj/big \"";
const TRIMMED: &str = "# ~/.config/starship.toml
format = \"$directory$git_branch$git_status$character\"";
const TIMEOUT_WARN: &str = "[WARN] - (starship::context): Scanning current directory timed out.
[WARN] - (starship::context): You can set scan_timeout in your config to a higher value to allow longer-running scans to keep executing.";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="starship"
            data-ph-capture-attribute-bwr-surface="starship_vs_omz"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose starship-context" aria-labelledby="starship-vs" {
            h2 id="starship-vs" { "Starship vs Oh My Zsh vs Oh My Posh" }
            p {
                "These three get compared a lot, but they don't all do the same job. "
                "Starship only draws your prompt: the line with the folder, Git branch and tool versions that appears before each command. "
                "It is one Rust binary, configured in one TOML file, and it works in Zsh, Bash, Fish, PowerShell and other shells."
            }
            ul {
                li {
                    strong { "Oh My Zsh is a Zsh framework, not just a prompt. " }
                    "It is a collection of shell scripts that adds plugins, aliases and completion setup, plus prompt themes such as the default "
                    code { "robbyrussell" } ". Starship can replace the theme. It does not replace the plugins or aliases, "
                    "so most people asking \"Starship or Oh My Zsh?\" can keep Oh My Zsh and use Starship for the prompt."
                }
                li {
                    strong { "Oh My Posh is the like-for-like alternative. " }
                    "It is also a cross-shell prompt program, written in Go. Its "
                    (outbound(OMP_DOCS, "docs_visit", "configuration")) " is JSON by default, with TOML and YAML also supported. "
                    "You would normally pick Starship or Oh My Posh, not both. We did not benchmark Oh My Posh."
                }
                li {
                    "Current Starship: " (outbound(RELEASE, "release_visit", "1.28.1")) ", released December 19, 2026, with fixes for two security advisories. "
                    "License: ISC. Source: " (outbound(REPO, "repository_visit", "starship/starship")) "."
                }
            }
            p {
                "Install it with your package manager or the official script (" code { "curl -sS https://starship.rs/install.sh | sh" } "), "
                "then add the line for your shell. We tested the Zsh and Bash lines; the Fish line is from the README:"
            }
            pre { code { (INIT_LINES) } }

            h3 id="starship-omz" { "Using Starship with Oh My Zsh" }
            p {
                "We installed Oh My Zsh from its repository, copied its default " code { ".zshrc" } " template, and added Starship. "
                "This setup gave a Starship prompt with Oh My Zsh's plugins still loaded:"
            }
            pre { code { (OMZ_RC) } }
            p {
                "Oh My Zsh also ships a " (outbound(OMZ_PLUGIN, "docs_visit", "starship plugin")) ". Adding it to "
                code { "plugins" } " does the same thing without the extra line:"
            }
            pre { code { (OMZ_PLUGIN_RC) } }
            p { "What happened with the other orders we tried:" }
            ul {
                li {
                    strong { "Starship line above " code { "source $ZSH/oh-my-zsh.sh" } ": " }
                    "a mixed prompt. Oh My Zsh's theme overwrote the left side with the " code { "robbyrussell" } " arrow, "
                    "and the right side was still Starship's. Move the line to the end."
                }
                li {
                    strong { "Starship line at the end, theme left as " code { "\"robbyrussell\"" } ": " }
                    "the prompt was Starship's, but Oh My Zsh still loaded the theme first. Set " code { "ZSH_THEME=\"\"" } " so it doesn't."
                }
            }

            h3 id="starship-cost" { "How much time it adds" }
            p {
                "Shell startup, measured with " code { "zsh -i -c exit" } " (the median of 30 runs, after 3 warm-up runs). This measures loading the config, not drawing a prompt:"
            }
            ul {
                li { "Zsh with an empty " code { ".zshrc" } ": 4.0 ms" }
                li { "Zsh with only the Starship line: 8.7 ms" }
                li { "Oh My Zsh's default template (" code { "robbyrussell" } " theme, " code { "git" } " plugin): 32.5 ms" }
                li { "Oh My Zsh with Starship and " code { "ZSH_THEME=\"\"" } ": 35.6 ms" }
                li { "Oh My Zsh with the " code { "starship" } " plugin: 37.0 ms" }
            }
            p {
                "So Oh My Zsh set the startup time, and Starship added a few milliseconds to it. "
                "Starship then runs again for every prompt. In a small Rust project in a Git repository, " code { "starship prompt" } " took a median of 6.8 ms over 20 runs. "
                code { "starship timings" } " shows where the time goes:"
            }
            pre { code { (TIMINGS) } }

            h3 id="starship-big-dirs" { "Slow prompts in big folders, and the scan_timeout warning" }
            p {
                "Starship lists the files in the current folder to decide which modules to show, such as Rust when it sees " code { "Cargo.toml" } ". "
                "In a local folder with 300,000 empty files, each prompt took about 1.7 seconds and Starship printed no warning:"
            }
            pre { code { (BIG_DIR) } }
            p {
                "The time is the folder scan. It is charged to whichever module asks for the file list first, here " code { "docker_context" } ". "
                "Raising " code { "scan_timeout" } " from its default of 30 ms to 500 ms didn't help. "
                "In the 1.28.1 source, Starship stops scanning only if it is left waiting for the next file name after that limit has passed. "
                "In a big local folder the names keep arriving faster than Starship handles them, so in our test it never triggered. "
                "A shorter " (outbound(CONFIG_DOCS, "docs_visit", "format")) " that leaves out the modules that look at files fixed it. "
                "The prompt in the same folder took 3.4 ms:"
            }
            pre { code { (TRIMMED) } }
            p {
                "The warning that does mention " code { "scan_timeout" } " appears when the file list stops arriving in time, for example on a slow network drive. "
                "We set " code { "scan_timeout = 0" } " to force it:"
            }
            pre { code { (TIMEOUT_WARN) } }
            p {
                "Two things to know when you see it. The modules that needed the file list disappear without notice: in our Rust project, the package version and "
                code { "via 🦀 v1.99.1" } " vanished from the prompt. And the warning prints only once per terminal session. "
                "After that it goes to " code { "~/.cache/starship/session_<key>.log" } ", so a prompt can stay incomplete with no further message."
            }
            p {
                "Choosing the rest of your command-line setup? Compare terminals, shells and history tools in "
                a href="/guides/rust-terminal-tools" { "the Rust terminal tools guide" } ", or see the "
                a href="/projects/fish" { "Fish" } " and " a href="/projects/nushell" { "Nushell" } " shells and "
                a href="/projects/atuin" { "Atuin" } " for shell history."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-19" { "December 19, 2026" }
                " with the Starship 1.28.1 Linux x86_64 (musl) release binary, whose SHA-256 matched the digest GitHub lists, "
                "Zsh 5.9 from Debian 13, Bash, and Oh My Zsh at commit 00c1411 (December 16, 2026), in a fresh home folder inside a Linux container on 12 CPU cores. "
                "Times will differ on your machine. Output is trimmed; the container also made Starship show a "
                code { "[Docker]" } " module, which we left out. We did not test macOS, Windows, Fish or PowerShell."
            }
        }
    }
}
