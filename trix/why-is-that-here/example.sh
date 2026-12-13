hello_path=$(nix build nixpkgs#hello --no-link --print-out-paths)
libc_path=$(nix build nixpkgs#glibc --no-link --print-out-paths)
nix why-depends "$hello_path" "$libc_path"
