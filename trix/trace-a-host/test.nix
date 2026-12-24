let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  ports = import ./example.nix;
  partial = ports { east.port = 80; west = throw "unavailable"; };
in
assert partial.east == 80;
assert !(builtins.tryEval partial.west).success;
assert ports { west.port = 443; } == { west = 443; };
true
