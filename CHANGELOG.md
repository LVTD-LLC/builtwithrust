# Changelog

## 2027-01-02

- Require a contact email for new project submissions and clarify how it is used.

## 2027-01-01 — Copyright year

- Show the current year automatically in the directory footer.

## 2027-01-01

- Add a guide comparing Rust frontend frameworks: one small task list web app built with Leptos, Dioxus, Yew and Sycamore, with React for reference. It compares download size, load time on a slow connection, update speed with 1,000 and 5,000 rows, server rendering, licenses and release activity, and shows settings that make the download smaller. The source is in `assets/examples/frontend-frameworks-v1`. Linked from the guides list, the Frameworks category and the Leptos and Dioxus listings.

## 2026-12-31

- Add a guide comparing Rust GUI frameworks: one small task list app built with Tauri, Dioxus, egui, Iced, Slint and GPUI, with program size, memory, startup time, behaviour with 5,000 rows, what each app tells a screen reader, platforms, licenses, and which projects in this directory use each one. The source of all six apps is in `assets/examples/gui-frameworks-v1`. Linked from the guides list, the Frameworks category and the Tauri, Dioxus and egui listings.

## 2026-12-30

- Add a page in Spanish, `/es/aplicaciones-hechas-en-rust`: 38 apps written mostly in Rust that have a Spanish interface, by job, with the share of each app's text that is translated in its newest release, where it runs and which six start in English. We counted the translation files on December 30, 2026. It also names well-known apps with no Spanish yet and says how much of Discord and Spotify is Rust. Linked from the homepage's popular apps section, the guides list and the Windows guide.
- Pages under `/es/` declare Spanish as their language, with the shared header and footer marked as English.
- Give the "What it does" column in the Windows guide's tables more room.

## 2026-12-29

- Add a tested guide to the LRCLIB listing: three ways to get lyrics, an API request that saves an `.lrc` file, what sending the song length and album name does to the result (20 songs looked up three ways), fixes for "Failed to find specified track", and what self-hosting takes. New title and description. The Sonora, Kopuz and Musicat listings now say they can get lyrics from LRCLIB.
- Add a guide to apps rewritten in Rust: ten well-known ones, including Discord, the Xbox app for PC and Bun, with whether the Rust version is out, plus 32 open-source projects from this directory with their old language and first Rust version, found by reading early code in 387 repositories. It also covers what to check before upgrading, before and after measurements for asciinema, Viddy and TexLab, and an app that left Rust. Linked from the guides list, the homepage's popular apps section and the listings it names.
- Links inside bullet lists in guides now have the same colour and underline as other links. They looked like plain text.

## 2026-12-28

- Add a guide to Rust apps for Windows: 30 desktop apps by job, with who signed each installer, its winget ID and whether there is an ARM64 version, all checked against the release files on December 28, 2026. It also covers the "Windows protected your PC" warning, winget packages that lag behind, and why RustDesk is no longer in winget. Linked from the guides list, the homepage's popular apps section and the 30 listings.
- Tables on phones no longer break words in the middle: columns keep their longest word whole and the table scrolls sideways when it needs more room. Commands in the RustScan table stay on one line.

## 2026-12-27

- Add a tested guide to the RustScan listing: starter commands that work on both 2.4.1 (still packaged by Kali) and today's 4.0.1, commands that need a newer version, why Nmap can say "Host seems down" after RustScan has found an open port, and scan times for both versions next to Nmap 7.95. New title and description.

## 2026-12-26

- Rewrite the headings of 12 category pages to name the software people search for: "Communication built with Rust" is now "Chat and email apps written in Rust". Games and Websites keep theirs. The same wording replaces the bare category name in page titles, descriptions and structured data; Games, Frameworks and Websites keep their own titles and descriptions. Navigation labels and URLs are unchanged.

- Add a tested guide to the Zola listing: a four-file starter blog on Zola 0.23.6, what to change when an older tutorial stops the build (removed highlighting and feed settings, shortcodes, macros, loops, and `{{ }}` inside code blocks), and which themes still work. We built the demo of every theme in Zola's repository that has a config file: 63 of 151 worked. New title and description.

## 2026-12-25

