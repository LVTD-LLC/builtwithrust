-- rustup's Cargo.toml declares "MIT OR Apache-2.0"; correct the catalog label only if it still holds the original value.
UPDATE projects
SET license = 'MIT OR Apache-2.0',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'rustup' AND license = 'Apache-2.0';
