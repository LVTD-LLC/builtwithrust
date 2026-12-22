-- Repository facts refreshed from the GitHub API by the in-app sync (src/github.rs).
-- `stars` already exists; once a row has synced, GitHub owns that value too.
ALTER TABLE projects ADD COLUMN forks INTEGER;
ALTER TABLE projects ADD COLUMN last_commit_at TEXT;      -- default-branch head commit, RFC3339 UTC
ALTER TABLE projects ADD COLUMN github_pushed_at TEXT;    -- repo pushed_at, used to skip unchanged repositories
ALTER TABLE projects ADD COLUMN github_synced_at TEXT;    -- last attempt, NULL = never (first in the queue)
ALTER TABLE projects ADD COLUMN github_sync_error TEXT;   -- why the last attempt kept the old values
CREATE INDEX idx_projects_github_sync ON projects(github_synced_at);
