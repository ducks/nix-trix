let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  system = import <nixpkgs/nixos/lib/eval-config.nix> {
    system = builtins.currentSystem;
    modules = [ ./example.nix { system.stateVersion = "24.11"; } ];
  };
  cfg = system.config;
  unit = cfg.systemd.services.calibre-server;
  server = cfg.services.calibre-server;
in
assert server.host == "127.0.0.1" && !server.openFirewall;
assert server.libraries == [ "/srv/books" ];
assert unit.unitConfig.ConditionPathExists == "/srv/books/metadata.db";
assert lib.hasInfix "/srv/books" unit.serviceConfig.ExecStart;
true
