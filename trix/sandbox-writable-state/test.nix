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
  service = system.config.systemd.services.field-note;
in
assert service.serviceConfig.StateDirectory == "field-note";
assert service.serviceConfig.ProtectSystem == "strict";
assert service.serviceConfig.DynamicUser;
assert service.serviceConfig.NoNewPrivileges;
assert builtins.elem "multi-user.target" service.wantedBy;
true
