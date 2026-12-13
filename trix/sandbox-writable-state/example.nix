{ pkgs, ... }: {
  systemd.services.field-note = {
    wantedBy = [ "multi-user.target" ];
    serviceConfig = {
      Type = "oneshot";
      DynamicUser = true;
      StateDirectory = "field-note";
      StateDirectoryMode = "0700";
      ProtectSystem = "strict";
      ProtectHome = true;
      PrivateTmp = true;
      NoNewPrivileges = true;
    };
    script = ''
      ${pkgs.coreutils}/bin/printf 'ready\n' > "$STATE_DIRECTORY/note"
    '';
  };
}
