let
  pkgs = import <nixpkgs> {};
  lib = pkgs.lib;
  peers = import ./example.nix;
  ids = { desk = "A"; lap = "B"; lab = "C"; };
  result = peers "desk" ids;
in
assert result.devices.lap.id == "B";
assert !(result.devices ? desk);
assert result.folders.notes.devices == [ "lab" "lap" ];
assert !(builtins.tryEval (peers "unknown" ids)).success;
true
