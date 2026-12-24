{ pkgs, ... }: {
  systemd.services.catalog-probe = {
    serviceConfig = {
      Type = "oneshot";
      DynamicUser = true;
      LoadCredential = "token:/run/secrets/catalog-token";
      ExecStart = "${pkgs.coreutils}/bin/test -s %d/token";
    };
  };
}
