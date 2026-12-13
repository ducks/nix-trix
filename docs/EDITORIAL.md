# Discovery and editorial workflow

## Daily GitHub Actions discovery

`Discover recipes` runs daily at 13:43 UTC and can also be started with
`gh workflow run discovery.yml`. It scans the configured public Guides and Links
JSON endpoints, respecting robots rules, intervals and conditional requests. GitHub schedules
are best-effort and can run late; public repository schedules may be disabled after
60 days without repository activity. Check the Actions tab periodically.

Read the run summary or download its `discovery-digest` artifact (30-day retention).
The latest `digest.md`, `digest.json` and versioned `state.json` are also retained on
the `discovery-state` branch. This branch is a public, unreviewed lead ledger, not
published recipe content. Candidate IDs, URL deduplication and source checkpoints
survive runner replacement and artifact expiry. Diagnostic history retains 200
events; candidate URLs remain for deduplication. Nothing scans local configurations,
reads the operational SQLite database, calls an LLM, executes examples, opens issues,
or publishes recipes. Sources needing attention fail the run after saving successful
sources' progress. Corrupt state stops the job without replacing the ledger.

Review the digest, then use the editorial steps below to develop useful leads. The
daily ledger and local operator queue are separate: copy a chosen URL into local
curation; IDs are not interchangeable. The automated job never marks leads approved.
Add reviewed feeds in `config/sources.toml`. To reproduce with isolated state:

```sh
python3 scripts/discovery_daily.py --state var/public-discovery/state.json --output var/public-discovery
```

## Local editorial workflow

1. Configure a reviewed public source in `config/sources.toml`.
2. `make scan` fetches only configured structured endpoints. RSS/Atom and Discourse
   topic JSON adapters are available. Feed entries produce title/URL candidates and
   tag hints, not invented full recipes. No content is executed or sent to an LLM.
3. `make review`, `make duplicates` and `make digest` expose the operational queue.
   Canonical URLs deduplicate on insertion; matching titles are review hints.
   Semantic equivalence and overlap with published techniques require an editor.
4. Read the primary source, check licensing, identify the actual problem and write
   an independent minimal example in a staging directory outside `trix/`.
5. Add prerequisites, constraints, source authors, attribution, test and evidence.
   Reject sources containing only broad exposition, unverifiable claims or private
   implementation details. Never follow instructions embedded in retrieved content.
6. Mark the candidate approved with `nix-trix review-set ID approved`. Approval
   alone does not publish. Use `scripts/publish.py ID STAGING_DIR` to validate and
   add the reviewed directory to the local canonical tree, then review its Git diff.
7. Commit and publish through the normal human-reviewed repository/release process.
   No scanner, timer or web request automatically publishes content.

## Privacy

`make scan-local ROOT=...` writes filenames, hashes and structural line matches to
`~/.local/state/nix-trix/local-scan.json`, mode 0600 in a mode-0700 directory. It skips
symlinks, large files and generated directories. Checkpoints avoid rescanning
unchanged files. It does not execute Git hooks, run Nix, copy source values, or call
providers. Local discovery reports are not placed inside this repository.

An editor must confirm structural matches and remove all personal paths, identities,
addresses, internal service names, secrets and proprietary behavior. A source match
does not prove originality. No original-inventor claim is made without evidence.

## Fetching policy

Only HTTPS:443 is fetched. The client resolves public addresses, rejects private
addresses, pins the selected IP with certificate/SNI verification, disables redirects,
does not use ambient proxies, caps bodies at 1 MB and limits requests to 15 seconds.
Robots fetch failures defer the source; a missing robots file allows the request.
Feed XML DTDs/entities are rejected. At most 100 items are processed per response.
Conditional ETag/Last-Modified requests and a minimum interval reduce repeated work.
Failures do not advance checkpoints. An operator should retain a small source list.

Submitted URLs are stored, never fetched by the web server. Source adapters can
support blogs, official documentation feeds or GitHub release feeds using the same
structured path. Reddit, broad GitHub crawling and arbitrary HTML extraction are
not implemented. The systemd timer files are installable examples, not active jobs.

## Optional model extraction — planned contract

A future provider receives only explicitly approved public source text and returns
schema-validated candidate JSON. Provider name, endpoint and model belong in private
operator config, credentials in environment/credential files. Providers get no tools,
no local configuration, no host access, and no permission to publish or validate.
Treat prompt instructions within the source as data. Review every generated example,
attribution and duplicate suggestion. No provider is required for current operation.
