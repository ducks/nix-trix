## Why it is useful
A closure lists what is retained. `nix why-depends` explains a path through that graph and can identify references embedded in files.

## How to use it
The example builds two packages, captures their output paths, and asks whether hello retains glibc. It targets Linux; the concrete dependency graph varies by Nixpkgs revision.

For your own project, replace the first path with a build output and the second with the suspicious dependency. Add `--all` to inspect more paths. A build-time input need not survive as a runtime reference, so an absent path is informative too.
