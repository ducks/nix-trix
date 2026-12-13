## Why it is useful
The `test` action activates the configuration but does not install it as the boot default. It is useful for trying a change before committing to `switch`.

## How to use it
From a trusted system flake, replace `demo` with your configuration name and run the example. Check the affected service before deciding whether to run `nixos-rebuild switch --flake .#demo`.

This changes the live machine. It is not a dry run, transaction rollback, or protection against losing SSH access. A reboot returns to the existing boot default, but application state changes can persist. Test remote-network changes with an independent recovery path.
