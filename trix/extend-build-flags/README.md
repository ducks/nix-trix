## Why it is useful

The override function receives the previous attributes. Start with their flag list, using an empty list when the attribute is absent. The result is a separate derivation you can try before using it in a profile.

## How to use it

Save this expression as example.nix. With nixpkgs on your Nix search path, run nix-build example.nix and then ./result/bin/hello. This example disables native language support for GNU Hello. Only use flags supported by the selected build system.

## Check your work

Check the configure log for --disable-nls and inspect result/share for translation catalogues. If the package already sets an opposing flag, resolve the conflict explicitly before appending.
