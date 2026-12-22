DROP INDEX idx_projects_github_sync;
ALTER TABLE projects DROP COLUMN forks;
ALTER TABLE projects DROP COLUMN last_commit_at;
ALTER TABLE projects DROP COLUMN github_pushed_at;
ALTER TABLE projects DROP COLUMN github_synced_at;
ALTER TABLE projects DROP COLUMN github_sync_error;
