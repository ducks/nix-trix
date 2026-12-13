## Why it is useful
The REPL lets you navigate evaluated values instead of guessing from scattered module declarations. This is especially helpful for defaults, priorities and generated options.

## How to use it
From your configuration flake, run `nix repl`, then type the example lines at the prompt. Replace `demo` with an attribute from your `nixosConfigurations`.

`:lf` loads flake outputs. Inspect focused values rather than forcing the entire configuration. Evaluation can fetch inputs and import source code, so use a trusted checkout. This does not deploy or activate anything.