- Answer "is Spotify written in Rust?" on the spotify_player listing: what Spotify has published about its own apps, which Spotify clients are written in Rust and where you control each one (terminal, desktop window, or the Spotify app on your phone), and why spotify_player can hit "429 Too Many Requests" on its shared Client ID. The playback notes now match v0.26.0. New title and description; the ncspot, Psst, Spotifyd and Sonora listings link to the comparison.
- Make links visible in the guide sections of project listings. In 19 listings (Discord, Tauri, Zed, rustup, Jujutsu and others) they looked like plain text; they now have the accent colour and underline used elsewhere. Links straight to a heading in these sections no longer land under the sticky header.

## 2026-12-24

- Answer "which part of these websites is Rust?" on the Websites category: a section below the project list sorts the 12 listed sites by how they use Rust (server-rendered pages, a Rust server behind a JavaScript interface, pages built ahead of time, WebAssembly in the browser), with what each one is built with and its current Rust share, checked against source code on December 24, 2026. It replaces the two short examples there and points to the web framework comparison. New title and description for the Websites category's first page.
- Turn /llms.txt into instructions for AI agents: how to search the directory by URL with every filter and its accepted values, what a project page contains, how to answer "is X written in Rust?", how featured placements affect order, how to query jobs and which feeds to follow. It no longer lists categories and guides as links.
- Link to /llms.txt from the footer of every page, next to Privacy and Terms.

## 2026-12-23

- Show Liked only after the first like and give saved projects a compact, sortable list.
- Add anonymous project likes, a browser-local Liked list and Most liked sorting.
- Add Krokiet to the homepage's popular Rust apps: its repository went from 45% to 56% Rust today. An app whose repository falls under half Rust now moves to the "less than half" line instead of leaving the section.
- List popular apps written in Rust on the homepage, below the newest projects: 20 editors, terminals, design, video and desktop apps with the systems each one runs on (checked December 23, 2026), the current GitHub stars and Rust's share of the repository. An app drops out when its repository falls under half Rust. Popular apps with less Rust (AppFlowy, Krokiet, DBX, Anki) and closed-source products (Discord, Figma, 1Password) are named separately.

## 2026-12-22

- Redesigned project pages with a repository Rust meter, linked reading list, and responsive project details.
- Answer "is it written in Rust?" on project pages with the listed repository's own numbers: Rust's share of the code and the next largest languages, read from GitHub by the existing daily sync, plus a "Rust code" row in the facts panel. Repositories that are under half Rust get the share with a note that the count covers the whole repository, and release-only repositories show nothing. The repository link is underlined like other in-text links.
- Refresh stars, forks and the latest default-branch commit from GitHub inside the app: a background task works through every listing with a GitHub repository about once a day and follows GitHub's rate-limit headers (`GITHUB_API_TOKEN` is optional and raises the limit; `GITHUB_SYNC=off` disables it). Cards and project pages show forks and the last commit date. `POST /api/admin/github/sync` refreshes one listing now or requeues all of them, and `/api/admin/stats` reports sync progress. An editor re-posting a listing no longer overwrites a synced star count.
- Sort the directory by "Most forked" or "Recently updated" and filter by fork count or by latest commit (last 30 days, 6 months, year).
- Restyle every select menu (directory filters, jobs filters): consistent closed state with a matching focus ring, and a styled option list in browsers that support customizable selects, with the native list elsewhere. No JavaScript.
- Fix the dark-mode theme toggle, whose sun icon rendered as a bare circle.
- Add a Terms page at `/terms` (using the site, submitting a project, paid featured placement and refunds, content and names, no warranty), linked from the footer next to Privacy.
- Add `/llms.txt`: a plain-text map of the site for AI assistants with the current categories and project counts, guides, jobs, feeds and policy pages.
- Publish a guide to self-hosted Rust apps: 12 servers (Vaultwarden, RustiCal, Atuin, Dufs, Garage, wastebin, Rustypaste, Rustpad, Kanidm, Tuwunel, Meilisearch, SQLPage) with memory measured idle and after a scripted task, what each needs before you install it, why Vaultwarden's Alpine image kept about twice the memory of the default Debian image in our test, and where slow writes caused errors. Linked from the guides list, the homepage, the Infrastructure category and the 12 listings.

## 2026-12-21

- Answer "which Rust framework should I use" on the Frameworks category: a section below the project list sorts the ten listed frameworks by what you build (web apps and backends, apps where you write SQL or TypeScript on a Rust server, desktop and mobile apps, games), with what you write in each, what it is built on and its latest release, checked on December 21, 2026. It also points to Axum, Actix Web and Rocket, which several listings are built on. New title and description for the Frameworks category's first page.
- Publish structured JobPosting addresses for verified physical locations, including multiple offices. Keep ambiguous listings visible without emitting an incomplete JobPosting.

