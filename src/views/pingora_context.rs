//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const REPO: &str = "https://github.com/cloudflare/pingora/tree/0.9.1";
const QUICK_START: &str = "https://github.com/cloudflare/pingora/blob/0.9.1/docs/quick_start.md";
const CORE_MANIFEST: &str = "https://github.com/cloudflare/pingora/blob/0.9.1/pingora-core/Cargo.toml";
const SERVER_SRC: &str = "https://github.com/cloudflare/pingora/blob/0.9.1/pingora-core/src/server/mod.rs";
const DOCS: &str = "https://docs.rs/pingora/0.9.1/pingora/";

const DEPS: &str = "cargo add async-trait@0.1 env_logger@0.11
cargo add pingora@0.9.1 --features lb";
// The exact file we compiled and ran on December 15, 2026; kept separate so the page shows it byte for byte.
const EXAMPLE: &str = include_str!("examples/pingora_load_balancer.rs.txt");
const RUN: &str = "python3 -m http.server 9000 &   # two throwaway backends
python3 -m http.server 9001 &
RUST_LOG=info cargo run
curl 127.0.0.1:6188/   # in another terminal";
const ROUND_ROBIN: &str = "upstream peer is: Backend { addr: Inet(127.0.0.1:9001), weight: 1, ext: {} }
upstream peer is: Backend { addr: Inet(127.0.0.1:9000), weight: 1, ext: {} }
upstream peer is: Backend { addr: Inet(127.0.0.1:9001), weight: 1, ext: {} }
upstream peer is: Backend { addr: Inet(127.0.0.1:9000), weight: 1, ext: {} }";
const NO_CMAKE: &str = "failed to execute command: No such file or directory (os error 2)
is `cmake` not installed?";
const TLS_STUB: &str = "Fail to proxy: Upstream ConnectionClosed context: Peer: addr: 1.1.1.1:443, scheme: HTTPS, sni: one.one.one.one cause:  context: while reading response headers, bytes already read: 0, status: 502, tries: 1, retry: false, GET /, Host: 127.0.0.1:6188";
const CONF: &str = "---
version: 1
grace_period_seconds: 3
graceful_shutdown_timeout_seconds: 2";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="pingora"
            data-ph-capture-attribute-bwr-surface="pingora_rust"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose pingora-context" aria-labelledby="pingora-rust" {
            h2 id="pingora-rust" { "Pingora is a Rust library, not a proxy you install" }
            p {
                "NGINX and HAProxy are programs you configure with a file. Pingora is a set of Rust crates you build your own proxy from: "
                "you implement the " code { "ProxyHttp" } " trait, which decides where each request goes, and compile the result into your own binary. "
                "Cloudflare's README says Pingora has served more than 40 million Internet requests per second for more than a few years."
            }
            ul {
                li { "Current version: " (outbound(REPO, "repository_visit", "0.9.1")) ", published on crates.io on November 3, 2026. The README gives the minimum Rust version as 1.85." }
                li { "Linux is the main platform. The README calls macOS and other Unix systems best-effort, and Windows support preliminary." }
                li { "Without a TLS feature, Pingora speaks plain HTTP only. You choose one TLS backend with a Cargo feature: " code { "openssl" } ", " code { "boringssl" } ", " code { "s2n" } " or the experimental " code { "rustls" } "." }
            }

            h3 id="pingora-example" { "A load balancer that builds with 0.9.1" }
            p {
                "This is Pingora's " (outbound(QUICK_START, "repository_visit", "quick-start load balancer")) ", changed to run without TLS against two local backends. "
                "It health-checks both backends, accepts Pingora's command-line options and prints Pingora's own logs. Add the dependencies:"
            }
            pre { code { (DEPS) } }
            p { "Then replace " code { "src/main.rs" } " with:" }
            pre { code { (EXAMPLE) } }
            p { "Start two throwaway backends and the proxy, then send it requests:" }
            pre { code { (RUN) } }
            p { "Requests alternate between the two backends:" }
            pre { code { (ROUND_ROBIN) } }

            h3 id="pingora-gotchas" { "What we ran into" }
            ul {
                li {
                    strong { "You need CMake, even without TLS. " }
                    "Version 0.9.1 of " code { "pingora-core" } " depends on " code { "flate2" } " with its " code { "zlib-ng" } " backend ("
                    (outbound(CORE_MANIFEST, "repository_visit", "Cargo.toml")) "), and that is built with CMake. "
                    "The README lists only Clang and Perl as build tools. Without CMake, the build stopped here:"
                    pre { code { (NO_CMAKE) } }
                    "With the " code { "openssl" } " feature, the build also compiles OpenSSL from source (" code { "openssl-src" } " 300.6.1, OpenSSL 3.6.3). That step is where Perl is needed."
                }
                li {
                    strong { "Without a health check, a stopped backend still gets traffic. " }
                    "Without the three health-check lines, we stopped the backend on port 9001 and got " code { "200 502 200 502" } ": round robin kept choosing it. "
                    "With " code { "TcpHealthCheck" } " running every second, six requests in a row returned 200, and the restarted backend was back in rotation within two seconds."
                }
                li {
                    strong { "Pingora prints no logs unless you set up a logger. " }
                    "It logs through the " code { "log" } " crate. Without the " code { "env_logger::init()" } " line, it wrote nothing to stderr, not even when a request failed with 502. "
                    "With the logger and " code { "RUST_LOG=info" } ", the health check logged that " code { "127.0.0.1:9001" } " had become unhealthy, with " code { "Connection refused (os error 111)" } "."
                }
                li {
                    strong { "Without a TLS feature, connections to HTTPS upstreams fail without saying why. " }
                    "Pingora still builds, using a placeholder TLS layer that does nothing. With only the " code { "lb" } " feature, we pointed the quick start's "
                    code { "HttpPeer::new(upstream, true, \"one.one.one.one\".to_string())" } " at its upstreams, 1.1.1.1:443 and 1.0.0.1:443. "
                    "Every request returned 502, and the log never mentions TLS:"
                    pre { code { (TLS_STUB) } }
                    "With " code { "features = [\"openssl\", \"lb\"]" } ", the same code reached 1.1.1.1. It answered 403 because we had left out the quick start's "
                    code { "Host" } " header, but that 403 came from 1.1.1.1 itself, not from Pingora."
                }
                li {
                    strong { "SIGTERM takes five minutes by default. " }
                    "Ctrl-C (SIGINT) exits at once. SIGTERM starts a graceful shutdown: in our test, Pingora refused new connections within two seconds, but the process kept running until exactly 300 seconds had passed. "
                    "That is the default " code { "grace_period_seconds" } " in " (outbound(SERVER_SRC, "repository_visit", "pingora-core's server")) ". "
                    "A service manager that stops services with SIGTERM may kill Pingora before that time is up. "
                    "Set the grace period yourself in a config file and start the proxy with " code { "-c conf.yaml" } ". The example calls "
                    code { "Opt::parse_args()" } ", which is what makes the " code { "-c" } " option work. With this file, SIGTERM exited after 3 seconds:"
                    pre { code { (CONF) } }
                }
            }
            p {
                "API reference: " (outbound(DOCS, "package_visit", "pingora 0.9.1 on docs.rs")) ". "
                "More " a href="/categories/infrastructure" { "infrastructure tools built with Rust" } ", or " a href="/?stack=tokio" { "other projects built on Tokio" } "."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-15" { "December 15, 2026" }
                " with pingora 0.9.1 from crates.io and Rust 1.99.1 on Linux x86_64, without TLS and with the openssl feature. "
                "The backends were Python's built-in " code { "http.server" } ", and we stopped the proxy with Ctrl-C and SIGTERM. "
                "We did not test macOS, Windows, the boringssl, s2n or rustls features, or graceful upgrades (" code { "-u" } " with SIGQUIT)."
            }
        }
    }
}
