-- Pingora's runtime crates depend on h2, not hyper (hyper is only a dev-dependency in 0.9.1).
-- Correct the catalog stack only if it still holds the original seeded value.
UPDATE projects
SET stack = '["tokio","h2"]',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'pingora' AND stack = '["tokio","hyper"]';
