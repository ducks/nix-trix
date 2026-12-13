## Why it is useful
The `nix-shell` shebang brings an interpreter and dependencies along with the script. It is useful for small utilities that do not deserve their own package yet.

## How to use it
Save the example as `example.sh`, make it executable with `chmod +x example.sh`, and run `./example.sh`. The second line is interpreted by `nix-shell`; Python or Bash alone would ignore that dependency declaration.

This example uses the configured Nixpkgs search path and is not revision-pinned. For a shared production utility, use a pinned expression or package it with `writeShellApplication`. The shebang requires `nix-shell` on PATH.
