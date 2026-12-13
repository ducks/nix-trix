{ pkgs ? import <nixpkgs> {} }:
pkgs.writeShellApplication {
  name = "json-pretty";
  runtimeInputs = [ pkgs.jq ];
  text = ''
    if [ "$#" -ne 1 ]; then
      echo "usage: json-pretty FILE" >&2
      exit 2
    fi
    jq . "$1"
  '';
}
