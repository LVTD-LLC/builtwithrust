CREATE TABLE project_likes (
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    token_hash BLOB NOT NULL,
    PRIMARY KEY (project_id, token_hash)
) WITHOUT ROWID;
