-- Restore the previous stack only if this migration's value is still present.
UPDATE projects
SET stack = '["tokio","hyper"]',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'pingora' AND stack = '["tokio","h2"]';
