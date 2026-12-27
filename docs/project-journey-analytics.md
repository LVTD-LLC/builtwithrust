# Public project journey (schema 1)

The existing PostHog `$autocapture` event receives these properties from HTML
[`data-ph-capture-attribute-*` attributes](https://posthog.com/docs/product-analytics/autocapture#capturing-additional-properties-in-autocapture-events).
No separate event, listener, redirect or request-time network call is added.

- `bwr-action`: `project_open` on shared project cards, `website_visit` on the
  detail-page website button, `release_visit` on an official release or downloads link, `repository_visit` on a repository link,
  `package_visit` on a package registry page (crates.io, Homebrew, Flathub, AUR), or `docs_visit` on official documentation.
- `bwr-project`: the already-public catalog slug, never an internal database ID.
- `bwr-surface`: `project_card` or `project_detail`, or a fixed per-listing context surface such as
  `jujutsu_git` or `starship_vs_omz` for links inside a listing's own guide section.
  `project_language_share` is the repository link in the "Is X written in Rust?" answer.
  `spotify_rust_clients` is the comparison of Rust Spotify clients on the spotify_player listing, and the links to it.
  `zola_start` covers the install, release and theme gallery links in the Zola listing's guide.
  `rustscan_usage` covers the release, package and docs links in the RustScan listing's guide.
  `popular_apps` is the homepage's "Popular apps written in Rust" list.
  Category guide blocks use their own fixed surface too, such as `design_handoffs`,
  `music_tasks`, `games_rust_share` (the Games category's "which of these are written in Rust" list) or
  `frameworks_chooser` (the Frameworks category's "which Rust framework should you use" list, whose
  "Submit your project" link uses `bwr-action = submit_open`).
- `bwr-schema`: `1`.

Filter `$autocapture` to `$event_type = click`, `$host = builtwithrust.com` and
`bwr-schema = 1`. Use the existing `$pathname` to distinguish homepage, category,
search and related-project card placements. These labels cover shared cards, the detail-page buttons and the tagged links in
listing context sections, not every inline guide/source link.

Exclude QA and known bots, and retain the exclusions with each analysis. Missing
labels on historical or blocked-analytics visits are unobserved, not zero intent.
Neither the remaining traffic nor a click is proof of a human, an external page
load, installation, payment or downstream product adoption. Avoid comparing
pre-label text-derived click estimates as if they used the same definition.

After deployment, validate the actual SDK payload in a disposable browser with
ingestion intercepted. Do not send synthetic QA events into the production
baseline. Verify ordinary and keyboard navigation still work with analytics
blocked. The labels themselves contain only public slugs and fixed enums; they
do not add search text, form values, destination queries or user identifiers.
Existing PostHog properties and privacy settings are otherwise unchanged.
