# Verification record

Local and GitHub Actions checks are recorded below. Public Pages deployment succeeded; valid custom-domain HTTPS and its redirect are verified below.

- PASS: Rust formatting, Clippy with warnings denied, eight behavioral/integration tests.
- PASS: five deterministic Python discovery tests covering RSS/Atom, checkpoints/304, duplicates, failure retention, private DNS rejection and value-free local scans.
- PASS: all 19 recipe directories pass the typed content schema.
- PASS: nine Nix examples parse in a network-disabled bubblewrap runner. These remain Untested.
- PASS: sandbox-writable-state and sqlite-before-restic test.nix assertions evaluate against Nixpkgs e713fda5ec9fad59317d86214b1ee646a11896ea using Nix 2.24.9. These are Evaluation passed, not runtime verified.
- PASS: a live robots-respecting NixOS Discourse RSS scan created 30 pending candidates; no content published.
- PASS: private incremental local scan covered 39 Nix files across three configuration trees, retaining hashes and line matches only.
- PASS: native optimized Rust binary builds and reports the expected version.
- INITIAL FAILURE: Nix package linking needed explicit SQLite in buildInputs; the deployment definition was corrected. PASS on rebuild: the x86_64-linux Nix package built and its test suite passed.
- INITIAL FAILURE: tool sandbox blocked isolated network-namespace creation. The runner was repaired to apply process limits after namespace creation and was run with its own isolation intact. Historical attempts remain in local evidence history.
- Visual checks: desktop dark layout inspected in a real browser; wizard logo, desktop/mobile and light/dark recipe layouts inspected from real browser captures.
- NOT RUN: recipe runtime/VM tests, Docker image build, aarch64 build, backup restore. No Verified badges were invented.

Generated validation logs and JSON are in ignored var/validation; private discovery reports are outside this repository. Reindexing does not discard evidence or review history.

## Static Pages milestone

- PASS: eight Rust tests, including full Pages export and proof that the exporter
  does not open an operational database. Five Python discovery tests pass.
- PASS: static browser search, detail navigation, light-theme persistence, 390px
  overflow checks, empty results, and no-JavaScript content/fallback messaging.
- PASS: desktop, mobile, dark and light screenshots inspected with the wizard mark.
- PASS: public repository created at https://github.com/ducks/nix-trix.
- Domain registration completed for nix-trix.dev; the deployment result is recorded
  separately after GitHub Pages and DNS checks. No purchase receipt or private
  account data is included in this repository.

## Repository and Pages deployment — 2026-12-13

- Public repository: https://github.com/ducks/nix-trix
- Initial source revision: 8888c4c. Existing Git configuration/identity was used unchanged.
- PASS: independent CI, including Nix build/check: https://github.com/ducks/nix-trix/actions/runs/49145440882
- PASS: static export, browser checks and Pages deployment: https://github.com/ducks/nix-trix/actions/runs/49145440957
- PASS: custom-domain homepage served the expected field guide, wizard logo and static search markup over HTTP.
- DNS: the four GitHub Pages apex A records plus www CNAME to ducks.github.io.
- Domain certificate provisioning was pending at the first HTTPS probe; a successful Pages deployment alone is not proof of valid custom-domain TLS.
- PASS: local release archive and checksum prepared under dist/; no GitHub Release was published.

### HTTPS troubleshooting
Public DNS-over-HTTPS confirms all four expected GitHub Pages A records and no
CAA restriction. GitHub returned “certificate does not exist yet” when HTTPS
enforcement was requested. The custom domain was removed and immediately re-added
using GitHub's documented certificate-provisioning restart procedure. DNS records
were preserved. TLS is not considered verified until an ordinary HTTPS probe passes.

## HTTPS launch confirmed

- PASS: GitHub approved the certificate for nix-trix.dev and www.nix-trix.dev.
- PASS: HTTPS enforcement enabled in Pages settings.
- PASS: ordinary certificate-verifying HTTPS requests returned 200 for the apex
  and for www; www redirected to https://nix-trix.dev/. No TLS checks were bypassed.
- PASS: public static search, recipe detail, theme persistence, mobile layout,
  empty results and no-JavaScript fallback checked in Chromium against the live site.
- The earlier certificate delay was resolved by GitHub's documented custom-domain
  remove/re-add provisioning restart after confirming correct public DNS.
