use super::{external_icon, project_grid};
use crate::db::{CategoryCount, Project};
use maud::{Markup, html};

pub struct HomeData<'a> {
    pub path: &'a str,
    pub is_landing: bool,
    pub show_music_tasks: bool,
    pub developer_guide_site_url: Option<&'a str>,
    pub data_guide_site_url: Option<&'a str>,
    pub database_guide_site_url: Option<&'a str>,
    pub infrastructure_guide_site_url: Option<&'a str>,
    pub design_guide_site_url: Option<&'a str>,
    pub document_guide_site_url: Option<&'a str>,
    pub games_guide_site_url: Option<&'a str>,
    pub frameworks_guide_site_url: Option<&'a str>,
    pub websites_guide_site_url: Option<&'a str>,
    pub browse: &'a crate::directory::Browse,
    pub facets: &'a crate::directory::Facets,
    pub projects: &'a [Project],
    pub categories: &'a [CategoryCount],
    pub total: i64,
    pub newsletter: Option<&'a crate::config::NewsletterConfig>,
    pub query: Option<&'a str>,
    pub active_category: Option<&'a CategoryCount>,
}

/// Category names are short navigation labels. Headings, titles and descriptions
/// name the software instead, in the words people search for.
pub fn category_heading(slug: &str, name: &str) -> String {
    match slug {
        "communication" => "Chat and email apps written in Rust",
        "data-and-ai" => "Data and AI tools written in Rust",
        "databases-search" => "Databases and search engines written in Rust",
        "design" => "Design and image tools written in Rust",
        "developer-tools" => "Developer tools written in Rust",
        "frameworks" => "Rust web, desktop and game frameworks",
        "infrastructure" => "Networking and server tools written in Rust",
        "music-and-audio" => "Music players and audio tools written in Rust",
        "productivity" => "Productivity apps written in Rust",
        "runtimes" => "JavaScript, Wasm and async runtimes written in Rust",
        "security" => "Security tools and password managers written in Rust",
        "video" => "Video editors and tools written in Rust",
        // Games and Websites already read the way people search, as should new categories.
        _ => return format!("{name} built with Rust"),
    }
    .to_string()
}

