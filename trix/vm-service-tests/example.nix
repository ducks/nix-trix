{ pkgs ? import <nixpkgs> {} }:
pkgs.testers.runNixOSTest {
  name = "field-guide-http";
  nodes.machine = { pkgs, ... }: {
    services.nginx.enable = true;
    services.nginx.virtualHosts.localhost.locations."/".return =
      "200 'field-guide-ready'";
    environment.systemPackages = [ pkgs.curl ];
  };
  testScript = ''
    machine.start()
    machine.wait_for_unit("nginx.service")
    machine.wait_for_open_port(80)
    machine.succeed("curl --fail http://localhost | grep field-guide-ready")
  '';
}
