## Why it is useful

A built package can survive garbage collection even when the expressions used to build it disappear. An explicit reference from the system closure keeps the selected source reachable while that generation is rooted.

## How to use it

Import the module and build a generation while connected. Each retained revision can consume additional space. This covers the active package set only. Other flake inputs, build tools and downloads may still be missing when you disconnect.

## Check your work

Run nix-store -qR ./result after nixos-rebuild build and look for the exact source path used by the package set. Try the intended offline operation before travelling.
