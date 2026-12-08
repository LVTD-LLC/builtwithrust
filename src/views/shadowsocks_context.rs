//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const README: &str =
    "https://github.com/shadowsocks/shadowsocks-rust/blob/5ba1f03a5fc2b5a3d9923322896c0fba3278ff74/README.md";
const RELEASE: &str = "https://github.com/shadowsocks/shadowsocks-rust/releases/tag/v1.25.0";

const LOOPBACK: &str = "mkdir -p www && echo 'hello through shadowsocks' > www/index.txt
python3 -m http.server 8080 --bind 127.0.0.1 -d www &
KEY=$(ssservice genkey -m 2022-blake3-aes-256-gcm)
ssserver -s 127.0.0.1:8388 -m 2022-blake3-aes-256-gcm -k \"$KEY\" &
sslocal -b 127.0.0.1:1080 -s 127.0.0.1:8388 -m 2022-blake3-aes-256-gcm -k \"$KEY\" &
sleep 2
curl --socks5-hostname 127.0.0.1:1080 http://127.0.0.1:8080/index.txt";

const SHARE: &str = "echo \"{\\\"server\\\":\\\"127.0.0.1\\\",\\\"server_port\\\":8388,\\\"method\\\":\\\"2022-blake3-aes-256-gcm\\\",\\\"password\\\":\\\"$KEY\\\"}\" > server.json
URL=$(ssurl -e server.json)
sslocal -b 127.0.0.1:1081 --server-url \"$URL\" &
sleep 2
curl --socks5-hostname 127.0.0.1:1081 http://127.0.0.1:8080/index.txt";

pub fn context() -> Markup {
    html! {
        section class="task-guide prose shadowsocks-context" aria-labelledby="shadowsocks-binaries" {
            h2 id="shadowsocks-binaries" { "Which shadowsocks-rust binary do you need?" }
            p { "Each release archive contains five programs:" }
            ul {
                li { code { "sslocal" } ": the client side. It listens on your machine as a SOCKS5 proxy by default, and can also run as an HTTP proxy, a tunnel, a transparent proxy or a tun interface." }
                li { code { "ssserver" } ": the remote server that " code { "sslocal" } " connects to." }
                li { code { "ssmanager" } ": runs several servers and adds or removes them through a manager address." }
                li { code { "ssservice" } ": one binary with " code { "local" } ", " code { "server" } " and " code { "manager" } " subcommands, plus " code { "genkey" } " for passwords." }
                li { code { "ssurl" } ": turns a server config into an " code { "ss://" } " URL and back, or prints it as a QR code with " code { "-c" } "." }
            }
            p {
                "The " a href=(RELEASE) { "v1.25.0 release" } " has static builds for Linux (x86_64, ARM, MIPS, RISC-V and LoongArch, with glibc or musl), macOS on Intel and Apple Silicon, Windows (MSVC and GNU), FreeBSD, NetBSD and Android. Each archive has a matching "
                code { ".sha256" } " file. The README also lists crates.io, Homebrew, snap, Docker and Arch Linux packages."
            }
            h2 id="shadowsocks-loopback" { "Test both ends on one machine first" }
            p {
                "Before you put a server on the internet, run the client and server on loopback. You find out whether your cipher, key and client work, without any firewall or DNS in the way. "
                "This serves a test file locally and fetches it through the proxy:"
            }
            pre { code { (LOOPBACK) } }
            p { "The last command should print " code { "hello through shadowsocks" } ". Both programs log to the terminal." }
            h3 { "What we saw with v1.25.0" }
            ol {
                li {
                    strong { "Generate 2022 keys; do not invent them. " }
                    "The 2022 ciphers need a Base64 key of exactly the cipher's key size. With " code { "-k hello-kitty" } ", " code { "ssserver" } " stopped at startup with "
                    code { "invalid key encoding" } ". A 16-byte key for the 256-bit method failed with " code { "expecting 32 bytes, but found 16 bytes" } ". "
                    "The older " code { "aes-256-gcm" } " method accepted " code { "hello-kitty" } " without complaint."
                }
                li {
                    strong { "A wrong key does not stop the client starting. " }
                    "With a key that did not match the server, " code { "sslocal" } " still started and listened. The failure appeared only on the first request: curl got an empty reply and "
                    code { "ssserver" } " logged " code { "tcp handshake failed" } " with " code { "decrypt header chunk failed" } ". "
                    code { "sslocal" } " logged nothing about it. When a client connects but pages never load, read the server log."
                }
                li {
                    strong { "UDP is off unless you ask for it. " }
                    "Started from the command line, " code { "ssserver" } " listened for TCP only. Adding " code { "-U" } " made it listen for TCP and UDP; " code { "-u" } " is UDP only."
                }
                li {
                    strong { "Share settings as a URL. " }
                    code { "ssurl -e" } " encoded the server settings, and a second client started from that URL fetched the same file:"
                    pre { code { (SHARE) } }
                }
            }
            p class="muted" {
                "Tested "
                time datetime="2026-12-08" { "December 8, 2026" }
                " with the official x86_64-unknown-linux-musl archive for "
                a href=(RELEASE) { "v1.25.0" }
                " (checksum verified), on loopback only. Usage from the "
                a href=(README) { "shadowsocks-rust README" }
                ". This is a functional check, not a security review. Check that you are allowed to run a proxy on the networks you use."
            }
        }
    }
}
