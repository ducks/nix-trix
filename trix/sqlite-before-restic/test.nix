let
  pkgs = import <nixpkgs> {};
  system = import (pkgs.path + "/nixos/lib/eval-config.nix") {
    system = builtins.currentSystem;
    modules = [ ./example.nix ({ ... }: {
      boot.loader.grub.enable = false;
      fileSystems."/" = { device = "/dev/vda"; fsType = "ext4"; };
      system.stateVersion = "24.11";
    }) ];
  };
  job = system.config.services.restic.backups.field-guide;
in
assert job.paths == [ "/var/backup/field-guide" ];
assert job.timerConfig.Persistent;
assert builtins.hasAttr "restic-backups-field-guide" system.config.systemd.services;
assert job.backupPrepareCommand != "";
true
