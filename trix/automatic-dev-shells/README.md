## Why it is useful
nix-direnv integrates Nix shells with direnv and caches the environment. After a reviewed `.envrc` is allowed, entering and leaving the directory updates your shell environment.

## How to use it
First install direnv and nix-direnv using the upstream instructions for your shell. Put `use flake` in `.envrc` next to a flake exposing a default development shell. Review both files and run `direnv allow`.

For a `shell.nix` project, use `use nix` instead. An `.envrc` is executable code, so never approve an unfamiliar checkout blindly. The cached shell can retain store paths; use nix-direnv's documented cleanup and reload procedures.
