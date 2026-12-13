# Visual workflow

Start the real app with `make serve`. Install the optional Node development tools with `npm ci`, run
`npx playwright install chromium`, then
`make screenshots`. Override the preview origin with `NIX_TRIX_PREVIEW`.

The script exercises HTMX search, theme persistence, no-JS search, detail navigation,
and narrow-layout overflow. Captures go to ignored `artifacts/`. Inspect the actual
images for typography, code readability, clipping, focus and contrast before
accepting changes. These are captures plus behavior assertions, not pixel-diff tests.

The design uses system sans text, monospace metadata, a lime asterisk/braces mark,
muted olive surfaces, compact field-guide cards and a persistent light theme. No
third-party font requests, tracking pixels, illustration generation or animation.
