let
  pkgs = import <nixpkgs> {};
in
pkgs.hello.overrideAttrs (old: {
  configureFlags = (old.configureFlags or []) ++ [ "--disable-nls" ];
})
