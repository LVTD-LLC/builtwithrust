-- The open-source Typst compiler does not depend on axum; its PDF export is written with krilla.
-- Correct the catalog stack only if it still holds the original seeded value.
UPDATE projects
SET stack = '["comemo","wasm","krilla"]',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'typst' AND stack = '["comemo","wasm","axum"]';
