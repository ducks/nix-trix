let
  library = "/srv/books";
in {
  services.calibre-server = {
    enable = true;
    host = "127.0.0.1";
    port = 8099;
    libraries = [ library ];
    openFirewall = false;
  };
  systemd.services.calibre-server.unitConfig.ConditionPathExists =
    "${library}/metadata.db";
}