pub fn home(d: HomeData<'_>) -> Markup {
    let heading = match (d.query, d.active_category) {
        (Some(q), _) => format!("Results for “{q}”"),
        (None, Some(c)) => category_heading(&c.slug, &c.name),
        (None, None) => "Everything built with Rust".to_string(),
    };
    let count = d.projects.len();
    let current_page = d.browse.page_number(count);
    let pages = count.div_ceil(crate::directory::PAGE_SIZE).max(1);
    let start = (current_page - 1) * crate::directory::PAGE_SIZE;
    let end = (start + crate::directory::PAGE_SIZE).min(count);
    html! {
        @if d.query.is_none() && d.active_category.is_none() {
            section class="hero" {
                span class="eyebrow" { "Itself built with Rust" }
                h1 { "Websites, apps and tools" br; "built with Rust" }
                p class="lede" {
                    "A curated directory of " strong { (d.total) } " real products shipping Rust in production. "
                    "Find who uses it, what they built, and which crates they built it with."
                }

            }
        }
        @if let Some(newsletter) = d.newsletter.filter(|_| d.query.is_none() && d.active_category.is_none()) {
            (newsletter_form(newsletter, None, ""))
        }
        section class="listing" id="projects" {
            div class="listing-head" {
                @if d.query.is_some() || d.active_category.is_some() {
                    h1 { (heading) }
                } @else {
                    h2 { (heading) }
                }
                @if !d.browse.is_default() {
                    a class="muted" href="/#projects" {
                        @if d.browse.page_url("/", 1) == "/#projects" { "Back to first page" } @else { "Clear filters" }
                    }
                }
            }
            @if d.query.is_none() && d.active_category.is_none() && d.browse.is_default() {
                nav class="pills category-links" aria-label="Browse projects by category" {
                    @for c in d.categories {
                        a class="pill" href={ "/categories/" (c.slug) } { (c.name) " (" (c.count) ")" }
                    }
                }
            }
            form class="browse" action="/#projects" method="get" role="search" aria-label="Filter projects" {
                div class="browse-primary" {
                    label class="browse-search" { "Search projects"
                        input type="search" name="q" value=(d.browse.q) maxlength="100" placeholder="Name, stack or description…";
                    }
                    label { "Category"
                        select name="category" {
                            option value="" { "All categories" }
                            @for c in d.categories {
                                option value=(c.slug) selected[d.browse.category == c.slug] { (c.name) " (" (c.count) ")" }
                            }
                            @if !d.browse.category.is_empty() && d.active_category.is_none() {
                                option value=(d.browse.category) selected { (d.browse.category) " (unavailable)" }
                            }
                        }
                    }
                    label { "Sort / discover"
                        select name="sort" {
                            option value="" selected[d.browse.sort.is_empty()] { @if d.is_landing { "Recently added" } @else { "Recommended" } }
                            @for (value, label) in [("newest", "Newest (ignore featured)"), ("recommended", "Recommended"), ("likes", "Most liked"), ("stars", "Most starred"), ("forks", "Most forked"), ("active", "Recently updated"), ("name", "Name A–Z"), ("gems", "Hidden gems · under 10k stars")] {
                                @if value != "recommended" || d.is_landing || d.browse.sort == value {
                                    option value=(value) selected[d.browse.sort == value] { (label) }
                                }
                            }
                        }
                    }
                }
                details class="browse-more" open[!d.browse.stack.is_empty() || !d.browse.license.is_empty() || !d.browse.source.is_empty() || !d.browse.stars.is_empty() || !d.browse.forks.is_empty() || !d.browse.activity.is_empty() || !d.browse.verified.is_empty()] {
                    summary { "Refine by stack, license, activity and more" }
                    div class="browse-secondary" {
                        (facet_select("stack", "Crate / stack", "Any stack", &d.facets.stacks, &d.browse.stack))
                        (facet_select("license", "License", "Any license", &d.facets.licenses, &d.browse.license))
                        label { "Repository"
                            select name="source" {
                                @for (value, label) in [("", "Any project"), ("available", "Repository linked"), ("unlisted", "No repository listed")] {
                                    option value=(value) selected[d.browse.source == value] { (label) }
                                }
                            }
                        }
                        label { "GitHub stars"
                            select name="stars" {
                                @for (value, label) in [("", "Any star count"), ("under-1000", "Under 1,000"), ("1000", "1,000 or more"), ("10000", "10,000 or more")] {
                                    option value=(value) selected[d.browse.stars == value] { (label) }
                                }
                            }
                        }
                        label { "GitHub forks"
                            select name="forks" {
                                @for (value, label) in [("", "Any fork count"), ("100", "100 or more"), ("1000", "1,000 or more")] {
                                    option value=(value) selected[d.browse.forks == value] { (label) }
                                }
                            }
                        }
                        label { "Latest commit"
                            select name="activity" {
                                @for (value, label) in [("", "Any time"), ("30", "In the last 30 days"), ("180", "In the last 6 months"), ("365", "In the last year")] {
                                    option value=(value) selected[d.browse.activity == value] { (label) }
                                }
                            }
                        }
                    }
                    label class="browse-check" {
                        input type="checkbox" name="verified" value="1" checked[d.browse.verified == "1"];
                        "Verified Rust projects only"
                    }
                }
                div class="browse-actions" {
                    button class="btn btn-primary" type="submit" { "Apply filters" }
                    span class="small muted" { "Bookmark or share the URL to save this view." }
                }
            }
            p class="browse-results" role="status" {
                @if count > 0 {
                    "Showing " strong { (start + 1) "–" (end) } " of " strong { (count) } " projects"
                } @else {
                    strong { "0" } " matching projects"
                }
                @if count as i64 != d.total { " · " (d.total) " in the directory" }
                @if d.browse.sort == "gems" {
                    " · Known star counts below 10,000, smallest first."
                } @else if d.is_landing && d.browse.sort.is_empty() {
                    " · Featured first, then recently added."
                } @else if d.browse.sort.is_empty() || d.browse.sort == "recommended" {
                    " · Featured first, then most starred."
                } @else if d.browse.sort == "newest" {
                    " · Newest directory additions first."
                } @else if d.browse.sort == "active" {
                    " · Latest commit first."
                } @else if d.browse.sort == "forks" {
                    " · Most forked first."
                }
            }
            @if !d.projects.is_empty() && (!d.browse.stars.is_empty() || !d.browse.forks.is_empty() || !d.browse.activity.is_empty()
                || matches!(d.browse.sort.as_str(), "stars" | "gems" | "forks" | "active")) {
                p class="small muted browse-note" { "Stars, forks and latest commit are read from GitHub about once a day. Projects without a known value are left out of these filters and sort last." }
            }
            @if d.projects.is_empty() && !d.browse.is_default() {
                p class="browse-empty" {
                    "No projects match this combination. "
                    @if let Some(category) = d.active_category.filter(|c| c.count > 0) {
                        a href={ "/categories/" (category.slug) "#projects" }
                            data-ph-capture-attribute-bwr-action="category_recovery"
                            data-ph-capture-attribute-bwr-schema="1" { "Browse all " (category.name) " projects" }
                        " or "
                    } @else {
                        "Try removing a filter or "
                    }
                    a href="/#projects" { "reset all filters" } "."
                }
            }
            (project_grid(&d.projects[start..end]))
            @if pages > 1 {
                nav class="pagination" aria-label="Project pages" {
                    p class="small muted" { "Page " (current_page) " of " (pages) }
                    div class="pagination-controls" {
                        @if current_page > 1 {
                            a class="btn pagination-step" rel="prev" href=(d.browse.page_url(d.path, current_page - 1)) { "← Previous" }
                        } @else { span class="btn pagination-step" aria-disabled="true" { "← Previous" } }
                        @for number in 1..=pages {
                            @if number == 1 || number == pages || number.abs_diff(current_page) <= 1 {
                                @if number == current_page {
                                    span class="btn pagination-number current" aria-current="page" { (number) }
                                } @else {
                                    a class="btn pagination-number" href=(d.browse.page_url(d.path, number)) aria-label=(format!("Page {number}")) { (number) }
                                }
                            } @else if number == 2 || number == pages - 1 {
                                span class="pagination-gap" aria-hidden="true" { "…" }
                            }
                        }
                        @if current_page < pages {
                            a class="btn pagination-step" rel="next" href=(d.browse.page_url(d.path, current_page + 1)) { "Next →" }
                        } @else { span class="btn pagination-step" aria-disabled="true" { "Next →" } }
                    }
                }
            }
        }
        // Category guides sit below the catalog so visitors see projects first.
        @if d.websites_guide_site_url.is_some() || d.show_music_tasks || d.developer_guide_site_url.is_some() || d.data_guide_site_url.is_some()
            || d.database_guide_site_url.is_some() || d.infrastructure_guide_site_url.is_some()
            || d.design_guide_site_url.is_some() || d.document_guide_site_url.is_some()
            || d.games_guide_site_url.is_some() || d.frameworks_guide_site_url.is_some()
        {
            section class="category-guides" aria-labelledby="category-guides-title" {
                h2 id="category-guides-title" { "Guides and task notes" }
                @if let Some(site_url) = d.websites_guide_site_url {
                    (super::websites_guide::examples(site_url, d.projects))
                }
                @if d.show_music_tasks {
                    @for (slug, label) in [
                        ("octasine", "Design an FM instrument sound with OctaSine"),
                        ("neothesia", "Practice a MIDI piano part with Neothesia"),
                        ("fretboard", "Find a guitar chord fingering with Fretboard"),
                    ] {
                        @if d.projects.iter().any(|project| project.slug == slug) {
                            p class="guide-note" {
                                a href={ "/projects/" (slug) } data-ph-capture-attribute-bwr-action="project_open"
                                    data-ph-capture-attribute-bwr-project=(slug)
                                    data-ph-capture-attribute-bwr-surface="music_tasks" data-ph-capture-attribute-bwr-schema="1" { (label) }
                            }
                        }
                    }
                }
                @if let Some(site_url) = d.developer_guide_site_url {
                    (super::developer_guide::intro())
                    (super::developer_guide::javascript_workflows(site_url, d.projects))
                    (super::git_guide::workflows(site_url, d.projects))
                    (super::git_guide::syntax_review(site_url, d.projects))
                    (super::developer_guide::http_workflows(site_url, d.projects))
                }
                @if let Some(site_url) = d.data_guide_site_url {
                    (data_workflow_links(site_url))
                    (super::csv_discovery::workflows(d.projects))
                }
                @if let Some(site_url) = d.database_guide_site_url {
                    (database_workflow_links(site_url))
                }
                @if let Some(site_url) = d.infrastructure_guide_site_url {
                    (network_workflow_links(site_url, d.projects))
                    @if d.projects.iter().any(|project| project.slug == "bottom") {
                        p id="process-filter-discovery" class="guide-note" {
                            "Looking at local processes rather than a remote host? "
                            a href="/projects/bottom#bottom-process-filter"
                                data-ph-capture-attribute-bwr-action="project_open"
                                data-ph-capture-attribute-bwr-project="bottom"
                                data-ph-capture-attribute-bwr-surface="infrastructure_process_filter"
                                data-ph-capture-attribute-bwr-schema="1" {
                                "Try bottom’s process filter with two same-name jobs →"
                            }
                        }
                    }
                    (file_sharing_workflow_links(site_url, d.projects))
                    p id="self-hosted-discovery" class="guide-note" {
                        "Hosting one of these yourself? "
                        a href="/guides/self-hosted-rust-apps" { "See measured memory and setup needs for 12 Rust servers →" }
                    }
                }
                @if let Some(site_url) = d.design_guide_site_url {
                    (super::design_guide::handoffs(site_url, d.projects))
                }
                @if let Some(site_url) = d.games_guide_site_url {
                    (super::games_guide::rust_share(site_url, d.projects))
                }
                @if let Some(site_url) = d.frameworks_guide_site_url {
                    (super::frameworks_guide::chooser(site_url, d.projects))
                }
                @if let Some(site_url) = d.document_guide_site_url {
                    (super::document_guide::workflows(site_url, d.projects))
                    (super::presentation_guide::workflows(site_url, d.projects))
                    (super::rustpad_context::discovery(d.projects))
                    (super::disk_guide::workflows(site_url, d.projects))
                    (super::niri_context::discovery(d.projects))
                    (super::pueue_guide::discovery(site_url, d.projects))
                }
            }
        }
        @if let Some(site_url) = d.developer_guide_site_url {
            (super::developer_guide::body(site_url))
        }
        // Category pages: the list comes first, the signup sits below it.
        @if let Some(newsletter) = d.newsletter.filter(|_| d.query.is_none() && d.active_category.is_some()) {
            (newsletter_form(newsletter, None, ""))
        }
        @if d.query.is_none() && d.active_category.is_none() && d.browse.is_default() {
            (super::popular_apps::section(d.projects))
            section class="task-guide prose" aria-labelledby="self-hosted-home-title" {
                h2 id="self-hosted-home-title" { "Which Rust apps can you host yourself?" }
                p { a href="/guides/self-hosted-rust-apps" { "Compare 12 self-hosted servers by job, setup and measured memory →" } }
            }
            section class="task-guide prose" aria-labelledby="ripgrep-home-title" {
                h2 id="ripgrep-home-title" { "Why did ripgrep miss a file?" }
                p { a href="/guides/ripgrep-hidden-ignored-files" { "Check which paths ripgrep searches before changing your pattern →" } }
            }
            section class="task-guide prose" aria-labelledby="pueue-home-title" {
                h2 id="pueue-home-title" { "A finished task is not always a successful task" }
                p { a href="/guides/pueue-task-queue" { "Evaluate Pueue with a disposable queue and file-output checks →" } }
            }
            section class="task-guide prose" aria-labelledby="file-server-home-title" {
                h2 id="file-server-home-title" { "Who can write to your file share?" }
                p {
                    "Choosing a Rust file server? "
                    a href="/guides/dufs-vs-miniserve" { "Compare Dufs and miniserve by account rules, browser uploads and WebDAV writes →" }
                }
            }
            section class="task-guide prose" aria-labelledby="polars-csv-guide-title" {
                h2 id="polars-csv-guide-title" { "A numeric-looking ID is still an identifier" }
                p {
                    "Trying Polars for a CSV workflow? "
                    a href="/guides/polars-csv-schema-inference" { "Preserve leading-zero IDs and late mixed values with a disposable exercise →" }
                }
            }
            section class="task-guide prose" aria-labelledby="restore-guide-title" {
                h2 id="restore-guide-title" { "A backup is only useful if you can restore it" }
                p {
                    "Trying a Rust-powered backup tool? "
                    a href="/guides/rustic-backup-restore" { "Verify restored files with a disposable rustic backup exercise →" }
                }
                p {
                    "Self-hosting Vaultwarden? "
                    a href="/guides/vaultwarden-backup-restore" { "Back up its SQLite database, attachments and keys, then check the restore →" }
                }
            }
        }

    }
}

