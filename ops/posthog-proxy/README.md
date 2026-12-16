Cloudflare Worker `builtwithrust-events` serves the custom domain `e.builtwithrust.com`.
Deploy worker.mjs as an ES module separately from the app. No bindings required.
Check /static/array.js, remote config and event delivery before switching the browser snippet.
To roll back, restore direct browser ingestion in src/views/mod.rs and deploy before retiring the Worker.
Keep POSTHOG_HOST pointed at US ingestion for server events.
