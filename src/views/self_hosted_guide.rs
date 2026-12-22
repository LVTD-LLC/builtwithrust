//! Native, cached editorial guide: twelve self-hosted Rust servers with measured memory.
use maud::{Markup, PreEscaped, html};

pub const TITLE: &str = "Self-hosted Rust apps: 12 tested for memory";

/// Listings that link back to this guide; the table and the choice list both cover exactly these.
pub const APPS: &[&str] = &[
    "rustpad",
    "dufs",
    "rustypaste",
    "wastebin",
    "atuin",
    "rustical",
    "sqlpage",
    "garage",
    "vaultwarden",
    "kanidm",
    "meilisearch",
    "tuwunel",
];

// slug, name and version, idle MB, after-use MB, private MB after use, workload
const RESULTS: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("dufs", "Dufs 0.48.0", "3.5", "3.8", "0.7", "500 uploads, 1,000 downloads and one 200 MB file"),
    ("rustpad", "Rustpad (Feb 2025 image)", "3.1", "4.8", "1.9", "100 documents edited"),
    ("rustypaste", "Rustypaste 0.18.2", "7.9", "9.0", "2.4", "500 uploads of about 4 KB, each read back"),
    ("wastebin", "wastebin 3.9.0", "11", "13", "4", "500 pastes of about 4 KB, each read back"),
    ("atuin", "Atuin server 18.29.0", "10", "13", "4", "5,000 history entries synced"),
    ("rustical", "RustiCal 0.20.3", "18", "20", "4", "500 events added, calendar read 20 times"),
    ("sqlpage", "SQLPage 0.48.0", "18", "26", "10", "500 loads of a 100-row table"),
    ("garage", "Garage 2.6.0", "24", "38", "7", "300 objects of 1 MB, written and read"),
    ("vaultwarden", "Vaultwarden 1.38.0 (Debian image)", "27", "56", "29", "300 items saved, 50 full syncs"),
    ("kanidm", "Kanidm 1.12.4", "38", "75", "45", "200 accounts created, 50 logins"),
    ("meilisearch", "Meilisearch 1.60.2", "23", "79", "41", "20,000 documents indexed, 500 searches"),
    ("tuwunel", "Tuwunel 2.1.1", "101", "124", "51", "2 users, 1,000 messages, 40 full syncs"),
];

const CHECK: &str = r#"grep -E '^(VmHWM|VmRSS|RssAnon|Threads)' /proc/$(pidof vaultwarden)/status
# VmHWM:     37644 kB    highest resident memory so far
# VmRSS:     37644 kB    resident memory now
# RssAnon:   21204 kB    private part of it
# Threads:   31"#;

