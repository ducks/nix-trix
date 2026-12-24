## Why it is useful

Use the NixOS host name as the inventory key. The remaining keys provide both the device definitions and the names used in the folder. An assertion catches a misspelled host before it can inherit the entire list.

## How to use it

Save this function as peers.nix. In a NixOS module with config in scope, set services.syncthing.settings to the result of (import ./peers.nix) config.networking.hostName inventory. Supply inventory as an attribute set mapping host names to real, verified device ID strings. Enable Syncthing separately and prepare /srv/notes for its service user.

## Check your work

Evaluate the function for each host. Check that its own name is absent, then use an empty test folder on two machines before sharing real files. Review existing device and folder override settings first.