## 2026-12-20

- Answer "games made with Rust" on the Games category: a section below the project list sorts the listed games into original Rust games, classic games rebuilt in Rust (and which need your own game files), emulators, and tools for players, with each repository's language share and latest release checked on December 20, 2026. It also explains that Facepunch's Rust is a Unity game moving to a .NET engine, not a Rust-language game. New title and description for the Games category's first page.
- Add A/B Street and Citybound to the Games category's "written in Rust" list, so it covers all 26 listed games.

## 2026-12-19

- Answer "Starship vs Oh My Zsh" on the Starship listing: Starship draws only the prompt while Oh My Zsh is a Zsh framework (Oh My Posh is the like-for-like alternative), a tested `.zshrc` that keeps Oh My Zsh's plugins with a Starship prompt (and the order that gives a mixed prompt), measured shell startup and per-prompt cost, and why big folders make prompts slow without a `scan_timeout` warning. Checked on Starship 1.28.1. New title and description.

## 2026-12-18

- Add a tested section to the Jujutsu listing: what changes when you use jj on an existing Git repository (no staging area, bookmarks, recorded conflicts, undo), install and identity setup (jj ignores Git's user.name/email and refuses to push commits with an empty author), `jj git init` in an existing clone and tracking `main@origin`, a full edit-to-push example, and four Git habits that trip people up (bookmarks don't follow new commits, rebases finish with conflicts, `jj undo` doesn't unpush, a bookmark moved on the remote). Checked on jj 0.48.0. New title and description.
- Keep the Jujutsu listing's command examples inside the page on phones: they now scroll sideways in their own box instead of widening the page.

## 2026-12-17

- Answer "Is Discord written in Rust?" on the Discord listing: Discord Phoenix, the Rust rewrite of its desktop and mobile apps, reached Nitro Early Access on December 10, 2026 (GPUI on desktop, not Tauri); a dated, sourced timeline of where Discord already used Rust (Elixir NIF 2019, Read States 2020, message data services 2023); and what is not Rust. New title and description.

## 2026-12-16

- Add a tested section to the Dust listing: install it as `du-dust` (the `dust` crate is an unrelated library), why its sizes differ from `ls` (blocks, sparse files, hard links, checked against `du`), how `-X` actually matches paths in 1.2.8, the most useful flags, and config keys that are silently ignored. New title and description; links to the disk usage comparison, dua and the terminal tools guide.
- Route production browser analytics through e.builtwithrust.com while keeping server events direct.

## 2026-12-15

- Explain on the Pingora listing that Pingora is a Rust library rather than an installable proxy, and add a load balancer tested on pingora 0.9.1, with the problems we hit: CMake is needed even without TLS, a backend that is down keeps getting traffic until a health check is added, nothing is logged without a logger, HTTPS upstreams return 502 when no TLS feature is enabled, and SIGTERM waits 300 seconds by default. Correct Pingora's catalog stack from hyper (a dev-dependency only) to h2.
- Publish a guide to Vaultwarden backup and restore: what to copy (a consistent SQLite copy, attachments, `rsa_key.pem`), why copying `db.sqlite3` alone lost every item in our test, what the built-in `vaultwarden backup` command covers, a restore-check script, and what a leftover WAL file does to a restored database. Linked from the guides list, the homepage, the Vaultwarden listing and the rustic restore guide.

## 2026-12-14

- Explain on the Typst listing which parts of Typst are written in Rust and open source, what can be self-hosted, and how to turn a Typst template into a PDF from Rust, with a command-line example and a compiled `typst` 0.15.1 crate example. Correct the listing's stack: `axum` is not used by the open-source compiler; `krilla` writes its PDFs.

## 2026-12-13

- Add download and video-export help to the Neothesia listing: which v0.5.1 download to use (Flathub, AUR or the GitHub release), where to put the SoundFont so the built-in synth makes a sound, and a tested `neothesia-cli` command for rendering a MIDI file to MP4, including the silent-audio, FFmpeg 6 library and AV1 details we saw with v0.5.1 on Linux.

## 2026-12-12

- Fix remote job structured data: publish explicit countries as Country and omit JobPosting when eligibility is unspecified, worldwide or ambiguous.
- Explain what rustup installs and which toolchain it runs on the rustup listing: what is in `~/.rustup` and `~/.cargo`, what `rustup self uninstall` removes, the order of `+toolchain`, `RUSTUP_TOOLCHAIN`, directory overrides and `rust-toolchain.toml`, and how to pin a toolchain in CI without relying on auto-install. Correct the listing's license: rustup is MIT OR Apache-2.0, not Apache-2.0 only.

## 2026-12-11

- Add a compiled Winit 0.30 example to the Winit listing: the `ApplicationHandler` pattern, the deprecation warning older closure-based tutorials trigger, the no-display error, what the 0.31 beta changes (with the ported example), and which apps in the directory use Winit.
- Add a Jobs page, linked from the navigation and footer, with one page per opening. Jobs are added by editors through the admin API (`/api/admin/jobs`); there is no public intake. Expired or unpublished postings are hidden automatically.

## 2026-12-10

- Answer whether Zed is written in Rust on its listing: what the repository and collaboration server are built with, what GPUI renders with on each platform, and how to check which rust-analyzer Zed will use for a Rust project. Correct the listing's license summary: Zed is mainly GPL-3.0-or-later with Apache-2.0 components, not AGPL.

## 2026-12-09

- Answer whether Tauri is written in Rust on its listing: which parts are Rust, which webview each platform uses, what a new Tauri 2 project contains, what to check before choosing it, and apps in the directory built with it.
- Keep the Tauri listing's code examples scrolling inside their boxes on phones instead of widening the page.

## 2026-12-08

- Explain which shadowsocks-rust binary does what, link its release binaries separately from the source, and add a tested loopback check for keys, UDP and shared URLs.
- Publish a guide to fclones duplicate cleanup: which copy is kept by default, protecting originals with full-path patterns, rescanning changed files, quarantining duplicates and measuring the space actually freed.

## 2026-12-07

- Explain what a ReGreet login screen needs before switching: preview mode, theme files, compositor settings, the greetd session and writable state and log folders.

## 2026-12-04

- Give rqbit visitors separate links for desktop and CLI downloads and for browsing the source code.

## 2026-12-03

- Replace the uv listing’s blanket speed claim with guidance for migrating requirements files and pip index settings.

## 2026-12-02

- Replace the Ruff listing’s blanket speed claim with a practical distinction between linting and formatting, and a migration check for Flake8 users.

## 2026-11-30

- Clarify how to leave Yazi in a chosen directory or return to the original one in the terminal tools guide.

## 2026-11-27

- Show how two Rust websites use Rust before the category filters, with links to their project details.

## 2026-11-26

- Keep category pagination in the same sort order so browsing the next page reveals new projects instead of repeating earlier ones.

## 2026-11-25

- Keep browsing the selected category after a filtered search returns no projects.

## 2026-11-24

- Link directly to synth sound design, MIDI piano practice and guitar chord lookup from Music & Audio.

## 2026-11-23

- Explain how to check OctaSine patch recall when a CLAP session reopens with the wrong sound.

- Introduce the folder-crab logo, browser and home-screen icons, and branded link previews.

- Feature ShipRust permanently in the directory, independent of paid weekly placements.

- Accept GitHub and Twitter/X links and optional paid placement at submission. Start placement after review and payment; refund rejected paid submissions.

- Keep direct checkout available on already-featured projects so their placement can be extended.

- Start featured placement checkout directly from the project listing; retire the standalone feature page.

- Route directory advertising through standard Stripe Checkout in USD.

- Offer seven days of featured placement and a newsletter slot for a one-time $299 purchase.

## 2026-11-22

- Explain which spotify_player builds play audio locally and how to choose another Spotify Connect device from the terminal.

## 2026-11-21

- Correct the Figma listing: distinguish the Rust multiplayer service from the C++ browser canvas and link both engineering accounts.

## 2026-11-20

- Add a tested restart comparison to the Rustpad listing: default memory versus a confirmed SQLite snapshot.

## 2026-11-19

- Add a checked Linux exercise to the bottom listing for distinguishing same-name jobs by PID and clearing a hidden filter. Link from Infrastructure without changing listing metadata, cache behavior or the analytics schema.

## 2026-11-18

- Help Design visitors choose Graphite, Rnote or Satty by the file they need to share. Add source-linked recipient checks and measure project opens with the existing analytics schema. Preserve catalog entries, search metadata and cached rendering.

## 2026-11-17

- Add a task-labelled Productivity discovery path to the existing Pueue success-boundary exercise and project. Preserve the guide, listing metadata, earlier workflow sections and cached rendering; no new JavaScript, SQL or request-time network calls.

## 2026-11-16

- Add a source-linked Niri application and desktop-service acceptance checklist, with Productivity and RustDesk discovery. Separate X11 integration, portals and screen sharing from remote-control requirements; preserve existing catalog fields, metadata and cached rendering without new SQL, JavaScript or request-time network calls.

## 2026-11-09

- Add a task-facing Dust/dua disk-usage chooser and downloadable read-only Linux exercise. Explain sparse-file and hard-link accounting before cleanup; preserve catalog snapshots, older workflow dates and cached rendering without new JavaScript, SQL or request-time network calls.

## 2026-11-08

- Clarify Rustpad’s collaborative browser-editor role and self-hosted storage options in search and social previews. Preserve the listing body, catalog snapshots and cached rendering; record the metadata edit date without replacing newer catalog dates.

## 2026-11-07

- Clarify Caligula's disk-imaging purpose for USB drives and SD cards in its search and social previews. Preserve the listing body, catalog snapshots and cached rendering; record the metadata edit date without replacing newer catalog dates.

## 2026-11-05

- Explain Pueue's shell-command queue purpose in its search title and description; preserve the listing body and catalog snapshots. Record the editorial content date without replacing newer catalog dates.

## 2026-11-04

- Connect Developer Tools visitors to the existing Difftastic vs git diff exercise through a syntax-review task checkpoint. Keep structural reading separate from staging and patch export; preserve earlier category sections, guide content and experiment dates, with no new JavaScript, SQL or request-time network calls.

## 2026-11-03

- Clarify rqbit's search and social previews with its BitTorrent desktop-app and web-interface scope. Preserve the listing body, catalog fields and cached rendering; record the metadata edit date without replacing newer catalog dates.

## 2026-11-02

- Add a task-facing path from the Data & AI CSV checkpoint to the existing Polars identifier-preservation exercise. Keep qsv validation separate from Python typing checks, preserve guide content and dates, and retain cached rendering without new JavaScript, SQL or request-time network calls.

## 2026-11-01

- Add a native cached Polars CSV schema guide and downloadable inference exercise, with homepage, Guides and Polars discovery. Distinguish identifier preservation, late mixed values and lossy error suppression; preserve existing CSV and category experiments with no new JavaScript, SQL or request-time network calls.

## 2026-10-30

- Add a task-facing CSV import checkpoint to Data & AI and an optional qsv exercise path from Polars. Preserve the existing guide, data workflow section and catalog fields; no new JavaScript or request-time network calls.

## 2026-10-29

- Enrich Rustpad’s existing listing with a source-linked collaboration and retention checklist, and add task-fit discovery from Productivity, Zed and Lapce. Preserve catalog data, guide experiments and cached rendering.

## 2026-10-28

- Add a native Rustic backup restore guide and isolated downloadable acceptance exercise, with homepage, Guides and project discovery; distinguish file-content verification from command completion without touching real backups.

## 2026-10-27

- Qualify rustic’s shared restic-format compatibility with the documented mixed-client pruning/write boundary, link the official guidance and suggest a disposable restore trial. Apply the catalog copy through a guarded reversible migration; preserve listing identity, stored stars and cached rendering.

- Fix doubled numbers in the qsv guide table of contents by using only the ordered list’s native numbering; preserve section headings and anchor links.

- Publish a source-linked Difftastic vs git diff comparison with four executed disposable cases, a native patch round-trip and a review acceptance worksheet. Add a cached native `/guides` article list, sitemap entries and homepage/catalog discovery without changing old guide URLs, dates, catalog storage or request-path work. Keep research private; add no parser, dependencies or client-side JavaScript.

## 2026-10-26

- Paginate the directory at 15 projects per page with filter-preserving links, page counts and accessible controls. Replace Categories with Guides in desktop/mobile navigation, remove homepage article promos, group footer links and give Guides a responsive editorial list. Preserve article URLs and the cached default homepage.

- Connect Developer Tools HTTP-testing discovery to the existing Hurl walkthrough and project listing with catalog-aware cached markup. Preserve older guide/category content, titles and dates; add no JavaScript, SQL or request-time network calls.

## 2026-10-24

- Add catalog-aware GitUI discovery to Developer Tools, connecting selective staging to source-linked repository, authentication and signing limits. Preserve existing titles, guide dates, JavaScript guidance, catalog snapshots and cached rendering; no new JavaScript, SQL or request-time network calls.

## 2026-10-23

- Add catalog-aware presenterm discovery to Productivity, with source-linked display, export and code-settings rehearsal checks. Preserve the existing document chooser, titles, catalog snapshots and cached rendering; no new JavaScript, SQL or request-path network calls.

## 2026-10-22

- Add catalog-aware document discovery to Productivity: distinguish Inlyne Markdown viewing from Typst typesetting, with a reversible rendering-fidelity checklist. Preserve existing URLs, titles, catalog data, filtered views and cached rendering; no new JavaScript or request-time network calls.

## 2026-10-21

- Add catalog-aware JavaScript workflow discovery to Developer Tools: distinguish Biome source checks, Rspack builds and Next.js-integrated Turbopack, with a reversible trial checklist that preserves TypeScript checking. Keep existing URLs, titles, guide dates, filtered views and cached rendering unchanged.

## 2026-10-20

- Label catalog-card selections and project website/repository clicks for existing PostHog autocapture using only public catalog slugs and fixed action/surface/schema values. Keep ordinary links, cached rendering and JavaScript unchanged; clicks measure intent, not product adoption.

## 2026-10-19

- Add catalog-aware Dufs/miniserve discovery to Infrastructure, distinguishing browser uploads from writable WebDAV and providing a disposable-folder access-policy checklist. Preserve the network chooser, cached rendering and filtered views.

## 2026-10-18

- Add a cached Infrastructure networking chooser for host latency, route inspection, traffic capture and custom proxy development, with official sources and catalog-aware project links.
- Keep task guidance out of filtered views; preserve existing URLs, titles, catalog data and request-path performance.

## 2026-10-17

- Clarify Meilisearch Community/Enterprise license scope and SurrealDB 3.x storage compatibility with guarded, reversible catalog corrections.
- Add a cached Databases & Search task chooser and source-linked deployment guidance without new JavaScript or request-time network calls.

## 2026-10-16

- Connect the Data & AI category to qsv, Polars and the Python-tools guide with a source-backed workflow chooser. Preserve filtered views, existing titles and compressed server-rendered caching without adding JavaScript or request-time network calls.

## 2026-10-15

- Correct Warp’s outdated proprietary-license label with a guarded, reversible catalog migration: AGPL v3 for the client repository outside its MIT-licensed UI crates.
- Clarify Warp terminal versus the separate Rust web framework, link to upstream licensing and the terminal-tools guide, and preserve cached rendering without new JavaScript or request-time network calls.

## 2026-10-14

- Correct Fish’s Rust-port scope in the catalog with a guarded, reversible data migration and matching seed copy.
- Add a source-linked Fish / fish-lsp / rust-analyzer chooser and reversible shell-trial guidance to the existing listing; preserve cached rendering without new JavaScript or network calls.

## 2026-10-13

- Add a source-backed Zed/Lapce workflow comparison with language, extension and remote-development acceptance checks, a reversible migration worksheet, and catalog discovery links.
- Serve the guide through the existing compressed page cache; include dated sitemap entries, article metadata, a social preview and discoverability/cache regression coverage.

## 2026-10-12

- Connect the canonical Developer Tools category to the Python and terminal selection guides with responsive, task-specific navigation. Keep filtered catalog views unchanged and preserve cached server rendering without new JavaScript or network calls.

## 2026-10-11

- Add a source-backed Rust terminal-tools guide with task selection, compatibility boundaries and reversible trials for Alacritty, Nushell, Atuin and Yazi; link it from the homepage and relevant listings.

## 2026-10-10

- Add a cached, source-linked Rust-powered Python tools guide with uv/Ruff/Polars decision checks, an accessible layer diagram, structured data, and homepage/project discovery links. Preserve existing catalog filters and rendering performance.

## 2026-10-09

- Add an evidence-linked, task-based guide to the Developer Tools category, connecting Python tooling, editors, terminals and shells to catalog listings. Preserve existing titles, filters and cached rendering; include dated collection markup and responsive task comparison.

## 2026-10-08

- Scrub the actual Sentry v11 streamed-span payload and verify serialized envelopes with the real SDK; retain safe release/environment metadata and remove raw URLs.

- Preserve SDK-only profile and thread identifiers through browser telemetry scrubbing so UI profiles remain linked to traces; continue dropping private URLs and arbitrary attributes.

- Add privacy-filtered Sentry backend/browser errors, sampled request traces and structured logs, application metrics, masked public-page session replay and supported-browser UI profiling. Preserve page caching; document native Rust profiling limitations, verification and rollback. Add a public privacy notice.
- Repair category/search H1 headings and category-specific descriptions; add crawlable homepage category links while preserving filters, canonical URLs and the page cache.
- Establish sanitized SEO guidance and private research-history locators.

- Tune hidden-gems discovery to known counts below 10,000 stars after live catalog verification found no projects below 1,000. Preserve the separate under-1,000 star filter.

- Add combinable search, category, crate/stack, license, repository, verification, and star-count filters with shareable URLs and no JavaScript requirement.
- Add most-starred, recently-added, alphabetical, and hidden-gems views; retain featured-first recommended ordering and existing featured-card contrast.
- Add responsive controls, selected-state persistence, result counts and reset guidance; preserve cached default pages and bypass cache for arbitrary filter combinations.

## 2026-10-07

- Add IndexNow ownership verification and automated hourly/post-deploy URL submissions, including updated and removed listings, with retry-safe snapshots. Preserve full sitemap modification timestamps for same-day edits.

- Correct Listmonk public-subscription success parsing (`data.has_optin`) so accepted signups do not show a false delivery error. Cover both new confirmations and existing subscribers.

- Add weekly Rust newsletter signup with Listmonk double opt-in, validation, same-origin protection, bounded signup rate limiting, and recoverable provider errors.
- Keep the homepage cached and add responsive light/dark signup styling; document dedicated Mailgun/Listmonk operations and recovery.

## 2026-10-06

- Show featured projects once in the normal directory, preserving featured-first ordering.
- Improve featured card contrast in light and dark themes with a tinted surface, rust border, clearer secondary text, and solid badge.

## 2026-10-25

- Added a cached Hurl HTTP-testing tutorial with downloadable loopback examples and deliberate status, header, JSON and connection failures. Linked it from the homepage and Hurl listing; added dated sitemap/schema and preserved earlier guide dates and category content.

## 2026-10-27 — Scheduled weekly article

- Publish a native cached qsv CSV validation guide with six executed fixtures, an explicit JSON Schema and fail-closed import boundaries. Add guide-list, qsv catalog and Data & AI discovery links plus sitemap/schema metadata. Preserve prior guide dates and URLs, the separate manual article, catalog storage and existing performance architecture. Keep research private; no dependencies, new JavaScript or request-time external calls.

## 2026-11-03 — Dufs vs miniserve permission guide

- Publish a native cached Maud comparison at `/guides/dufs-vs-miniserve`, with dated Article/FAQ/breadcrumb metadata and official version-pinned sources.
- Add a disposable four-profile, fourteen-check Python exercise and an editable acceptance worksheet; distinguish browser uploads, DAV writes and account/path/global permissions without security or performance claims.
- Include the article in Guides and the sitemap, and link it from the homepage, both project entries and the infrastructure file-sharing chooser. Preserve prior guide URLs, bodies and outcome dates.

## 2026-11-06 — Presenterm export handoff exercise

- Added a small, version-pinned HTML/PDF export exercise to the existing Productivity presentation chooser: compare pause expansion with code-highlight stages before converting a deck.
- Included a synthetic deck, explicit configs and sourced commands; preserved cached rendering, catalog data and existing article bodies/dates.

## 2026-11-17

- Publish the native Pueue task-queue success guide and six-task disposable Linux exercise. Separate enqueue, completion, process success and artifact validation; include official-source caveats, guide index/sitemap entries and homepage/project discovery. Reuse cached Maud rendering without new dependencies, SQL or request-time external calls.

## 2026-11-24 — ripgrep search coverage

- Added a native guide to hidden and ignored files in ripgrep with a reproducible search exercise. Linked it from Guides, the homepage and the fd listing, and included the canonical URL in the sitemap.

## 2026-12-01

- Added a uv guide comparing lockfile freshness and environment sync with an offline exercise.
