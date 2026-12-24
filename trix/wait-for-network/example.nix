{ pkgs, ... }: {
  systemd.services.link-probe = {
    wantedBy = [ "multi-user.target" ];
    wants = [ "network-online.target" ];
    after = [ "network-online.target" ];
    serviceConfig = {
      Type = "oneshot";
      DynamicUser = true;
      ExecStart = "${pkgs.curl}/bin/curl -fsS --retry 2 --max-time 5 -o /dev/null https://example.org/";
    };
  };
}
