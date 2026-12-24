let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  result = import ./example.nix;
in
assert result.shallow;
assert !result.deep;
true
