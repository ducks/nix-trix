# nix-trix

**Declarative mischief.** The good bits of Nix, collected.

A searchable field guide to practical Nix techniques. Nix search tells you what
exists; nix-trix tells you what you can do with it. A Moist project:
https://getmoist.dev/

## Public site: GitHub Pages

The public site is now a **backend-free static export** for GitHub Pages. Recipes
are Markdown/TOML, search runs in the browser, and suggestions use GitHub issues.
Rust/SQLite remain the build/discovery tools and an optional self-hosted server.

```sh
make pages                          # writes a new dist/site directory
python3 -m http.server 3188 --directory dist/site
```

See docs/PAGES.md for the Actions workflow, evidence boundary and custom-domain
setup. The target domain is nix-trix.dev; registration is complete. A local export
does not imply that GitHub publication or DNS configuration has happened.

## Optional server: run locally

Linux, Rust/Cargo 1.94.1+, Python 3.11+ and a C compiler are needed. Alternatively
enter the pinned environment with `nix develop` (enable `nix-command flakes`).

```sh
make setup
make check
make serve
# Open http://localhost:3187
```

`config/site.toml` controls branding, paths, listen address, canonical origin,
repository links and evidence age. Pass `--config FILE` or `make SITE=FILE` to
select another config. Paths are relative to the process working directory.
Startup validates all recipes and atomically rebuilds the index. Stop with Ctrl-C
or SIGTERM. No remote account, model provider or external database is required.

## What works

- Axum server-rendered site with progressive HTMX search, FTS5 ranking, category,
  tag, difficulty and platform filters, featured/latest views and random discovery.
- Nineteen independently written recipes, including two configuration-inspired
  service/backup patterns; source references, related recipes and copyable examples.
- Dark/light themes, RSS/Atom, permanent recipe URLs, anonymous URL intake into a
  review queue, versioned read-only JSON API and a small CLI.
- Content-hashed evidence history with distinct evaluation, build, runtime,
  manual, untested, failed and stale states. The automated Linux runner currently
  supports parsing, explicit evaluation assertions and shell tests only.
- Incremental RSS/Atom and Discourse JSON adapters, conditional requests, robots
  checks, URL/title duplicate hints, private structural local scans and digests.

The first batch contains **no claim of runtime verification**. Both local-pattern
recipes have evaluated successfully against the pinned Nixpkgs. Syntax checks
remain **Untested**. Operational evidence is in SQLite, separate from recipe text;
the Pages exporter imports reviewed records from evidence/. Fresh server deployments
start Untested until evidence is imported or checks are run.

## Useful commands

```sh
make reindex
cargo run --locked -- search 'SQLite'
cargo run --locked -- show sandbox-writable-state
cargo run --locked -- random
cargo run --locked -- latest
make scan                         # configured public feeds; review only
make scan-local ROOT=/path/to/repo # private report; no evaluation
make review
make duplicates
make digest
make verify SLUG=sandbox-writable-state MODE=parse
# For evaluation, supply the reviewed, pinned Nixpkgs store source:
make verify SLUG=sandbox-writable-state MODE=eval NIXPKGS=/nix/store/...-source
```

`make help` lists the complete interface. Local scanning does not copy values into
the public index or call models. See docs/EDITORIAL.md before promoting candidates.

## Deployment and contribution

`make build` produces `target/release/nix-trix`. Serve it behind a TLS reverse proxy
with a writable SQLite state directory. `docker compose up --build` is an alternative.
The flake exposes a package, development shell, application, checks and NixOS module.
See docs/OPERATIONS.md for configuration, backups, rollout and rollback.

Published content lives in `trix/SLUG/{metadata.toml,README.md,example.*,test.*}`.
Submit small examples, sources, constraints and a meaningful test. See
docs/SCHEMA.md, docs/API.md and CONTRIBUTING.md. Code and original content are MIT;
source references retain their own licenses. HTMX's bundled license is in static/.

## Scope and evidence

See docs/ROADMAP.md for implemented versus planned features and docs/VERIFICATION.md
for actual checks. VM/build/flake execution workers, LLM-assisted extraction,
MCP, semantic duplicate detection and automatic compatibility matrices are planned.
The website has no execution endpoint. Repository: https://github.com/ducks/nix-trix. The Pages workflow publishes the
reviewed static collection; see docs/VERIFICATION.md for deployment status.

## Development and release

`make format`, `make lint`, `make test`, `make check` and `make build` use Cargo and
standard-library Python tests. `make screenshots` uses Playwright when installed;
see docs/VISUAL.md. `make release` prepares a local binary/content archive and
checksum after the checks; it does not commit, tag, push or publish. Versions use
`YYYYMMDD.0.PATCH` in Cargo.toml. Keep Cargo.lock and CHANGELOG.md in sync.
