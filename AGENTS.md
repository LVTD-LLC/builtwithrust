# AGENTS.md — operating manual for builtwithrust.com

This codebase is maintained by AI agents. There is no human in the loop on
day-to-day changes, so the rules below are what keep it correct and fast.
Read this whole file before changing anything.

## What this is

A directory of websites, apps and tools built with Rust. Itself built with
Rust: Axum (HTTP), Maud (HTML, compile-time checked), SQLite via sqlx
(compile-time checked SQL), one static binary. Design follows
https://openalternative.co/ (card grid, dotted stat leaders, light/dark).

**Performance is the primary goal.** Developer ergonomics are not. Every
public page is rendered once, pre-compressed (brotli + gzip), and served from
an in-process cache until the catalog changes. Do not add per-request work to
the hot path.

## Layout

```
src/main.rs        CLI: serve (default) | seed [file] | migrate
src/lib.rs         AppState, build() — used by main and tests
src/config.rs      env -> Config (see .env.example for every variable)
src/db.rs          ALL SQL. Models, queries, slugify. Nothing else touches the DB.
src/cache.rs       PageCache: rendered bytes + br/gzip + ETag. purge() on any write.
src/views/         maud templates. mod.rs = layout + shared components.
src/routes/mod.rs  router, AppError, cached_html helper, ClientIp extractor
src/routes/pages.rs  public HTML (cached)
src/routes/api.rs    submit form, Stripe checkout + webhook, healthz, sitemap, robots
src/routes/admin.rs  bearer-token JSON API for agents (this is how listings get in)
src/routes/assets.rs embedded /assets/* (rust-embed), immutable cache headers
src/github.rs      background sync of stars, forks and latest commit (docs/directory.md)
src/posthog.rs     server-side capture (fire-and-forget)
src/stripe.rs      checkout session + webhook signature verification (no SDK)
migrations/        sqlx migrations, embedded in the binary, run at startup
assets/            style.css, favicon.svg — embedded, cache-busted by content hash
seed/projects.json initial catalog; `cargo run -- seed`
tests/api.rs       end-to-end tests through the router with a temp SQLite file
scripts/loadtest.sh  oha benchmark; run before and after perf changes
.sqlx/             sqlx offline query metadata. MUST be regenerated when SQL changes.
```

## Invariants (do not break)

1. **Every write purges the cache.** Any handler that changes projects,
   categories, submissions-with-project, or featured state must call
   `state.cache.purge()`. Tests in `tests/api.rs` cover the existing paths;
   add a test for any new write path.
2. **Public pages go through `cached_html`** unless the key space is
   unbounded (search `?q=`) or the response is per-request (form errors,
   404). Never cache anything that depends on cookies or auth.
3. **No external calls on the request path** except: Stripe when creating a
   checkout session (user-initiated) and PostHog capture (spawned, never
   awaited), and, on explicit newsletter signup only, Cloudflare Turnstile
   siteverify (5-second timeout, fail closed) then Listmonk (8-second timeout).
   Newsletter GET markup remains cached; never call Listmonk while rendering.
   The GitHub sync is a background task, never a request-path call; the one
   exception is the admin-only `POST /api/admin/github/sync` with a slug.
4. **SQL lives in `db.rs`** and uses `sqlx::query!` / `query_as!` where the
   shape is static. The `project_select!` macro builds `&'static str` SQL for
   the shared project+category SELECT; sqlx 0.9 rejects runtime-built strings
   on purpose. Do not use `AssertSqlSafe` to work around that.
5. **Timestamps are RFC3339 UTC strings** (`2026-10-01T12:00:00Z`) so they
   compare correctly as text in SQLite. Use `db::now()`.
6. **Secrets come from env only.** Never commit `.env`. `.env.example` lists
   every variable and must be updated when you add one.
7. **Webhooks are idempotent.** `stripe_events` records every event id; a
   replay is a no-op. Keep it that way.

## Build, test, verify

