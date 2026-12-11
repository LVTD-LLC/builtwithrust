-- Job board populated by editors through the admin API; no in-app intake.
CREATE TABLE jobs (
    id           INTEGER PRIMARY KEY,
    slug         TEXT NOT NULL UNIQUE,
    title        TEXT NOT NULL,
    company      TEXT NOT NULL,
    description  TEXT NOT NULL DEFAULT '',
    url          TEXT NOT NULL,
    location     TEXT,
    workplace    TEXT NOT NULL DEFAULT 'remote' CHECK (workplace IN ('remote','hybrid','onsite')),
    seniority    TEXT,
    salary_min   INTEGER,
    salary_max   INTEGER,
    salary_currency TEXT NOT NULL DEFAULT 'USD',
    salary_period   TEXT NOT NULL DEFAULT 'year',
    tags         TEXT NOT NULL DEFAULT '[]',   -- JSON array
    source_url   TEXT,
    source_name  TEXT,
    published    INTEGER NOT NULL DEFAULT 1,
    featured     INTEGER NOT NULL DEFAULT 0,
    posted_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now')),
    expires_at   TEXT,
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now')),
    updated_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'))
);
CREATE INDEX idx_jobs_listing ON jobs(published, featured DESC, posted_at DESC);
