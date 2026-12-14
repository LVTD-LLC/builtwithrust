-- Restore the previous stack only if this migration's value is still present.
UPDATE projects
SET stack = '["comemo","wasm","axum"]',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'typst' AND stack = '["comemo","wasm","krilla"]';
