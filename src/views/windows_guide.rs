//! Native, cached editorial guide: Windows desktop apps in the directory whose code is mostly Rust.
//! Signatures, winget IDs and ARM64 downloads were read from the release files on `CHECKED`.
use maud::{Markup, PreEscaped, html};

pub const TITLE: &str = "Rust apps for Windows: 30 installers checked";
pub const DESCRIPTION: &str = "30 Windows apps written mostly in Rust: which installers are signed, which you can install with winget, and which have an ARM64 version.";
const CHECKED: &str = "2026-12-28";
const CHECKED_LABEL: &str = "December 28, 2026";

struct App {
    slug: &'static str,
    name: &'static str,
    job: &'static str,
    /// Organization or person named in the installer's signature; None when it has no signature.
    signer: Option<&'static str>,
    winget: Option<&'static str>,
    arm64: &'static str,
}

const fn app(
    slug: &'static str,
    name: &'static str,
    job: &'static str,
    signer: Option<&'static str>,
    winget: Option<&'static str>,
    arm64: &'static str,
) -> App {
    App { slug, name, job, signer, winget, arm64 }
}

const YES: &str = "Yes";
const NO: &str = "No";
/// Issues certificates to open-source projects that apply for one.
const SIGNPATH: Option<&str> = Some("SignPath Foundation");

const CODE: &[App] = &[
    app("zed", "Zed", "Code editor with live collaboration", Some("Zed Industries"), Some("ZedIndustries.Zed"), YES),
    app("lapce", "Lapce", "Code editor", None, Some("Lapce.Lapce"), NO),
    app("warp", "Warp", "Terminal with AI agents", Some("Denver Technologies (Warp)"), Some("Warp.Warp"), YES),
    app("alacritty", "Alacritty", "Terminal", None, Some("Alacritty.Alacritty"), NO),
    app("wezterm", "WezTerm", "Terminal with panes and tabs", None, Some("wez.wezterm"), NO),
    app("rio", "Rio", "Terminal", None, Some("raphamorim.rio"), YES),
];

const DESIGN: &[App] = &[
    app(
        "photocraft",
        "PhotoCraft",
        "Photo editor that opens layered PSD files",
        Some("Learning Machines"),
        Some("ArtCraft.PhotoCraft"),
        YES,
    ),
    app("filmcraft", "FilmCraft", "Video editor", Some("Learning Machines"), Some("ArtCraft.FilmCraft"), YES),
    app("concat", "Concat", "Video editor with automatic captions", None, None, NO),
    app("solidcraft", "SolidCraft", "3D CAD", None, Some("bherbruck.SolidCraft"), YES),
    app("rnote", "Rnote", "Handwritten notes and sketches", None, Some("flxzt.rnote"), NO),
    app("gyroflow", "Gyroflow", "Video stabilizer", None, Some("Gyroflow.Gyroflow"), YES),
    app("cap", "Cap", "Screen recorder with share links", SIGNPATH, Some("CapSoftware.Cap"), "Not found"),
    app("oculante", "Oculante", "Image viewer", None, None, NO),
];

const EVERYDAY: &[App] = &[
    app("rustdesk", "RustDesk", "Remote desktop", Some("Purslane"), None, YES),
    app("krokiet", "Krokiet", "Duplicate file and similar image finder", None, Some("qarmin.krokiet"), NO),
    app("espanso", "Espanso", "Text expander", SIGNPATH, Some("Espanso.Espanso"), NO),
    app("kanata", "Kanata", "Keyboard remapper", None, Some("jtroo.kanata_gui"), YES),
    app("ludusavi", "Ludusavi", "PC game save backup", None, Some("mtkennerly.ludusavi"), NO),
    app("monolith", "Monolith", "Saves a web page as one HTML file", None, Some("Y2Z.Monolith"), NO),
    app("harper", "Harper", "Offline English grammar checker", Some("Automattic"), None, NO),
    app("jan", "Jan", "Chat with AI models on your own computer", Some("Jan AI"), Some("Jan.Jan"), YES),
];

const ONLINE: &[App] = &[
    app("mailcraft", "MailCraft", "Mail and calendar, in public beta", Some("UCS Care Group"), None, YES),
    app("halloy", "Halloy", "IRC chat", SIGNPATH, Some("squidowl.halloy"), NO),
    app("sniffnet", "Sniffnet", "Network traffic monitor", SIGNPATH, None, YES),
    app("yaak", "Yaak", "API client", Some("Mountain Loop Labs"), Some("Yaak.app"), YES),
    app("cartero", "Cartero", "HTTP client", Some("Daniel Rodriguez (developer)"), Some("DaniRodríguez.Cartero"), YES),
    app("rqbit", "rqbit", "BitTorrent client", None, None, NO),
    app("sonora", "Sonora", "Music player for streaming and local files", None, Some("SonoraHQ.Sonora"), YES),
    app("neothesia", "Neothesia", "Shows MIDI songs as falling piano notes", None, None, NO),
];