pub fn body(site_url: &str) -> Markup {
    let url = format!("{site_url}/guides/self-hosted-rust-apps");
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
            {"@type": "Article", "@id": url, "url": url, "headline": TITLE,
             "datePublished": "2026-12-22", "dateModified": "2026-12-22",
             "author": {"@type": "Organization", "name": "Built with Rust editorial", "url": site_url}},
            {"@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Projects", "item": site_url},
                {"@type": "ListItem", "position": 2, "name": "Guides", "item": format!("{site_url}/guides")},
                {"@type": "ListItem", "position": 3, "name": "Self-hosted Rust apps", "item": url}]}
        ]
    });
    let app = |slug: &str, name: &str| html! { a href=(format!("/projects/{slug}")) { (name) } };
    html! {
        article class="python-guide page" {
            nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
            h1 { (TITLE) }
            p class="small muted" { "Built with Rust editorial · " time datetime="2026-12-22" { "December 22, 2026" } }
            p class="guide-lead" { "We ran the official builds of 12 self-hosted servers written in Rust and measured memory twice: idle, then after a short scripted task. Eleven of them idled below 40 MB. After the task, the lightest held 4 MB and the heaviest, a Matrix chat server, 124 MB. The biggest surprise was Vaultwarden, which kept about twice as much memory on its Alpine image as on its default one." }
            p { "Use this page to pick an app, see what else it needs, and judge whether it fits a small server. “Written in Rust” describes the server program. Some of these apps ship a web interface written in other languages." }

            h2 id="results" { "Memory idle and after use" }
            p { "Each app started with an empty data folder on two CPU threads. We read its memory after 60 seconds idle, ran the task in the last column, waited 30 seconds and read it again. Figures are medians of three to five runs, in MB." }
            p class="python-table-hint small muted" { "Scroll the table sideways to see every column." }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Memory use of 12 self-hosted Rust apps" { table class="task-table" {
                caption { "Resident memory of 12 self-hosted Rust servers, sorted by use after the task" }
                thead { tr { th scope="col" { "App" } th scope="col" { "Idle" } th scope="col" { "After use" } th scope="col" { "Private, after use" } th scope="col" { "Task" } } }
                tbody { @for (slug, name, idle, after, private, task) in RESULTS {
                    tr { th scope="row" { (app(slug, name)) } td { (idle) } td { (after) } td { (private) } td { (task) } }
                } }
            } }
            p { "“Idle” and “After use” are resident memory: everything the process has in RAM, including the parts of its program file that are loaded. “Private” is the share that holds the app’s own data. Linux can drop unchanged file pages when memory runs short, but private memory has to stay in RAM or go to swap." }
            p { "The tasks differ, so the table does not rank the apps by efficiency. It shows what each one held after one short test. Kanidm’s four runs split into two groups, near 66 and 85 MB; the table shows the middle." }

            h2 id="choose" { "Pick by the job" }
            h3 { "Your own data" }
            ul {
                li { strong { (app("vaultwarden", "Vaultwarden")) } " stores passwords for Bitwarden clients in SQLite by default. Its web vault " a href="https://github.com/dani-garcia/vaultwarden/wiki/Enabling-HTTPS" { "needs HTTPS in most browsers" } ", so plan for a reverse proxy. Set up " a href="/guides/vaultwarden-backup-restore" { "a backup you have restored once" } " before you move real passwords in." }
                li { strong { (app("rustical", "RustiCal")) } " syncs calendars and contacts over CalDAV and CardDAV and keeps everything in one SQLite file. Its " a href="https://github.com/lennart-k/rustical" { "README" } " warns that it is under active development and may have rough edges." }
                li { strong { (app("atuin", "Atuin")) } " syncs shell history between machines. The server is a separate program, " code { "atuin-server" } ". It needs a database address before it starts; SQLite is enough. Registration is closed by default. You can leave it closed and " a href="https://github.com/atuinsh/atuin/blob/v18.29.0/docs/docs/self-hosting/server-setup.md" { "create your account from the server" } " with " code { "atuin-server admin user create" } "." }
            }
            h3 { "Files and pastes" }
            ul {
                li { strong { (app("dufs", "Dufs")) } " shares a folder through the browser and WebDAV, with no database. It is read-only until you allow uploads. Our " a href="/guides/dufs-vs-miniserve" { "comparison with miniserve" } " covers its permission rules." }
                li { strong { (app("garage", "Garage")) } " gives you S3-compatible object storage. The " a href="https://garagehq.deuxfleurs.fr/documentation/quick-start/" { "quick start" } " sets up one server and a first bucket with " code { "--single-node --default-bucket" } ". It also warns that one node has no redundancy, and its sample config stores data in " code { "/tmp" } ", so change those paths. We did the same setup by hand, with SQLite." }
                li { strong { (app("wastebin", "wastebin")) } " shares code and text snippets. Without " code { "WASTEBIN_DATABASE_PATH" } " it keeps pastes in memory only: in our check, a paste returned 404 after a restart. The " a href="https://github.com/matze/wastebin/tree/3.9.0" { "README" } " also advises against putting it on the open internet without rate limiting." }
                li { strong { (app("rustypaste", "Rustypaste")) } " takes any file through " code { "curl" } " and returns a short link. Files sit in a plain folder. The upload tokens are commented out in the sample config, so set one before you expose it." }
                li { strong { (app("rustpad", "Rustpad")) } " is a shared text editor for quick sessions. By default documents live in memory and " a href="https://github.com/ekzhang/rustpad" { "disappear on restart or after 24 hours of inactivity" } ". Set " code { "SQLITE_URI" } " to keep them. The published image dates from February 2025." }
            }
            h3 { "People and chat" }
            ul {
                li { strong { (app("kanidm", "Kanidm")) } " handles accounts, passkeys and single sign-on. It will not start without a TLS certificate and key. The project’s own " a href="https://kanidm.github.io/kanidm/stable/preparing_for_your_deployment.html" { "sizing advice" } " is 64 KB of RAM per entry." }
                li { strong { (app("tuwunel", "Tuwunel")) } " is a Matrix homeserver with a built-in database. Choose " code { "server_name" } " carefully: its example config says it cannot be changed later without wiping the database." }
            }
            h3 { "Parts for something you are building" }
            ul {
                li { strong { (app("meilisearch", "Meilisearch")) } " adds search to a site or app. Started without a master key, it accepts requests from anyone who can reach it, and says so in its log." }
                li { strong { (app("sqlpage", "SQLPage")) } " turns " code { ".sql" } " files into web pages. It works with SQLite, PostgreSQL, MySQL and SQL Server." }
            }

            h2 id="vaultwarden" { "Vaultwarden: the image tag changed the result" }
            p { "Published figures for Vaultwarden’s memory disagree widely. We found one reason and one likely reason." }
            p { "The first is the image. We ran the same version and the same task on both official variants. The default tag (" code { "latest" } ", or " code { "1.38.0" } ") is built on Debian. The " code { "-alpine" } " tag is the smaller alternative." }
            div class="task-table-wrap" tabindex="0" role="region" aria-label="Vaultwarden memory by image" { table class="task-table" {
                caption { "Vaultwarden 1.38.0, 300 items and 50 full syncs, resident memory in MB" }
                thead { tr { th scope="col" { "Image" } th scope="col" { "Runs" } th scope="col" { "Idle, median" } th scope="col" { "30 s after use, median" } th scope="col" { "30 s after use, range" } } }
                tbody {
                    tr { th scope="row" { "Debian (default)" } td { "5" } td { "27" } td { "56" } td { "51 to 67" } }
                    tr { th scope="row" { "Alpine" } td { "5" } td { "37" } td { "116" } td { "79 to 154" } }
                }
            } }
            p { "Both grew during the task. The Debian build peaked between 76 and 138 MB, then gave much of that back within 30 seconds. The Alpine build kept it. In a separate Alpine run, memory was unchanged two minutes after the last request. Three earlier Alpine runs, made while other tests were running, ended at 106, 132 and 367 MB." }
            p { "The two builds differ in more than one way. One known difference is that the " a href="https://github.com/dani-garcia/vaultwarden/blob/1.38.0/docker/Dockerfile.alpine" { "Alpine build turns on the mimalloc memory allocator" } " and the Debian build does not. We did not test whether that is the cause. If memory is tight, start with the default image." }
            p { "The likely second reason is the measuring tool. " a href="https://selfhostatlas.com/blog/idle-ram-by-language-and-database" { "SelfHost Atlas" } ", which measures idle memory for hundreds of self-hosted apps, lists Vaultwarden at 7 MB in its " a href="https://doi.org/10.5281/zenodo.22983606" { "open dataset" } ". It reads " code { "docker stats" } ", which " a href="https://docs.docker.com/reference/cli/docker/container/stats/" { "subtracts inactive file cache" } ". Our idle Debian run showed 27 MB resident, but only 6 MB of that was private. That is close to the 7 MB figure, though we did not run " code { "docker stats" } " ourselves." }

            h2 id="fit" { "Will they fit on a 1 GB server?" }
            p { "Added together, with the Debian build of Vaultwarden, the 12 apps come to about 285 MB idle and 460 MB after our tasks. The median peaks add up to about 620 MB. Several of the lighter apps should fit on a 1 GB server, but we did not test that. Leave room for the operating system, a reverse proxy and peaks, and add apps one at a time." }
            p { "Three things can push the total up:" }
            ul {
                li { strong { "Search indexing. " } "Meilisearch peaked at 148 MB while indexing about 11 MB of JSON, with indexing capped at 512 MB. By default it may use up to two thirds of available memory for indexing, so set " code { "--max-indexing-memory" } " on a small server. It also uses spare RAM as file cache, as its " a href="https://www.meilisearch.com/docs/learn/engine/storage" { "storage documentation" } " explains." }
                li { strong { "More CPU threads. " } "With 12 CPU threads instead of two, Tuwunel started 602 program threads instead of 70 and idled at 126 MB instead of 101. Meilisearch idled at 43 MB instead of 23. The other apps moved by about 3 MB or less." }
                li { strong { "Real accounts. " } "Our Tuwunel test had federation turned off, two users and one room. Joining large public rooms is a different workload, and we did not test it." }
            }

            h2 id="disk" { "Slow writes caused trouble too" }
            p { "Our machine had plenty of RAM, so these tests could not show what happens when memory runs out. We did see failures when writes were slow and several arrived at once. The disk took 25 to 75 milliseconds to confirm each small write. The three apps below all store data in SQLite:" }
            ul {
                li { "wastebin needed roughly a quarter to two thirds of a second per paste. With 16 pastes sent at once, requests passed its five-second limit and returned " code { "408" } "." }
                li { "RustiCal returned " code { "500" } " with “database is locked” when we added events eight at a time. One at a time, all 500 were saved." }
                li { "Kanidm returned a database lock timeout once, while other tests shared the disk." }
            }
            p { "We did not repeat this on a faster disk. Before you use an SD card or a crowded virtual server, check its write speed. Keep SQLite databases on a local disk: SQLite " a href="https://sqlite.org/useovernet.html" { "warns" } " that faulty file locking on network filesystems has corrupted databases." }

            h2 id="measure" { "Measure your own install" }
            p { "On Linux, ask the kernel about the running process. This is the reading behind our tables:" }
            pre { code { (CHECK) } }
            p { "That output came from an idle Alpine build of Vaultwarden, free to use all 12 CPU threads. Take one reading after a fresh start and another after a normal day of use. " code { "VmHWM" } " is the approximate peak for this process. Set any container limit well above it, because the limit also counts file cache and other processes in the container. The Linux manual describes " a href="https://man7.org/linux/man-pages/man5/proc_pid_status.5.html" { "each field" } "." }

            h2 id="method" { "Method and limits" }
            p { "We ran the tests on December 22, 2026, on x86_64 Linux. The machine had 12 CPU threads and 251 GB of RAM, and each app was pinned to two of them. In this guide, 1 MB means 1,024 kB. We used release binaries whose SHA-256 matched the digest on GitHub, or binaries taken from the official container images, and ran them directly instead of in Docker. Memory limits were not enforced, so an app that sizes its caches from total RAM could behave differently on a small server." }
            ul {
                li { "All data was synthetic. Vaultwarden items were created through its API with placeholder encrypted text. Atuin was tested with its own client." }
                li { "Kanidm ran without its web interface, because its files must sit at a fixed path in the container. Rustpad used its default in-memory storage." }
                li { "Four runs failed with request or database timeouts while tests ran in parallel: two of wastebin, one of Kanidm and one in Atuin’s client. We repeated those apps on their own and left the failed runs out of the medians." }
                li { "The 12-thread readings are idle only, and used the Alpine build of Vaultwarden." }
            }
            p { "We left out listed servers that need outside accounts or clients for a fair test. These include " (app("stalwart", "Stalwart")) " for mail, " (app("bichon", "Bichon")) " for email archives, " (app("rustdesk", "RustDesk")) "’s relay server and " (app("redlib", "Redlib")) ", which reads from Reddit. The " a href="/categories/infrastructure" { "Infrastructure" } ", " a href="/categories/security" { "Security" } " and " a href="/categories/communication" { "Communication" } " categories list more servers to choose from." }

            script type="application/ld+json" { (PreEscaped(schema.to_string())) }
        }
    }
}
