{ config, lib, pkgs, ... }:
let
  cfg = config.services.nix-trix;
  format = pkgs.formats.toml {};
  site = format.generate "nix-trix-site.toml" {
    name = "nix-trix";
    tagline = "Declarative mischief.";
    description = "The good bits of Nix, collected.";
    base_url = cfg.baseUrl;
    bind = "127.0.0.1:${toString cfg.port}";
    database = "/var/lib/nix-trix/catalogue.sqlite";
    content = cfg.contentPath;
    project_url = "https://getmoist.dev/";
    repository_url = cfg.repositoryUrl;
    stale_days = cfg.staleDays;
  };
in {
  options.services.nix-trix = {
    enable = lib.mkEnableOption "nix-trix field guide";
    package = lib.mkOption { type = lib.types.package; description = "The nix-trix package from its flake."; };
    baseUrl = lib.mkOption { type = lib.types.str; example = "https://trix.example.org"; };
    port = lib.mkOption { type = lib.types.port; default = 3187; };
    contentPath = lib.mkOption { type = lib.types.str; default = "${cfg.package}/share/nix-trix/trix"; };
    repositoryUrl = lib.mkOption { type = lib.types.str; default = ""; };
    staleDays = lib.mkOption { type = lib.types.ints.positive; default = 90; };
  };
  config = lib.mkIf cfg.enable {
    systemd.services.nix-trix = {
      description = "nix-trix field guide";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      serviceConfig = {
        ExecStart = "${cfg.package}/bin/nix-trix --config ${site} serve";
        DynamicUser = true;
        StateDirectory = "nix-trix";
        StateDirectoryMode = "0700";
        UMask = "0077";
        Restart = "on-failure";
        RestartSec = 5;
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        RestrictAddressFamilies = [ "AF_INET" "AF_INET6" "AF_UNIX" ];
        MemoryMax = "512M";
        TasksMax = 64;
      };
    };
  };
}
