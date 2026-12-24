host: inventory:
assert builtins.hasAttr host inventory;
let
  peers = builtins.removeAttrs inventory [ host ];
in {
  devices = builtins.mapAttrs (_: id: { inherit id; }) peers;
  folders.notes = {
    path = "/srv/notes";
    devices = builtins.attrNames peers;
  };
}
