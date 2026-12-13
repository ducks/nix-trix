## Why it is useful
Nixpkgs revisions identify a whole package set. Selecting an older revision leaves your current system profile alone and makes a regression experiment easier to repeat.

## How to use it
This reference uses the example revision documented in the Nix manual. Run `hello --version`, then compare with `nix run nixpkgs#hello -- --version`. Replace the revision with a reviewed commit containing the package you need.

A revision pins source definitions, not guaranteed availability of old binaries. Old revisions can require local builds and may contain known vulnerabilities. Historical package versions are for controlled diagnosis, not an automatic security workaround.