```bash
cp .env.example .env            # first time; set ADMIN_TOKEN
export DATABASE_URL=sqlite://data/dev.db?mode=rwc
sqlx database create && sqlx migrate run   # or: cargo run -- migrate
cargo run -- seed               # loads seed/projects.json
cargo run                       # http://localhost:3000
cargo test                      # 8 end-to-end tests, ~1s
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

### After changing any SQL or migration

```bash
export DATABASE_URL=sqlite://data/dev.db?mode=rwc
sqlx migrate run
cargo sqlx prepare              # regenerates .sqlx/ — commit it
```

CI builds with `SQLX_OFFLINE=true`, so a stale `.sqlx/` fails the build.
That is intentional.

### Before merging a performance change

```bash
cargo build --release
./target/release/builtwithrust &     # with the seeded dev db
scripts/loadtest.sh                  # prints req/s and p99 for /, a project, a category
```

Compare against the numbers in the last commit that touched
`scripts/BASELINE.md` and update that file if you changed them.

## Admin API (how listings get in)

All routes need `Authorization: Bearer $ADMIN_TOKEN`. JSON in, JSON out.

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/admin/stats` | counts, cache size, which integrations are enabled |
| GET | `/api/admin/projects` | every project, published or not |
| POST | `/api/admin/projects` | create or update one project (keyed by `slug`) |
| POST | `/api/admin/projects/bulk` | array of projects; returns `{upserted, errors}` |
| DELETE | `/api/admin/projects/{slug}` | remove |
| POST | `/api/admin/projects/{slug}/feature` | `{"days": 30}` — feature without payment |
| GET | `/api/admin/submissions?status=pending\|approved\|rejected\|all` | review queue |
| POST | `/api/admin/submissions/{id}/review` | `{"status":"approved","project":{...}}` or `{"status":"rejected"}` |
| POST | `/api/admin/cache/purge` | drop the render cache |
| POST | `/api/admin/github/sync` | `{"slug":"zed"}` refreshes that listing's GitHub facts now; no body requeues all |
| GET | `/api/admin/jobs` | every job, published or not |
| POST | `/api/admin/jobs` | create or update one job (keyed by `slug`); purges cache |
| DELETE | `/api/admin/jobs/{slug}` | remove a job; purges cache |

Project payload (only `name`, `tagline`, `website_url` required):

```json
{
  "slug": "zed",
  "name": "Zed",
  "tagline": "High-performance, multiplayer code editor.",
  "description": "Longer text. Blank line = new paragraph.",
  "website_url": "https://zed.dev",
  "repo_url": "https://github.com/zed-industries/zed",
  "logo_url": null,
  "stars": 60000,
  "license": "GPL-3.0",
  "stack": ["gpui", "tokio"],
  "category": "developer-tools",
  "category_name": "Developer Tools",
  "verified": true,
  "published": true
}
```

- `slug` defaults to slugified `name`. Re-posting the same slug updates in place.
- `category` is a slug; it is created if missing, named from `category_name`
  or humanized from the slug.
- `logo_url` null falls back to the site's favicon via DuckDuckGo's icon service.
- `stars` is only a starting value for GitHub repositories: the in-app sync
  replaces it within minutes and keeps it, `forks` and `last_commit_at` current
  (read-only fields in responses). Send `stars` yourself only for other hosts.
- `verified: true` shows the gold check. Only set it when you have confirmed
  the site is built with Rust (repo, engineering blog post, job posting).

Scouting workflow for agents:

```bash
# 1. see what people submitted
curl -s -H "Authorization: Bearer $ADMIN_TOKEN" $SITE_URL/api/admin/submissions
# 2. research the URL, decide, then approve (creating the listing) or reject
curl -s -X POST -H "Authorization: Bearer $ADMIN_TOKEN" -H 'content-type: application/json' \
  $SITE_URL/api/admin/submissions/42/review \
  -d '{"status":"approved","project":{"name":"…","tagline":"…","website_url":"…","category":"…","verified":true}}'
# 3. or add discoveries directly
curl -s -X POST -H "Authorization: Bearer $ADMIN_TOKEN" -H 'content-type: application/json' \
  $SITE_URL/api/admin/projects -d @project.json
```

## Jobs board

`/jobs` lists published, unexpired jobs (featured first, then newest); each has a page at `/jobs/{slug}` that links out to the employer's own posting. There is no public submission form. Editors (and the daily Scout cron) add jobs through the admin API:

```json
{
  "title": "Senior Rust Engineer",
  "company": "Acme",
  "url": "https://acme.example/jobs/123",
  "description": "Plain text. Blank line = new paragraph.",
  "location": "Berlin",
  "workplace": "remote",
  "seniority": "Senior",
  "salary_min": 140000,
  "salary_max": 180000,
  "salary_currency": "USD",
  "salary_period": "year",
  "tags": ["tokio", "postgres"],
  "source_url": "https://acme.example/jobs/123",
  "source_name": "Acme careers",
  "posted_at": "2026-12-11T00:00:00Z",
  "expires_at": "2027-01-10T00:00:00Z",
  "published": true,
  "featured": false
}
```

- Required: `title`, `company`, `url` (http(s)). Everything else has a default.
- `slug` defaults to `company-title-YYYY-MM-DD` (from `posted_at`). Re-posting the same slug updates in place, so always pass `posted_at` for a posting found on a given day to keep the slug stable.
- `workplace`: `remote` | `hybrid` | `onsite`. `salary_period`: `year` | `month` | `hour`. `salary_currency`: 3-letter code.
- `expires_at` hides the job from public pages automatically; set it to posting date + 30-60 days unless the source says otherwise.
- `GET /api/admin/jobs` returns every job, including unpublished and expired ones, so a daily run can check for duplicates before adding.

## Payments (Stripe)

Fully wired; disabled until all three env vars are set:
`STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET`, `STRIPE_PRICE_ID`.

- `/projects/{slug}` has a project-specific sponsorship button (Stripe collects the receipt email) → `POST /api/checkout` creates a
  Checkout Session (`mode=payment`, the configured price, metadata
  `project_slug`) and 303s to Stripe.
- Stripe calls `POST /api/stripe/webhook`. Signature is verified with
  HMAC-SHA256 (`stripe.rs`), event ids are deduplicated, and
  `checkout.session.completed` with `payment_status=paid` extends
  `projects.featured_until` by seven days and queues one newsletter placement, then purges cache.
- Success page: `/feature/success?session_id={CHECKOUT_SESSION_ID}`.

To go live: create a one-time Price in Stripe, add a webhook endpoint for
`checkout.session.completed` and `checkout.session.async_payment_succeeded`
pointing at `$SITE_URL/api/stripe/webhook`, paste the three values into env.
`stripe listen --forward-to localhost:3000/api/stripe/webhook` works locally.

## Analytics (PostHog)

Project "Built with Rust" (id 639107, US cloud). `POSTHOG_KEY` is the public
project token; set it and the layout injects the JS snippet (pageviews,
autocapture). Server-side events (`posthog.rs`, `/i/v0/e/`):

| event | when | distinct_id |
|---|---|---|
| `search` | `/?q=` | `server` |
| `submission_created` | public form accepted | hashed IP |
| `submission_reviewed` | admin review | `admin` |
| `project_upserted`, `projects_bulk_upserted` | admin writes | `admin` |
| `checkout_started` | redirect to Stripe | hashed IP |
| `payment_completed` | webhook | `server` |

## Style

- `cargo fmt` (rustfmt.toml: 120 cols) and `cargo clippy -D warnings` must pass.
- Prefer a compile error over a runtime check: typed extractors, maud, `query!`.
- Keep handlers thin; logic that touches data goes in `db.rs`.
- Comments explain *why*. The code already says *what*.
- Dependencies: add one only if it removes more code than it adds. Check
  `cargo tree` for duplicates afterwards.

Jobs metadata: use `source_name` and `source_url` for the discovery source
(which can differ from the application URL). Optional `contact_name` and
`contact_email` are admin-only; record only contacts supplied in the posting.
Optional `logo_url` is the company's public HTTP(S) image. Jobs disappear
30 days after first insertion or at an earlier explicit expiry; editing a
slug does not renew it. Footer feeds: /feeds/{projects,guides,jobs}.xml.

Optional job facets: `employment_type` (full-time, part-time, contract, temporary,
internship, volunteer, per-diem, other), `eligible_region` (verbatim geographic
eligibility), and `visa_sponsorship` (available or unavailable). Omit unknowns;
do not infer sponsorship from a remote label. Use the existing `logo_url` for
a company-supplied image. Without one the board renders employer initials.

For jobs, check the employer posting (including its JobPosting JSON-LD) for
`employment_type`; do not assume full-time. For physical locations use
`City, State, Country` or `City, Country`, separating offices with semicolons.
Include a published US worksite address as `123 Main St, Detroit, MI 48201, US`
when supplied; never substitute a headquarters address or guess a ZIP.
