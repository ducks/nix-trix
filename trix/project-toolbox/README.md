## Why it is useful
`mkShell` declares development dependencies in the same language as builds. Its shell is a convenient workspace, not a container: your files and credentials remain accessible.

## How to use it
Save this as `shell.nix` and run `nix-shell`. Both `jq --version` and `rg --version` should work. `--pure` removes most inherited environment variables but is still not a security boundary.

The default argument makes this example easy to try. Replace `<nixpkgs>` with a pinned import, or expose the expression through a locked flake's `devShells`, before depending on identical versions.
