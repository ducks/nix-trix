## Why it is useful
A targeted lock update makes dependency changes easier to review. Nix 2.19 and later accept input names as positional arguments to `nix flake update`.

## How to use it
Run the commands from your flake directory. Inspect the lock diff before running the project checks. Dependencies reachable from the selected input may also change; “one input” does not promise a one-line diff.

On older Nix releases, the corresponding command was `nix flake lock --update-input nixpkgs`. Use the spelling supported by your installed version.