const GROUPS: &[(&str, &str, &[App])] = &[
    ("editors-terminals", "Code editors and terminals", CODE),
    ("photo-video-design", "Photo, video and design", DESIGN),
    ("files-everyday", "Files, writing and everyday tools", EVERYDAY),
    ("internet-music", "Mail, network and music", ONLINE),
];

pub fn lists(slug: &str) -> bool {
    GROUPS.iter().any(|(_, _, apps)| apps.iter().any(|a| a.slug == slug))
}

const INSTALL: &str = "winget install --id ZedIndustries.Zed -e";
const TOOLS: &str = "winget install sharkdp.fd sharkdp.bat ajeetdsouza.zoxide Starship.Starship";
const SIGNATURE: &str = r"Get-AuthenticodeSignature .\installer.exe | Format-List Status, SignerCertificate";

const SMARTSCREEN: &str = "https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation";
const WINGET_DOCS: &str = "https://learn.microsoft.com/en-us/windows/package-manager/winget/install";
const WINGET_REPO: &str = "https://github.com/microsoft/winget-pkgs/tree/fa571dbec431960a035b8a7cb0d282113d2670cd";

fn link(slug: &str, name: &str) -> Markup {
    html! {
        a href=(format!("/projects/{slug}"))
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="windows_guide"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

fn table(title: &str, apps: &[App]) -> Markup {
    html! {
        div class="task-table-wrap" tabindex="0" role="region" aria-label={ (title) ", scroll horizontally" } {
            table class="task-table" {
                thead { tr { th scope="col" { "App" } th scope="col" { "What it does" } th scope="col" { "Signed by" } th scope="col" { "winget ID" } th scope="col" { "ARM64" } } }
                tbody { @for a in apps {
                    tr {
                        th scope="row" { (link(a.slug, a.name)) }
                        td { (a.job) }
                        td { @if let Some(signer) = a.signer { (signer) } @else { span class="muted" { "Not signed" } } }
                        td { @if let Some(id) = a.winget { code { (id) } } @else { span class="muted" { "Not in winget" } } }
                        td { (a.arm64) }
                    }
                } }
            }
        }
    }
}

pub fn body(site_url: &str) -> Markup {
    let url = format!("{site_url}/guides/rust-apps-for-windows");
    let apps = || GROUPS.iter().flat_map(|(_, _, apps)| apps.iter());
    let total = apps().count();
    let signed = apps().filter(|a| a.signer.is_some()).count();
    let winget = apps().filter(|a| a.winget.is_some()).count();
    let arm64 = apps().filter(|a| a.arm64 == YES).count();
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
            {"@type": "Article", "@id": url, "url": url, "headline": TITLE,
             "datePublished": CHECKED, "dateModified": CHECKED,
             "author": {"@type": "Organization", "name": "Built with Rust editorial", "url": site_url}},
            {"@type": "ItemList", "name": "Windows apps written in Rust", "numberOfItems": total,
             "itemListElement": apps().enumerate().map(|(i, a)| serde_json::json!({
                "@type": "ListItem", "position": i + 1, "name": a.name, "url": format!("{site_url}/projects/{}", a.slug)
             })).collect::<Vec<_>>()},
            {"@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Projects", "item": site_url},
                {"@type": "ListItem", "position": 2, "name": "Guides", "item": format!("{site_url}/guides")},
                {"@type": "ListItem", "position": 3, "name": "Rust apps for Windows", "item": url}]}
        ]
    });
    html! {
        article class="python-guide windows-guide page" {
            nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
            h1 { (TITLE) }
            p class="small muted" { "Built with Rust editorial · " time datetime=(CHECKED) { (CHECKED_LABEL) } }
            p class="guide-lead" {
                "These " (total) " Windows apps are open source and at least half Rust. We downloaded the 64-bit installer or program for each one. "
                (signed) " are signed by a named publisher, " (winget) " can be installed with winget, and " (arm64) " also have an ARM64 version."
            }
            p {
                "Each name opens our page for that app, with its current Rust share, stars and links to the official site and source code. "
                "Looking for something to play? See " a href="/categories/games" { "games written in Rust" } ". "
                a href=(super::spanish_guide::PATH) hreflang="es" lang="es" { "¿Buscas aplicaciones en español?" }
            }
            p class="python-table-hint small muted" { "Scroll the tables sideways to see every column." }

            @for (id, title, apps) in GROUPS {
                h2 id=(id) { (title) }
                (table(title, apps))
            }
            p class="small muted" { "Checked " (CHECKED_LABEL) ". “Not in winget” means the app was missing from winget’s community repository. Harper is there only as " code { "harper-ls" } ", the version for code editors." }

            h2 id="before-you-install" { "Before you install" }
            ul {
                li { strong { "WezTerm" } " has had no stable release since February 2024. Its nightly builds are newer." }
                li { strong { "Oculante" } " gets only bug fixes and small improvements while it is " a href="https://github.com/woelper/oculante" { "being rewritten" } "." }
                li { strong { "Sniffnet" } " also needs " a href="https://sniffnet.app/wiki/required-dependencies/" { "Npcap, installed in WinPcap-compatible mode" } "." }
                li { strong { "Gyroflow" } " and " strong { "Jan" } " are also in the Microsoft Store, linked from their official pages. Store apps don’t trigger the warning described below." }
                li { strong { "Sonora" } " says its Windows installer is signed through SignPath. The 0.55.2 installer we downloaded had no signature." }
            }

            h2 id="smartscreen" { "“Windows protected your PC”" }
            p {
                "Windows can show this warning when you open a downloaded app it doesn’t recognize. " a href=(SMARTSCREEN) { "Microsoft says" }
                " an unsigned app starts from zero with every new version, so small projects run into it often. A signed app can trigger a warning too while it is new, but Windows then shows the publisher’s name."
            }
            p {
                "The warning doesn’t mean the app is harmful, and a signature doesn’t prove it is safe. It tells you who signed the file and that nobody has changed it since. "
                "If you see the warning, check that you downloaded from the project’s own site or GitHub page before you choose " strong { "More info" } " and " strong { "Run anyway" } ". A work computer may not let you continue."
            }
            p { "To see a signature yourself, run this in PowerShell with your file’s name:" }
            pre { code { (SIGNATURE) } }

            h2 id="winget" { "Install with winget" }
            p { "winget comes with Windows 11 and current versions of Windows 10. Use the ID from the tables, and " code { "-e" } " so that only an exact match counts:" }
            pre { code { (INSTALL) } }
            p {
                "You can also " a href=(WINGET_DOCS) { "list several IDs in one command" } ". This one installs four popular command-line tools written in Rust: "
                (link("fd", "fd")) " finds files, " (link("bat", "bat")) " shows them with highlighting, " (link("zoxide", "zoxide")) " jumps between folders and " (link("starship", "Starship")) " customizes the prompt. zoxide and Starship each need a line in your shell’s settings afterwards."
            }
            pre { code { (TOOLS) } }
            p { "winget was up to date for 19 of the " (winget) " apps. Three were behind:" }
            ul {
                li { "Cap: 0.5.7 in winget, 0.7.1 on its site" }
                li { "Rio: 0.5.32 in winget, 0.6.0 on GitHub, released two days before we checked" }
                li { "Sonora: 0.55.0 in winget, 0.55.2 on GitHub" }
            }
            p {
                "RustDesk used to be in winget. Its versions " a href="https://github.com/microsoft/winget-pkgs/pull/352095" { "were removed in March 2026" }
                " after winget’s malware scan " a href="https://github.com/microsoft/winget-pkgs/issues/317218" { "kept blocking updates" }
                ". RustDesk’s developers say the antivirus maker behind the detection classes the app as “potentially unsafe”, a category for legitimate tools that can be misused. Download it from RustDesk’s own site or GitHub page."
            }

            h2 id="arm64" { "Windows on ARM" }
            p {
                "Pick the file with “arm64” or “aarch64” in its name if your PC has a Snapdragon or other ARM processor. "
                "For Gyroflow, Jan and Yaak, winget offers only the x64 version, so get the ARM64 file from the project’s release page."
            }

            h2 id="method" { "How we checked" }
            p {
                "These are apps with a window or tray icon from this directory, chosen for a mix of jobs rather than as a complete list. We left out projects under half Rust by GitHub’s count, such as Anki and AppFlowy, along with games, servers, and command-line tools."
            }
            p {
                "On " (CHECKED_LABEL) " we downloaded the newest stable x64 file for each app, looked for a signature in it, and confirmed that every signature matched its file. For apps that ship as a ZIP, we checked the program inside. "
                "For 18 of the winget entries, the listed SHA-256 matched the file we had downloaded from GitHub, and Warp’s matched the one on its site. winget IDs come from " a href=(WINGET_REPO) { "that day’s copy of the winget repository" } "."
            }
            p { "We did this on Linux, so we did not install or run the apps or the commands on Windows. We also didn’t scan the files for malware, and we checked the signature only on the x64 file." }

            script type="application/ld+json" { (PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
        }
    }
}