fn file_sharing_workflow_links(site_url: &str, projects: &[Project]) -> Markup {
    let choices = [
        (
            "miniserve",
            "Share a folder through the browser →",
            "Start with miniserve for an ad-hoc HTTP share. It also supports authentication and optional browser uploads. Its WebDAV option is read-only: browsing a mounted share does not mean the client can write to it.",
        ),
        (
            "dufs",
            "Evaluate writable WebDAV and account scopes →",
            "Start with Dufs when a WebDAV client needs to write files or accounts need different path permissions. An account’s read-write rule still cannot enable uploads unless the server’s global upload permission allows them.",
        ),
    ];
    let available: Vec<_> =
        choices.into_iter().filter(|(slug, _, _)| projects.iter().any(|p| p.slug == *slug)).collect();
    if available.is_empty() {
        return html! {};
    }
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebPageElement",
        "@id": format!("{site_url}/categories/infrastructure#file-sharing-workflows"),
        "name": "Choose a Rust file server by how people will use the share",
        "dateModified": "2026-10-19",
        "isPartOf": { "@type": "CollectionPage", "@id": format!("{site_url}/categories/infrastructure") }
    });
    html! {
        section id="file-sharing-workflows" aria-labelledby="file-sharing-workflows-title" {
            h2 id="file-sharing-workflows-title" { "Choose a Rust file server by how people will use the share" }
            p class="guide-intro" {
                "For a temporary browser-based file share, evaluate miniserve. For writable WebDAV or account rules scoped to different paths, evaluate Dufs. "
                "Both support authentication and optional browser uploads. Check the access method before choosing: miniserve’s WebDAV support is read-only, "
                "while Dufs write access also depends on enabled server operations."
            }
            nav class="workflow-guides" aria-label="File servers by sharing task" {
                @for (slug, title, detail) in available {
                    a href={ "/projects/" (slug) } {
                        strong { (title) }
                        span { (detail) }
                    }
                }
            }
            details {
                summary { "Try the access policy with a disposable folder" }
                ol {
                    li { "Use non-sensitive sample files in a dedicated folder. Bind the first trial to loopback; a local test does not verify remote access or TLS." }
                    li { "Choose browser downloads, browser uploads or a WebDAV client. Test that exact path; a browser upload does not prove WebDAV writes work." }
                    li { "If authentication is required, confirm an unauthenticated request is denied and the intended account can download the sample." }
                    li { "Attempt an upload with each intended read-only and write-enabled account. Confirm denied writes leave the folder unchanged; enable only the operations you need." }
                    li { "Stop the server, confirm the share is unreachable, and review uploaded files before keeping them. Check TLS, network exposure and client compatibility separately before sharing remotely." }
                }
            }
            p class="guide-note" {
                "These are file-serving tools, not a tested replacement for your backup or synchronization workflow. "
                "Check the official " a href="https://github.com/svenstaro/miniserve#usage" { "miniserve usage and options" }
                " and " a href="https://github.com/sigoden/dufs#access-control" { "Dufs access-control rules" } " for your installed version."
            }
            p { a href="/guides/dufs-vs-miniserve" { "Compare Dufs vs miniserve with a reproducible account-and-path exercise →" } }
            p class="small muted" { "Sources checked " time datetime="2026-10-19" { "October 19, 2026" } "." }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}

fn network_workflow_links(site_url: &str, projects: &[Project]) -> Markup {
    let choices = [
        (
            "gping",
            "Compare host latency →",
            "gping graphs ping times for multiple hosts in the terminal. Start here to compare how latency changes over time.",
        ),
        (
            "trippy",
            "Inspect the route to a destination →",
            "Trippy combines traceroute and ping to inspect individual network hops. Check its platform-specific privilege requirements before running it.",
        ),
        (
            "sniffnet",
            "See what traffic your computer exchanges →",
            "Sniffnet is a graphical traffic monitor with connection inspection and PCAP import/export. Check capture dependencies and permissions for your operating system.",
        ),
        (
            "pingora",
            "Build a custom proxy service →",
            "Pingora is a Rust framework for programmable network services and HTTP proxies. It is a development building block, not a ready-to-run latency diagnostic.",
        ),
    ];
    // Catalog writes can unpublish a project. Never keep a dead recommendation in the cached hub.
    let available: Vec<_> =
        choices.into_iter().filter(|(slug, _, _)| projects.iter().any(|p| p.slug == *slug)).collect();
    if available.is_empty() {
        return html! {};
    }
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": category_heading("infrastructure", "Infrastructure"),
        "url": format!("{site_url}/categories/infrastructure"),
        "hasPart": {
            "@type": "WebPageElement",
            "name": "Choose a network tool by the question you need to answer",
            "dateModified": "2026-10-18",
            "url": format!("{site_url}/categories/infrastructure#network-workflows")
        }
    });
    html! {
        section id="network-workflows" aria-labelledby="network-workflows-title" {
            h2 id="network-workflows-title" { "Choose a network tool by the question you need to answer" }
            p class="guide-intro" {
                "Rust network tools serve different jobs: gping graphs host latency, Trippy inspects network routes, "
                "Sniffnet shows traffic on your computer, and Pingora helps developers build proxy services. "
                "Choose the question first; a ping graph, a packet capture and a proxy framework are not interchangeable tests of application health."
            }
            nav class="workflow-guides" aria-label="Network tools by task" {
                @for (slug, title, detail) in available {
                    a href={ "/projects/" (slug) } {
                        strong { (title) }
                        span { (detail) }
                    }
                }
            }
            p class="guide-note" {
                "For a diagnostic trial, pick a destination or interface you own or are authorized to inspect, "
                "write down the symptom and collect a short baseline before changing anything. "
                "Keep captures private and review them before sharing. A diagnostic observation is a starting point, not proof of the cause. "
                "For Pingora, start with the official development guide instead."
            }
            p class="guide-note" {
                "Check the official " a href="https://github.com/orf/gping" { "gping usage" } ", "
                a href="https://trippy.rs/" { "Trippy documentation" } ", "
                a href="https://github.com/GyulyVGC/sniffnet" { "Sniffnet setup" } " and "
                a href="https://github.com/cloudflare/pingora" { "Pingora framework guide" } " before choosing a tool."
            }
            p class="small muted" { "Sources checked " time datetime="2026-10-18" { "October 18, 2026" } "." }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}

fn database_workflow_links(site_url: &str) -> Markup {
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": category_heading("databases-search", "Databases & Search"),
        "url": format!("{site_url}/categories/databases-search"),
        "hasPart": {
            "@type": "WebPageElement",
            "name": "Search existing content or model application data?",
            "dateModified": "2026-10-17",
            "url": format!("{site_url}/categories/databases-search#database-workflows")
        }
    });
    html! {
        section id="database-workflows" aria-labelledby="database-workflows-title" {
            h2 id="database-workflows-title" { "Search existing content or model application data?" }
            p class="guide-intro" {
                "Start with the job, not the implementation language. Meilisearch indexes content for search interfaces; "
                "SurrealDB stores and queries application data across several models. Both support full-text search, so the distinction is not search versus no search."
            }
            nav class="workflow-guides" aria-label="Database and search projects" {
                a href="/projects/meilisearch" {
                    strong { "Add search to content you already have →" }
                    span { "Explore Meilisearch for typo-tolerant search, filtering and faceted navigation over indexed documents." }
                }
                a href="/projects/surrealdb" {
                    strong { "Store records and query their relationships →" }
                    span { "Explore SurrealDB for document and graph data, with integrated full-text search in the same database." }
                }
            }
            p class="guide-note" {
                "Before adopting a tool, try a disposable copy of representative data: check missing and updated records, "
                "access restrictions and the queries your app needs. For a separate search index, also plan how source changes and deletions reach it. "
                "These are evaluation checks, not benchmark results."
            }
            p class="guide-note" {
                "Read the " a href="https://www.meilisearch.com/docs/getting_started/overview" { "Meilisearch search overview" }
                " and " a href="https://surrealdb.com/docs/learn/data-models/full-text-search/overview" { "SurrealDB full-text search model" }
                ". Check edition-specific licenses and supported deployment options before committing to either."
            }
            p class="small muted" { "Sources checked " time datetime="2026-10-17" { "October 17, 2026" } "." }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}

fn data_workflow_links(site_url: &str) -> Markup {
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": category_heading("data-and-ai", "Data & AI"),
        "url": format!("{site_url}/categories/data-and-ai"),
        "hasPart": {
            "@type": "WebPageElement",
            "name": "Choose a data workflow",
            "dateModified": "2026-10-27T12:06:00Z",
            "url": format!("{site_url}/categories/data-and-ai#data-workflows")
        }
    });
    html! {
        section id="data-workflows" aria-labelledby="data-workflows-title" {
            h2 id="data-workflows-title" { "Choose a data workflow" }
            p class="guide-intro" {
                "Start with where you want to work: a shell pipeline or a DataFrame program. "
                "qsv and Polars overlap—qsv’s optional SQL commands use Polars—so this is a workflow choice, not a ranking of competing engines."
            }
            nav class="workflow-guides" aria-label="Data workflow projects" {
                a href="/projects/qsv" {
                    strong { "Clean tabular files in the terminal →" }
                    span { "Explore qsv for selecting columns, filtering rows, joining files and checking data in command-line pipelines." }
                }
                a href="/projects/polars" {
                    strong { "Build a DataFrame workflow →" }
                    span { "Explore Polars for expressions, transformations and lazy queries in Python or Rust code." }
                }
            }
            p class="guide-note" {
                "Check the " a href="https://github.com/dathere/qsv#installation" { "qsv build’s available commands" }
                " before choosing it: features vary by build. For Polars, start with the "
                a href="https://docs.pola.rs/user-guide/getting-started/" { "official DataFrame guide" }
                ". Try a copy of one representative file and check types, missing values and output rows before changing a working pipeline."
            }
            p class="guide-jump" {
                a href="/guides/rust-python-tools" { "Working in Python? See where Polars fits alongside uv and Ruff →" }
                " · " a href="/guides/qsv-csv-validation" { "Validate a CSV before import with six qsv validation cases →" }
            }
            p class="small muted" { "Sources checked " time datetime="2026-10-16" { "October 16, 2026" } "." }
        }
        script type="application/ld+json" { (maud::PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
    }
}

fn facet_select(name: &str, label: &str, all: &str, values: &[String], selected: &str) -> Markup {
    html! {
        label { (label)
            select name=(name) {
                option value="" { (all) }
                @for value in values {
                    option value=(value) selected[value.eq_ignore_ascii_case(selected)] { (value) }
                }
                @if !selected.is_empty() && !values.iter().any(|v| v.eq_ignore_ascii_case(selected)) {
                    option value=(selected) selected { (selected) " (unavailable)" }
                }
            }
        }
    }
}

pub fn categories(cats: &[CategoryCount]) -> Markup {
    html! {
        section class="page" {
            h1 { "Categories" }
            p class="lede" { "Browse Rust-built projects by what they do." }
            div class="grid" {
                @for c in cats {
                    a class="card card-compact" href={ "/categories/" (c.slug) } {
                        h3 { (c.name) }
                        p class="muted" { (c.count) " project" @if c.count != 1 { "s" } }
                    }
                }
            }
        }
    }
}

pub fn submit_form(error: Option<&str>, form: &crate::routes::api::SubmitForm, payments_enabled: bool) -> Markup {
    html! {
        section class="page narrow" {
            h1 { "Submit a site built with Rust" }
            p class="lede" {
                "Know a website, app or tool that runs on Rust? Send us the URL. "
                "Every submission is reviewed before it is listed."
            }
            @if let Some(e) = error { p class="alert" { (e) } }
            form class="form" method="post" action="/submit" {
                label { "Website URL" span class="req" { "*" }
                    input type="url" name="url" required placeholder="https://example.com" value=(form.url);
                }
                label { "GitHub repository URL (optional)"
                    input type="url" name="repo_url" placeholder="https://github.com/owner/project" value=(form.repo_url);
                }
                label { "Project Twitter/X URL (optional)"
                    input type="url" name="twitter_url" placeholder="https://x.com/project" value=(form.twitter_url);
                }
                label { "Your email" span class="req" { "*" } span class="muted" { " We’ll let you know when your project is listed." }
                    input type="email" name="email" required maxlength="254" autocomplete="email" value=(form.email) placeholder="you@example.com";
                }
                label { "Anything we should know? " span class="muted" { "(optional)" }
                    textarea name="note" rows="4" placeholder="How do you know it is built with Rust? Which parts? Any links to blog posts or repos help."{ (form.note) }
                }
                @if payments_enabled {
                    label {
                        span { input type="checkbox" name="feature" value="yes" checked[form.feature.is_some()]; " Feature this project — $299 USD" }
                        span class="muted small" { "Pay once with Stripe for 7 days of highlighted placement and one newsletter feature. Placement starts once approved and paid. Rejected submissions are refunded." }
                    }
                }
                // Honeypot: real users never see or fill this.
                div class="hp" aria-hidden="true" { input type="text" name="website" tabindex="-1" autocomplete="off"; }
                button class="btn btn-primary" type="submit" { "Submit for review" }
            }
        }
    }
}

pub fn submit_thanks() -> Markup {
    html! {
        section class="page narrow" {
            h1 { "Thanks, we got it." }
            p class="lede" { "We review every submission by hand. If it checks out, it will show up in the directory." }
            a class="btn" href="/" { "Back to the directory" }
        }
    }
}

pub fn feature_success(project: Option<&Project>) -> Markup {
    html! {
        section class="page narrow" {
            h1 { "You're featured. Thank you!" }
            @if let Some(p) = project {
                p class="lede" { a href={ "/projects/" (p.slug) } { (p.name) } " is now featured. It can take a few seconds for the badge to appear." }
            } @else {
                p class="lede" { "Your payment went through. Your project will show as featured within a few seconds." }
            }
            a class="btn" href="/" { "See the homepage" }
        }
    }
}

pub fn feature_cancel() -> Markup {
    html! {
        section class="page narrow" {
            h1 { "No charge was made." }
            p class="lede" { "You can come back any time." }
            a class="btn" href="/" { "Browse projects" }
        }
    }
}

pub fn not_found() -> Markup {
    html! {
        section class="page narrow" {
            h1 { "Not found" }
            p class="lede" { "That page does not exist. The directory does, though." }
            a class="btn" href="/" { "Go home" (external_icon()) }
        }
    }
}

/// Loads Turnstile only once a visitor touches the form, so cached pages stay script-free
/// until then. A submit before the token arrives waits for it and then resubmits.
const TURNSTILE_LOADER: &str = r#"(function(f){var b=f.querySelector('.cf-turnstile'),k=b.getAttribute('data-sitekey'),loaded=0,ok=0,wait=0;
function load(){if(loaded)return;loaded=1;window.bwrTurnstile=function(){turnstile.render(b,{sitekey:k,action:'newsletter',appearance:'interaction-only',size:'flexible',callback:function(){ok=1;if(wait){wait=0;f.requestSubmit?f.requestSubmit():f.submit()}},'expired-callback':function(){ok=0},'error-callback':function(){ok=0}})};
var s=document.createElement('script');s.src='https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit&onload=bwrTurnstile';s.async=true;document.head.appendChild(s)}
f.addEventListener('focusin',load);f.addEventListener('pointerover',load);
f.addEventListener('submit',function(e){if(!ok){e.preventDefault();wait=1;load()}})})(document.currentScript.parentNode)"#;

