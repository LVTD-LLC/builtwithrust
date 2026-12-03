-- Preserve independently edited catalog descriptions.
UPDATE projects
SET description = 'uv replaces pip, pip-tools, pipx, poetry, pyenv, virtualenv and more with a single Rust binary that is 10 to 100 times faster. It is built by Astral, the team behind Ruff.',
    updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE slug = 'uv' AND description = 'Moving a Python project from pip to uv? Use uv pip install -r requirements.txt to install an existing requirements file into an active virtual environment. For a project managed with uv, use uv add to record dependencies in pyproject.toml and uv sync to install the locked environment. Check where your package index is configured before switching: uv does not read pip.conf or PIP_INDEX_URL.';
