## Why it is useful
`dockerTools.buildLayeredImage` puts the runtime closure in image layers. The image build itself does not require a Docker daemon.

## How to use it
Save this as `example.nix`, run `nix-build example.nix`, then load it using `docker load < result`. Run `docker run --rm nix-trix-hello:demo` to exercise the entry point.

Building the archive does not prove the container runs. Use a Linux builder, pin Nixpkgs, and test with your target runtime. There is no interactive shell unless you include one; the application command uses its store path.