pub fn newsletter_form(cfg: &crate::config::NewsletterConfig, error: Option<&str>, email: &str) -> Markup {
    html! {
        section class="newsletter" aria-labelledby="newsletter-title" {
            div {
                h2 id="newsletter-title" { "Weekly Rust news and projects" }
                p { "New projects, useful crates, and news from the Rust community. One email a week." }
            }
            form method="post" action="/newsletter" class="newsletter-form" {
                @if let Some(error) = error { p class="alert" role="alert" { (error) } }
                label for="newsletter-email" { "Email address" }
                div class="newsletter-fields" {
                    input id="newsletter-email" name="email" type="email" required maxlength="254" autocomplete="email" placeholder="you@example.com" value=(email);
                    button class="btn btn-primary" type="submit" { "Subscribe" }
                }
                div class="hp" aria-hidden="true" { input type="text" name="website" tabindex="-1" autocomplete="off"; }
                @if let Some(turnstile) = &cfg.turnstile {
                    div class="cf-turnstile" data-sitekey=(turnstile.site_key) {}
                    noscript { p class="small" { "Signup needs JavaScript for a quick bot check." } }
                    script { (maud::PreEscaped(TURNSTILE_LOADER)) }
                }
                p class="small" { "Confirm by email to join. Unsubscribe anytime." }
            }
        }
    }
}
