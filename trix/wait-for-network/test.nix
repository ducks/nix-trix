let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  system = import <nixpkgs/nixos/lib/eval-config.nix> {
    system = builtins.currentSystem;
    modules = [ ./example.nix { system.stateVersion = "24.11"; } ];
  };
  cfg = system.config;
  unit = cfg.systemd.services.link-probe;
in
assert builtins.elem "network-online.target" unit.wants;
assert builtins.elem "network-online.target" unit.after;
assert builtins.elem "multi-user.target" unit.wantedBy;
assert unit.serviceConfig.Type == "oneshot";
true
