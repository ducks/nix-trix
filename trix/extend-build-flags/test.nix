let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  result = import ./example.nix;
in
assert result.configureFlags == (pkgs.hello.configureFlags or []) ++ [ "--disable-nls" ];
assert result.pname == pkgs.hello.pname;
true
