# Recipe schema v1

Each immediate directory under `trix/` is one published recipe. Required files:
`metadata.toml`, `README.md`, and the file named by `example`. An optional `test`
names one test file. Files must be plain filenames, UTF-8, at most 256 KiB and
not symlinks. Directory and slug must agree. Stable IDs must be unique.

The authoritative typed schema is `src/catalogue.rs::Metadata`. Unknown fields
are rejected, so schema changes require deliberate versioning.

| Fields | Type / meaning |
|---|---|
| schema_version | Integer, currently 1 |
| id, slug | Lowercase ASCII letters, digits and hyphens; 1–80 characters |
| title, description, problem | Nonempty editorial text |
| category, tags | Category string and array of tag strings |
| difficulty | beginner, intermediate, advanced |
| platforms | Nonempty array of intended Nix systems; support claims need evidence |
| nix_compatibility, nixpkgs_compatibility | Human-readable constraints; not automatically solved version ranges |
| nixos_required, flakes_required | Booleans |
| prerequisites | Array of independent setup requirements |
| source_urls, source_authors | Public HTTP(S) references and credited documentation/project authors |
| origin | documentation-derived, configuration-inspired or another reviewed provenance classification |
| discovered, published | ISO calendar dates, quoted TOML strings |
| related | Existing recipe slugs; dangling references rejected |
| validation_method | manual, parse, eval, build, shell, flake or vm; describes intended method, not a result |
| validation_plan | Concrete scope and procedure |
| license, source_license | License of this original content and source-use notes |
| example, test | Plain filename; test optional |
| featured | Editorial selection boolean |

Examples are independently written. Source authors credit the cited documentation;
they are not asserted to be the original inventor or endorsers. Private provenance
must never appear in these fields. Only generalized paths and reserved example
domains belong in public examples.

## Generated evidence

SQLite `validations` is append-only through the application interface. Each record
contains status, method, checked_at (RFC3339), content_hash (SHA-256), environment
and summary. Hash input is the length-prefixed raw bytes of metadata, README,
example and test (empty bytes if absent), in that order. Editorial edits therefore
invalidate old evidence. Evidence expires after `stale_days` (default 90).

The latest run determines displayed status. Syntax-only success is Untested.
Evaluation passed does not establish runtime correctness. Build passed establishes
artifact creation only. Verified requires runtime assertions; manually verified
requires a dated human procedure and environment. Failed reports an attempted
check failure. Stale reflects changed content or aged evidence.

The index stores complete recipe JSON and an FTS5 text projection. All recipes
are loaded and validated before a transaction replaces the projection. Review,
checkpoints and validation rows are preserved. Evidence exports can be imported
using `nix-trix import-validation SLUG FILE`; only a trusted editor should do this.
There is no public evidence-write API and imports are not cryptographically attested.
