let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  system = import <nixpkgs/nixos/lib/eval-config.nix> {
    system = builtins.currentSystem;
    modules = [ ./example.nix { system.stateVersion = "24.11"; } ];
  };
  cfg = system.config;
  desktop = system.extendModules {
    modules = [ { services.desktopManager.gnome.enable = true; } ];
  };
  names = map lib.getName desktop.config.environment.systemPackages;
in
assert builtins.elem "gnome-shell" names;
assert !(builtins.elem "gnome-tour" names);
true
