# Static Pages API

The GitHub Pages deployment exposes snapshots at `/api/v1/trix/index.json` and
`/api/v1/trix/SLUG.json`. It does not process query parameters. Browser-side search
uses `/search-index.json`. All include explicit validation states and source credit.
See docs/PAGES.md for the hosting boundary.

# Optional server: read-only API v1

`GET /api/v1/trix` returns `{schema_version: 1, count, tricks: [...]}`.
Each item contains `recipe` and `validation_status`. Recipe includes `meta`,
`markdown`, `example` and `content_hash`.

Query parameters: `q`, `category`, `tag`, `difficulty`, `platform`, `sort`.
`sort` accepts latest, featured or verified; otherwise FTS relevance is used for
queries and publication order for browsing. Filters combine with AND. Search
tokens are quoted FTS literals, not raw FTS syntax. Maximum query size: 512 bytes.

`GET /api/v1/trix/SLUG` adds `validation_history`. Missing slugs return HTTP 404
with `{"error":"not_found"}`. Never infer runtime verification from the presence
of an example or a successful evaluation. Check the status, scope and fingerprint.

`GET /healthz` checks database access and returns version and recipe count.
`GET /feed.xml` and `/atom.xml` contain the latest 30 published recipes.

This launch API returns the complete small collection. Pagination and machine-
readable compatibility constraints are roadmap items. Anonymous form submissions
are separate from the read-only API and never fetch submitted URLs.

The planned MCP boundary will expose search, get, related and evidence using these
same models. No MCP endpoint is implemented in this milestone.
