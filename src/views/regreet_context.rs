//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const SOURCE: &str = "https://github.com/rharish101/ReGreet/blob/290e6f8d65b7034c5b63bc950a20bcf8277ebe5f/README.md";

pub fn context() -> Markup {
    html! {
        section class="task-guide prose regreet-context" aria-labelledby="regreet-setup" {
            h2 id="regreet-setup" { "Before you switch your login screen to ReGreet" }
            p {
                "ReGreet is the login interface, not the whole login stack. greetd starts it as its default session inside a Wayland compositor, "
                "so a working setup needs all three: greetd, a compositor such as Cage or Sway, and ReGreet."
            }
            ol {
                li {
                    strong { "Preview the look first. " }
                    "Run " code { "regreet --demo" } " to open the interface without greetd. Demo mode is meant for development: it authenticates against hardcoded credentials, which it logs at warning level. "
                    "Use it to check a theme before your next login."
                }
                li {
                    strong { "Set themes and options. " }
                    "ReGreet reads " code { "regreet.toml" } " for the background, clock, greeting, GTK, icon and cursor themes, font and power commands, and " code { "regreet.css" }
                    " for further GTK4 styling. The default build looks for both in " code { "/etc/greetd/" } "; use " code { "--config" } " or " code { "--style" } " to point elsewhere."
                }
                li {
                    strong { "Configure keyboard and monitor in the compositor. " }
                    "Keyboard layout and monitor choice are compositor settings, not ReGreet options. ReGreet uses a single monitor."
                }
                li {
                    strong { "Start it from greetd. " }
                    "The upstream Cage example for " code { "/etc/greetd/config.toml" } " is:"
                    pre { code { "[default_session]\ncommand = \"dbus-run-session cage -s -mlast -d -- regreet\"\nuser = \"greeter\"" } }
                    "Keep " code { "-s" } ": it lets you switch virtual terminals, which upstream recommends so a failing greeter does not lock you out. "
                    "The README also shows Sway, Hyprland, Niri and Gamescope sessions."
                }
                li {
                    strong { "Give the greeter user somewhere to write. " }
                    "ReGreet keeps its state and cache in " code { "/var/lib/regreet" } " and its logs in " code { "/var/log/regreet" }
                    " by default. Create both directories with permissions for the greeter user, or with systemd-tmpfiles, if your package did not."
                }
            }
            p {
                "Running ReGreet under Niri? "
                a href="/projects/niri#niri-compatibility" { "Check which applications and desktop services fit a Niri session →" }
            }
            p class="muted" {
                "Source: " a href=(SOURCE) { "ReGreet 0.5.0 README" } ", checked "
                time datetime="2026-12-07" { "December 7, 2026" }
                ". Paths are upstream build defaults; distribution packages can change them. Built with Rust has not run these commands on a login system."
            }
        }
    }
}
