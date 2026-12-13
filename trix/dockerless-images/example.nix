{ pkgs ? import <nixpkgs> { system = "x86_64-linux"; } }:
pkgs.dockerTools.buildLayeredImage {
  name = "nix-trix-hello";
  tag = "demo";
  contents = [ pkgs.hello ];
  config = {
    Cmd = [ "${pkgs.hello}/bin/hello" ];
    User = "65534:65534";
  };
}
