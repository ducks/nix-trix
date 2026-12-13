# Roadmap and current boundary

## Implemented

- Daily public source discovery through GitHub Actions, durable checkpoint/lead ledger,
  downloadable digest and run summary. Metadata leads require editorial review.

- Backend-free GitHub Pages export, browser search, static API snapshots, issue
  submission form and Pages Actions workflow (selected by the user).

- Private structural discovery report, generalized local examples, primary-source
  research ledger, recipe schema and decision log.
- Rust/Axum/SQLite FTS5 website, source attribution, search/filter/browse/detail,
  random discovery, copy controls, themes, related recipes, RSS/Atom and URL intake.
- Rebuildable index, evidence history/hash expiry, review states and CLI/API reuse.
- Feed and Discourse adapters, checkpoints, duplicate hints, digest, private local
  scan, manual content promotion and installable recurring discovery units.
- Isolated syntax/evaluation/shell runner, tests, Make, CI, Nix/Docker deployment
  definitions and local release preparation.

## Post-launch improvements

- DONE: public repository, GitHub Pages, DNS, certificate issuance, HTTPS enforcement
  and live-browser checks for https://nix-trix.dev/.
- Run the deployment-specific health, backup/restore and restart checks.
- Continue editorial review of the 19 recipes and licenses; confirm the public wording
  of configuration-inspired content against the private discovery report.
- More runtime evidence. Local-pattern assertions evaluate NixOS options; they do
  not establish actual filesystem isolation or successful restored backups.

## Next: deeper aggregation

- Body extraction and complete normalized candidate drafts; current adapters retain
  source metadata and editorial hints only.
- Semantic duplicate/related suggestions, field-by-field review UI and optional
  provider adapters. Current review is a local operator CLI, not a public admin UI.
- Additional official docs, Wiki, GitHub, blog and Reddit adapters after API/license
  review; no broad crawling.
- Dedicated build, flake and NixOS VM workers, hardware/manual procedures, evidence
  signing and scheduled compatibility matrices against newer Nixpkgs.
- Bounded operational queue retention and per-client/proxy abuse controls. Current
  public intake has a small global rate limit and honeypot; no accounts or analytics.

## Ecosystem

- MCP server, richer CLI verification UX, consumable recipe packages/modules/shells,
  API pagination and structured compatibility constraints.
- Broader local configuration inspection and history-guided candidate extraction.
  Current scan is structural and privacy-preserving, not a complete semantic audit.
