.DEFAULT_GOAL := help
.PHONY: help setup format lint test check build serve pages clean release-check release reindex scan scan-local review duplicates digest verify revalidate screenshots
CARGO ?= cargo
SITE ?= config/site.toml

help:
	@echo 'setup format lint test check build serve clean release-check release'
	@echo 'reindex scan scan-local ROOT=... review duplicates digest'
	@echo 'verify SLUG=... MODE=parse|eval|shell [NIXPKGS=/nix/store/...]'
	@echo 'revalidate screenshots'
setup:
	@command -v cargo >/dev/null && command -v rustc >/dev/null && command -v python3 >/dev/null
	@python3 -c 'import sqlite3,tomllib; c=sqlite3.connect(":memory:"); c.execute("CREATE VIRTUAL TABLE t USING fts5(text)"); c.close()'
	$(CARGO) metadata --locked --no-deps --format-version 1 >/dev/null
format:
	$(CARGO) fmt
lint:
	$(CARGO) fmt --check
	$(CARGO) clippy --locked --all-targets -- -D warnings
test:
	$(CARGO) test --locked
	python3 -m unittest discover -s tests -p 'test_*.py' -v
check: lint test
	$(CARGO) run --locked -- --config $(SITE) check-content
build:
	$(CARGO) build --release --locked
pages:
	$(CARGO) run --locked -- --config config/pages.toml export --output $(OUTPUT) --evidence evidence
OUTPUT ?= dist/site
serve:
	$(CARGO) run --locked -- --config $(SITE) serve
reindex:
	$(CARGO) run --locked -- --config $(SITE) reindex
scan: reindex
	python3 scripts/discover.py scan --site $(SITE)
scan-local:
	@test -n "$(ROOT)" || (echo 'Set ROOT to a local configuration repository'; exit 2)
	python3 scripts/discover.py local --root "$(ROOT)"
review:
	$(CARGO) run --locked -- --config $(SITE) review
duplicates:
	python3 scripts/discover.py duplicates --site $(SITE)
digest:
	python3 scripts/discover.py digest --site $(SITE)
MODE ?= parse
verify: reindex
	@test -n "$(SLUG)" || (echo 'Set SLUG to a reviewed recipe'; exit 2)
	python3 scripts/verify.py "$(SLUG)" --site $(SITE) --mode $(MODE) $(if $(NIXPKGS),--nixpkgs "$(NIXPKGS)",) --record
revalidate: reindex
	python3 scripts/verify.py --stale --site $(SITE) $(if $(NIXPKGS),--nixpkgs "$(NIXPKGS)",) --record
screenshots:
	node scripts/screenshots.cjs
clean:
	python3 scripts/release.py clean
release-check: check build
	python3 scripts/release.py check
release: release-check
	python3 scripts/release.py prepare
