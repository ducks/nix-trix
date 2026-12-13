## Why it is useful
An input can be plain source data. `flake = false` skips flake output evaluation while still allowing Nix to record its revision and content hash in the lock file.

## How to use it
Save this as `flake.nix`, run `nix flake lock`, then evaluate `nix eval --raw .#sourceRevision`. The source path is available as `inputs.jq-source` inside outputs and can be passed to a derivation's `src`.

The tag is a useful starting reference; commit the generated lock to preserve the resolved content. A repository being non-flake does not make its code safe to execute.
