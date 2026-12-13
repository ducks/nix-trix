# Implementation plan — 2026-12-12

First milestone: a deployable Rust/Axum website, SQLite FTS5 search, portable
reviewed recipes, source attribution, honest validation, feeds and URL intake.

1. Read-only local discovery and private provenance outside the repository.
2. Research primary references and competing tools; document all 25 seed decisions.
3. Versioned TOML/Markdown schema and independently authored examples.
4. Modular catalogue, atomic search indexing, HTML rendering and HTTP/CLI boundary.
5. Structured-feed/local adapters, checkpoints, duplicates, review queue and digest.
6. Explicit isolated validation; no execution during discovery or by the server.
7. Nix/Docker packaging, Make, CI, release preparation and browser verification.

Acceptance: test search punctuation/filters, atomic replacement, detail/404,
feeds, URL intake, API and hostile Markdown. Report recipe checks separately
from application tests. Prepare deployment locally; no destination was specified.

Private configuration values never enter public examples. Source-inspired recipes
are new implementations, not claims of novel invention. Unknown inventors remain
unknown. MCP and model-assisted extraction follow the initial website.
