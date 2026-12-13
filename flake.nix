{
  description = "nix-trix — Declarative mischief.";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/e713fda5ec9fad59317d86214b1ee646a11896ea";
  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      each = nixpkgs.lib.genAttrs systems;
    in {
      packages = each (system: let pkgs = import nixpkgs { inherit system; }; in {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "nix-trix";
          version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
          src = pkgs.lib.cleanSourceWith {
            src = ./.;
            filter = path: type: !(builtins.elem (baseNameOf path) [ "target" "var" "dist" "artifacts" ".git" "__pycache__" "node_modules" "local.toml" "production.toml" ".env" ]);
          };
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.python3 pkgs.pkg-config ];
          buildInputs = [ pkgs.sqlite ];
          postInstall = ''
            mkdir -p $out/share/nix-trix
            cp -r trix config docs evidence $out/share/nix-trix/
          '';
        };
      });
      devShells = each (system: let pkgs = import nixpkgs { inherit system; }; in {
        default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rustfmt clippy gcc gnumake python3 sqlite git nix bubblewrap ];
        };
      });
      checks = each (system: { application = self.packages.${system}.default; });
      apps = each (system: { default = { type = "app"; program = "${self.packages.${system}.default}/bin/nix-trix"; }; });
      nixosModules.default = import ./deploy/module.nix;
    };
}
