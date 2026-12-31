# Crawl hubs

- / — directory and direct category links
- /categories — category index
- /categories/{slug} — existing category intent owners
- /projects/{slug} — catalog detail pages, linked from directory/category and related cards
- /submit — submission route
- /feature — featured placement
- /guides/hurl-http-tests — local Hurl HTTP-test walkthrough; inbound from / and /projects/hurl; returns to the Hurl catalog entry

Current 61-URL inventory and measurements are retained in private Rowset history, not duplicated here.

# Native editorial discovery

- /guides — cached public article list; preserves established /guides URLs
- /guides/difftastic-vs-git-diff — structural review versus native patch workflow; four-case disposable exercise and review worksheet
- Private research locator only: dataset `947eec4f-d1b9-4c33-8999-a5ba0f6b1973`, index `builtwithrust:weekly-brief:2026-10-27:difftastic`

- /guides/qsv-csv-validation — six-case CSV structural/schema admission exercise; inbounds from /guides, /projects/qsv and /categories/data-and-ai.
- Scheduled-run research locator: dataset `947eec4f-d1b9-4c33-8999-a5ba0f6b1973`, index `builtwithrust:weekly-brief:2026-10-27:qsv-validation`.
- Suggested guide anchor variants: qsv CSV validation; validate a CSV before import; CSV schema and quarantine exercise; qsv pre-import checks; reproducible CSV validation cases.

- /guides/rustic-backup-restore — disposable rustic backup/restore verification; inbounds from /, /guides and /projects/rustic; returns to the rustic catalog entry.
- Suggested restore-guide anchor variants: rustic backup restore; verify restored files; disposable rustic restore exercise; compare a backup with restored contents; check recovery before trusting a backup.
# Polars CSV schema exercise — 2026-11-01

- `/guides/polars-csv-schema-inference`: Polars CSV schema exercise; preserve leading-zero IDs; inspect CSV inference; check exact CSV values; compare inference and String types. Inbound from homepage, Guides and Polars listing; this guide owns the pinned Python CSV representation trial, not general Polars identity or qsv validation.

- /guides/dufs-vs-miniserve — Rust file-server comparison with a disposable four-profile permission lab and acceptance worksheet; inbounds from /, /guides, /projects/dufs, /projects/miniserve and /categories/infrastructure.
- Private weekly research: dataset `947eec4f-d1b9-4c33-8999-a5ba0f6b1973`, index `builtwithrust:weekly-brief:2026-11-03:dufs-vs-miniserve`.

- /guides/pueue-task-queue — Pueue task queue: verify success; inbound from /, /guides and /projects/pueue; links to Pueue, Productivity and terminal workflow discovery.
- Private weekly research: dataset `947eec4f-d1b9-4c33-8999-a5ba0f6b1973`, index `builtwithrust:weekly-brief:2026-11-17:pueue-task-queue`; run `builtwithrust:weekly-content:2026-11-17`.

- `/categories/productivity#command-queue-workflows` — task-specific discovery to the existing Pueue guide and project, with terminal-history/navigation contrast; added November 17 without changing guide or listing metadata.

- `/guides/ripgrep-hidden-ignored-files` — diagnose missing ripgrep content matches; inbounds from Guides, the homepage and fd project listing. Private brief: `builtwithrust:weekly-brief:2026-11-24:ripgrep-hidden-ignored-files` in the configured SEO history dataset.

- `/guides/uv-lock-check-vs-sync` — uv lock checks and environment sync; linked from Guides, the uv project, and the Python tool guide. Private brief: `builtwithrust:weekly-brief:2026-12-01:uv-lock-check-vs-sync`.

- `/guides/fclones-duplicate-cleanup` — fclones duplicate cleanup: control which copy survives, full-path `--keep-path`, stale-report rescans, quarantine with `move`, measure freed space with du. Anchors: "control which duplicate fclones keeps"; "fclones duplicate cleanup guide"; "protect originals before removing duplicates"; "quarantine duplicates with fclones". Inbounds from Guides, the fclones listing and `/categories/productivity#disk-usage-workflows`. Private brief: `builtwithrust:weekly-brief:2026-12-08:fclones-duplicate-cleanup`; run `builtwithrust:weekly-content:2026-12-08`.

- `/guides/vaultwarden-backup-restore` — Vaultwarden backup and restore: consistent SQLite copy (`.backup` / built-in `vaultwarden backup`), attachments and `rsa_key.pem`, WAL pitfalls, restore-check script, stale-WAL restore results (Vaultwarden 1.37.5 lab). Anchors: "Vaultwarden backup and restore guide"; "what a Vaultwarden backup must include"; "check a Vaultwarden restore"; "copy the SQLite database with its WAL"; "Vaultwarden restore drill". Inbounds from Guides, the homepage restore section, the Vaultwarden listing and the rustic restore guide. Private brief: `builtwithrust:weekly-brief:2026-12-15:vaultwarden-backup-restore`; run `builtwithrust:weekly-content:2026-12-15`.

- `/guides/self-hosted-rust-apps` — 12 self-hosted Rust servers by job, with memory idle and after a scripted task, setup needs, Vaultwarden Debian vs Alpine image result and slow-write failures. Anchors: "self-hosted Rust apps"; "Rust servers you can host yourself"; "measured memory for 12 Rust servers"; "Vaultwarden Alpine vs Debian memory". Inbounds from Guides, the homepage, the Infrastructure category and the 12 project listings. Private brief: `builtwithrust:weekly-brief:2026-12-22:self-hosted-rust-apps`.

- `/guides/rust-apps-for-windows` — 30 Windows desktop apps written mostly in Rust: installer signer, winget ID, ARM64 download, SmartScreen warning, winget lag and RustDesk's removal from winget. Anchors: "Rust apps for Windows"; "Windows apps written in Rust"; "signed installers and winget IDs for Rust apps". Inbounds from Guides, the homepage popular apps section and the 30 project listings. Private run: `builtwithrust:daily-seo:2026-12-28`.

- `/es/aplicaciones-hechas-en-rust` — Page in Spanish: 38 apps mostly in Rust with a Spanish interface, share of text translated in the newest release, platforms, how to switch language, apps without Spanish, and Discord and Spotify. Anchors (Spanish): "aplicaciones hechas en Rust"; "apps en Rust en español"; "programas escritos en Rust". Inbounds from the homepage popular apps section, Guides and the Windows guide. Private run: `builtwithrust:daily-seo:2026-12-30`.

- `/guides/apps-rewritten-in-rust` — 42 programs rewritten in Rust: previous language, first Rust version or release status, upgrade cautions, own startup and download measurements, and Turn On's move away from Rust. Anchors: "apps rewritten in Rust"; "software rebuilt in Rust"; "which apps were rewritten in Rust"; "what it was written in before". Inbounds from Guides, the homepage popular apps section and the project listings it names. Private brief: `builtwithrust:weekly-brief:2026-12-29:apps-rewritten-in-rust`; run `builtwithrust:weekly-content:2026-12-29`.

- `/guides/rust-gui-frameworks` — one task list app in Tauri, Dioxus, egui, Iced, Slint and GPUI: program size, memory, startup, 5,000 rows, accessibility tree on Linux, licenses, and directory projects by framework. Anchors: "Rust GUI frameworks compared"; "Rust desktop frameworks"; "Tauri vs Dioxus vs egui". Inbounds from Guides, the Frameworks category and the Tauri, Dioxus and egui listings. Private run: `builtwithrust:daily-seo:2026-12-31`.
