## Why it is useful
`writeShellApplication` adds runtime tools to PATH and runs Bash syntax checking and ShellCheck during the build. Its default shell options include failure on errors, unset variables and pipeline failures.

## How to use it
Save the expression as `example.nix`, run `nix-build example.nix`, then `./result/bin/json-pretty input.json`. The explicit argument check gives a useful error when no file was supplied.

Runtime inputs are dependencies, not a sandbox. Existing PATH entries may still be inherited. The default Nixpkgs import is for an easy local trial; use the project's lock for reproducible packaging.
