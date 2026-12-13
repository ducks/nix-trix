## Why it is useful
A temporary shell is a low-friction way to try tools or run a one-off task. `--command` scopes their PATH entries to one process and its children.

## How to use it
Run the example in a terminal. It prints `ready` using jq. Remove `--command …` to enter an interactive shell containing both tools.

This does not create a security sandbox or clear your environment. Store paths remain on disk until garbage collection. The registry's `nixpkgs` reference can move; use a revision when reproducibility matters.
