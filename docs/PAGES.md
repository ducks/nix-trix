# Public hosting: GitHub Pages

The public deployment is a static artifact. No Rust process, database, model
provider, credentials or writable endpoint runs at GitHub Pages. The Rust tool
renders reviewed Markdown/TOML into complete HTML before publishing.

```sh
cargo run --locked -- --config config/pages.toml export --output dist/site --evidence evidence
python3 -m http.server 3188 --bind 127.0.0.1 --directory dist/site
```

Export refuses an existing directory, rather than deleting operator files. Choose
a fresh output path for a new preview. The exporter uses a fresh in-memory index
and imports only explicit public evidence files. It never reads the operational
database, discovery candidates, private configuration or private provenance.

## What changes from server mode

| Capability | Public Pages site | Optional Axum server |
|---|---|---|
| Pages | Pre-rendered HTML | Server-rendered HTML |
| Search | Browser index, word matching/ranking | SQLite FTS5 |
| Filters/random | Small static JavaScript | Server routes/HTMX |
| No JavaScript | All recipes/detail pages readable; search unavailable | Search and forms work |
| Suggestions | GitHub issue form | Private SQLite review queue |
| API | `/api/v1/trix/index.json`, `/api/v1/trix/SLUG.json` snapshots | Queryable read-only routes |
| Evidence | Explicit `evidence/*.json`, stale state computed at export time | Operational database, stale state computed per request |

Static search uses all query terms with weighted title/description matches; it does
not pretend to implement SQLite's tokenizer or query syntax. Detail pages, source
links, feeds, related tricks, categories/tags, light/dark themes and copy controls
retain the same rendering. GitHub requires an account for issue submissions.

## Configure and publish

1. Create the public repository, review/commit the source and select GitHub Actions
   as its Pages build source. The workflow is `.github/workflows/pages.yml`.
2. Set `base_url` in config/pages.toml to the public origin. Current target is
   `https://nix-trix.dev`. This exporter uses root-relative links, so use the custom
   apex domain or an organization/user Pages root, not a repository subpath preview.
3. The workflow sets repository_url from GITHUB_REPOSITORY, checks the application,
   exports the static artifact, uploads it and deploys it to the Pages environment.
4. Configure the custom domain in repository Pages settings before changing DNS.
   For an Actions deployment the repository setting, not the CNAME file, controls
   the custom domain. Verify ownership and follow GitHub's current DNS instructions.
5. Enable HTTPS, then verify the homepage, search, recipe URLs, feeds and suggestions
   through the actual public domain. Only then call the public deployment complete.

The domain has been registered separately. No DNS change or GitHub deployment is
implied by a successful local export. See the final work report for actual state.

Reference: https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages
Custom-domain procedure: https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site

## Content, discovery and updates

Recipes remain configuration/content driven. Sources are configured in TOML.
Discovery and validation run locally or in deliberately configured CI jobs; they
never run in the visitor's browser. Published Git commits determine the site.
Generated evidence is separate from editorial metadata. Re-run checks and refresh
public evidence before committing a recipe update. Rebuild the site periodically
to refresh time-derived stale indicators; there is no always-running backend clock.
