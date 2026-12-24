let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  system = import <nixpkgs/nixos/lib/eval-config.nix> {
    system = builtins.currentSystem;
    modules = [ ./example.nix { system.stateVersion = "24.11"; } ];
  };
  cfg = system.config;
  entries = cfg.programs.firefox.policies.Bookmarks;
in
assert builtins.length entries == 2;
assert builtins.all (e: e.Folder == "Nix references" && e.Placement == "menu") entries;
assert (builtins.head entries).URL == "https://nix.dev/";
true
