let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  system = import <nixpkgs/nixos/lib/eval-config.nix> {
    system = builtins.currentSystem;
    modules = [ ./example.nix { system.stateVersion = "24.11"; } ];
  };
  cfg = system.config;
  unit = cfg.systemd.services.catalog-probe.serviceConfig;
in
assert unit.DynamicUser;
assert unit.LoadCredential == "token:/run/secrets/catalog-token";
assert lib.hasSuffix " -s %d/token" unit.ExecStart;
true
