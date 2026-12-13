nix build .#default \
  --override-input nixpkgs github:NixOS/nixpkgs/nixos-unstable \
  --no-write-lock-file
