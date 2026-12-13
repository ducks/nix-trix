# Decisions

## 001 — Modular monolith
A small curated catalogue fits Rust/Axum and SQLite. Short database operations
use one mutex; no broker or distributed service. Measure before expanding.

## 002 — Canonical content
Git owns published Markdown, TOML and examples. Validate the entire catalogue
before atomic index replacement. Operational review and validation tables survive
reindexing. Evidence binds to content hashes; changed content becomes stale.

## 003 — Trust boundary
Discovery never executes source code or calls models. Local scans retain private
provenance outside the repository. Remote intake starts with structured feeds,
explicit source allowlisting and bounded requests. Validation requires an isolated
runner and fails closed if unavailable. The website has no execution endpoint.

## 004 — Visual identity
Dark by default; warm text, lime accents, mono labels and readable code. Compact
field-guide entries, native fonts, persistent light/dark preference, no trackers.

## 005 — Launch scope
Website first; JSON and a small CLI reuse its core. MCP and provider-assisted
extraction remain explicit roadmap items. Untested is a useful honest state.

## 006 — GitHub Pages public deployment (user decision, 2026-12-13)
The public site is backend-free. Reuse the Rust renderer to export complete HTML,
static JSON/feed snapshots and a small browser search index. Keep Axum/SQLite as
optional self-hosting and local curation tools. GitHub issue forms replace the public
submission POST endpoint. Public exports use a new in-memory index and explicit
public evidence only, never the operational database. Browser search is weighted
text matching, not FTS5; without JavaScript all recipes remain readable.

## 007 — Wizard identity
The user selected a wizard casting a Nix spell. Use the transparent generated mark
in the header and favicon; preserve the original asset and generation brief.

## 008 — Repository and hosting authorization
The user requested creation of the public repository and GitHub Pages hosting
using the registered nix-trix.dev domain. Use the existing Git identity/configuration
without overriding it. Keep private discovery reports and operating SQLite local.

## 009 — Scheduled public discovery (2026-12-13)
Use daily GitHub Actions alongside static Pages hosting; no always-on server is
needed. Start with Discourse Guides and Links JSON endpoints. Keep public-only candidate and
checkpoint JSON on a separate discovery-state branch rather than an evictable cache.
The scanner uses a fresh in-memory database and the shared application SQL schema;
it cannot accidentally export the local operational queue or private provenance.
Save partial progress and a review digest, report source failures, and require human
editorial work before publication. No automatic issues, LLM calls or code execution.
