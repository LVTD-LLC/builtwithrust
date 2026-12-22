# Directory browsing

The homepage and category pages use `directory::Browse`. All controls submit a
GET form to `/#projects`, so combinations can be bookmarked, shared and used
without JavaScript. Category-route URLs also accept the other controls; the
route category overrides a conflicting query parameter.

- `q`: literal, case-insensitive text in name, tagline, description or stack.
- `category`: category slug; `stack` and `license`: exact case-insensitive values.
- `source`: `available` (repository linked) or `unlisted`. A linked repository
  does **not** assert an open-source license. Unlisted does not mean closed source.
- `verified=1`: existing editorial Rust verification.
- `stars`: `under-1000`, `1000` (at least), `10000` (at least). Unknown counts
  do not qualify; zero is a known count.
- `forks`: `100` or `1000` (at least). `activity`: `30`, `180` or `365`, the
  latest default-branch commit within that many days. Unknown values do not qualify.
- `sort`: empty = featured first, then recently added on the homepage (recommended on category pages); `recommended` = featured first, then stars, `stars`,
  `forks`, `active` (latest commit first), `newest` (directory creation, not repository activity), `name`, or `gems`
  (only known counts under 10,000, smallest first). Explicit sorts override
  featured placement but preserve the featured styling; ties use name then slug.

Unknown fixed-choice values fall back to defaults. Unknown category/stack/license
values remain selected and yield no results, instead of silently widening a
shared view. Free-text values are trimmed and limited to 100 characters.

Default homepage/category requests still hit the precompressed HTML cache before
any database access. Arbitrary filter/search combinations are `no-store` and do
not create cache keys. Filtering works over the published catalog returned by
the existing SQL; no schema, SQL metadata, dependencies or external requests
were added. Facet options come only from published records, before filtering,
so users can change a selection without options disappearing. If the catalog
grows substantially, move filtering to checked SQL with pagination.

## GitHub facts

`stars`, `forks`, `last_commit_at` and `languages` come from the GitHub API (`src/github.rs`).
A background task started by `serve` refreshes the stalest GitHub-backed listing,
one at a time, so each is read about once every 24 hours and a new listing within
minutes. A repository costs one request, or three when it has pushes since the last
read (the others fetch the head commit of the default branch, because `pushed_at`
alone also moves for pushes to other branches, and the bytes of code per language). The loop follows GitHub's rate-limit
headers: without `GITHUB_API_TOKEN` that is 60 requests an hour, which is enough
to keep a few hundred listings fresh but makes the first pass take hours.

- The sync never runs on the request path. Rendered pages are purged in batches
  (every 25 changed listings and when the queue drains), not per listing.
- `updated_at` is not touched, so sitemap `lastmod` does not move with star counts.
- Once a listing has synced, GitHub owns its `stars`: an editor re-posting the
  listing keeps the synced number. Changing `repo_url` clears every synced fact
  and puts the listing first in the queue.
- `languages` feeds the "Rust code" row and the "Is X written in Rust?" answer on
  project pages (`src/views/language_share.rs`). The number describes the linked
  repository, not the application: below 50% the page says so instead of giving a
  verdict, and below 1% (release-only repositories, installers) it shows nothing.
  Do not reword it into a claim about the application.
- A missing repository or a non-repository GitHub URL keeps the last known values
  and records `github_sync_error`; it is retried a day later. Repositories on
  other hosts are never queued and keep their editor-supplied star count.
- `POST /api/admin/github/sync` with `{"slug": "zed"}` refreshes one listing
  before responding (503 if GitHub is rate limiting); with no body it requeues
  every listing and wakes the task. `GET /api/admin/stats` reports
  `github.repositories`, `synced`, `due` and `failing`.

Verification: `cargo test`, `cargo clippy --all-targets -- -D warnings`,
`cargo fmt --check`; browser checks should cover combined form submission,
reset, back navigation, empty results, 375px/light/dark, and no-JS operation.
