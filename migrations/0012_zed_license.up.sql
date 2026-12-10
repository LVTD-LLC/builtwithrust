-- Correct the license summary in the original catalog copy; preserve independently edited listings.
UPDATE projects
SET description = 'Zed is a code editor written from scratch in Rust, with its own GPU-accelerated UI framework (GPUI) and a collaboration server also written in Rust.' || char(10) || char(10) || 'It was started by the team behind Atom and Tree-sitter. Its source is licensed mainly under GPL-3.0-or-later; some components, including GPUI, are Apache-2.0.',
    license = CASE WHEN license = 'GPL-3.0' THEN 'GPL-3.0-or-later' ELSE license END,
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'zed' AND description = 'Zed is a code editor written from scratch in Rust, with its own GPU-accelerated UI framework (GPUI) and a collaboration server also written in Rust.' || char(10) || char(10) || 'It was started by the team behind Atom and Tree-sitter, and is open source under GPL/AGPL.';
