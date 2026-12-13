## Why it is useful
A repository can expose packages and applications directly to Nix. `nix run` selects an app or a package's main executable.

## How to use it
The example runs GNU hello from the Nixpkgs GitHub repository. `--` separates application arguments from Nix arguments. Use `nix flake show github:OWNER/REPO` to inspect a trusted project's outputs; not every repository is a flake.

Review unfamiliar repositories before evaluating or running them. A flake build sandbox does not sandbox the final application. Pin a commit for repeatable runs.
