//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const RELEASE: &str = "https://github.com/bee-san/RustScan/releases/tag/4.0.1";
const RELEASE_4_0_0: &str = "https://github.com/bee-san/RustScan/releases/tag/4.0.0";
const RELEASE_3_0_0: &str = "https://github.com/bee-san/RustScan/releases/tag/3.0.0";
const ADAPTIVE: &str = "https://github.com/bee-san/RustScan/blob/4.0.1/docs/adaptive-timing.md";
const KALI: &str = "https://www.kali.org/tools/rustscan/";

const BOTH_VERSIONS: &str = "# every port, then Nmap on the open ones
rustscan -a 192.168.1.10

# a range, or a list
rustscan -a 192.168.1.10 -r 1-1000
rustscan -a 192.168.1.10 -p 22,80,443

# only print the open ports, without Nmap
rustscan -a 192.168.1.10 -g

# everything after -- goes to Nmap
rustscan -a 192.168.1.10 -- -Pn -sV -sC";
const NEW_VERSIONS: &str = "# single ports and ranges together (3.0.0)
rustscan -a 192.168.1.10 -p 22,80,8000-8100

# Nmap's default scripts on the open ports (3.0.0)
rustscan -a 192.168.1.10 --nse default

# save the open ports as JSON (4.0.0)
rustscan -a 192.168.1.10 --output-json scan.jsonl

# read hosts from a file, print host:port (4.0.0)
cat hosts.txt | rustscan --host-port -p 80,443";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="rustscan"
            data-ph-capture-attribute-bwr-surface="rustscan_usage"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose rustscan-context" aria-labelledby="rustscan-commands" {
            h2 id="rustscan-commands" { "RustScan commands to start with" }
            p {
                "RustScan finds the open ports, then runs Nmap on just those. Install Nmap too, or you only get the list of ports. "
                "Scan only machines you own or have permission to test."
            }
            pre { code { (BOTH_VERSIONS) } }
            p {
                "By default Nmap only guesses the service from the port number. Our Python web server on port 8080 was reported as "
                code { "http-proxy" } " until we added " code { "-sV" } ", which checks what is really running. " code { "-sC" } " runs Nmap's default scripts."
            }

            h2 id="rustscan-versions" { "Check your version: Kali still has 2.4.1" }
            p {
                "RustScan went from 2.4.1 to 4.0.1 between December 25 and 27, 2026, after almost two years without a release. On December 27, "
                (outbound(KALI, "package_visit", "Kali")) " still packaged 2.4.1 and Arch had 3.0.0. Homebrew, " code { "cargo install rustscan" } " and the "
                (outbound(RELEASE, "release_visit", "downloads on GitHub")) " had 4.0.1. Run " code { "rustscan --version" } " to see yours."
            }
            p { "The commands above work on 2.4.1 and 4.0.1. These need the version shown, and 2.4.1 stops with an error:" }
            pre { code { (NEW_VERSIONS) } }
            p { "Two things to know when you update:" }
            ul {
                li {
                    strong { "Security. " } "In 3.0.0 and older, a hostile DNS server could make a scan hang or use a lot of memory if you scan by host name and your system can't resolve it. "
                    (outbound(RELEASE_4_0_0, "release_visit", "4.0.0 fixes that")) ". If you use the new " code { "--nuclei" } " option, you need 4.0.1."
                }
                li {
                    strong { "Your own scripts. " } "Since " (outbound(RELEASE_3_0_0, "release_visit", "3.0.0")) ", a custom script runs only if it has every tag listed in "
                    code { "~/.rustscan_scripts.toml" } ". A file that lists tags from different scripts may now select none."
                }
            }

            h2 id="rustscan-host-down" { "RustScan finds a port, but Nmap says \"Host seems down\"" }
            p {
                "Add " code { "-- -Pn" } " to the end of the command. RustScan has already connected to the port, but Nmap first does its own check that the host is up. "
                "A firewall that ignores that check makes Nmap give up. We got this on 2.4.1 and 4.0.1, and " code { "-Pn" } " fixed it on both. With "
                code { "--nse" } ", 4.0.1 adds " code { "-Pn" } " for you."
            }

            h2 id="rustscan-vs-nmap" { "Is RustScan faster than Nmap?" }
            p {
                strong { "Much faster when a firewall silently drops packets, about the same when it doesn't. " }
                "Waiting for ports that never answer is what takes time, and RustScan waits for up to 4,500 at once. We timed only the search for open ports, without the Nmap step that follows:"
            }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Scan times for RustScan and Nmap, scroll horizontally" {
                table class="task-table" {
                    thead { tr { th scope="col" { "Test" } th scope="col" { "RustScan 4.0.1" } th scope="col" { "RustScan 2.4.1" } th scope="col" { "Nmap 7.95" } } }
                    tbody {
                        tr { th scope="row" { "All ports, 300 open, the rest refuse at once" } td { "1.4 s" } td { "4.5 s" } td { "1.5 s" } }
                        tr { th scope="row" { "2,000 ports, 5 open, the rest never answer" } td { "1.5 s" } td { "1.8 s" } td { "20 to 135 s" } }
                    }
                }
            }
            p {
                "Nmap can be told to hurry: with " code { "--min-rate 2000 --max-retries 1" } " it finished the second test in 2.2 seconds. Every run of every tool found all the open ports."
            }
            ul {
                li {
                    strong { "If RustScan warns that your file limit is very small, " } "add " code { "--ulimit 5000" } ". With the limit of 1,024 that many Linux shells start with, the second test took 6 seconds instead of 1.5."
                }
                li {
                    strong { "If ports are missing on a slow connection, " } "add " code { "--adaptive" } " (3.0.0 or newer) or lower the batch size, for example " code { "-b 500" } ". In "
                    (outbound(ADAPTIVE, "docs_visit", "RustScan's own tests")) ", the default settings missed 12% of open ports over a 10 Mbit/s link with a 50 ms delay, and " code { "--adaptive" } " missed none."
                }
            }
            p class="muted" {
                "Tested on Linux on " time datetime="2026-12-27" { "December 27, 2026" }
                " with the official RustScan downloads and Debian's Nmap, as a normal user (Nmap's connect scan, " code { "-sT" } "). Times are medians of 5 to 7 runs, or the full range of 10 for the slow Nmap case. "
                "The computer scanned itself, so there was no network delay or packet loss, and the silent ports were simulated. Expect other numbers on a real network."
            }
        }
    }
}
