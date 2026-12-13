#!/usr/bin/env nix-shell
#!nix-shell -i bash -p jq
jq -nr '{tool: "nix-shell", ready: true}'
