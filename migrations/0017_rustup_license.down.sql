-- Restore the previous label only if this migration's value is still present.
UPDATE projects
SET license = 'Apache-2.0',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'rustup' AND license = 'MIT OR Apache-2.0';
