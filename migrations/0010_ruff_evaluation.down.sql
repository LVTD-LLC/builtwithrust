-- Only change the original catalog copy; preserve independently edited listings.
UPDATE projects
SET description = 'Ruff is a Python linter and formatter written in Rust that replaces Flake8, isort, Black and dozens of plugins, running 10 to 100 times faster than the tools it replaces.',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'ruff' AND description = 'Ruff is a Python linter and formatter written in Rust. Use ruff check to report problems such as unused imports, and ruff format --check to see whether a file needs reformatting without changing it. A file can pass the formatting check and still fail linting. When moving from Flake8, compare the rules your project relies on before removing plugins.';
