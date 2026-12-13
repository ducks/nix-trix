# Research and seed disposition

Primary references were checked during the initial work on 2026-12-12/13. A source
reference supports a technique, not the correctness of our independently written
implementation. Runtime evidence is recorded separately. Inaccessible pages are
not treated as verified references.

## Existing projects and differentiation

- NixOS Search: package/option discovery, https://search.nixos.org/
- Noogle: function/API lookup and examples, https://noogle.dev/
- nix.dev: official tutorials and guides, including recipes, https://nix.dev/
- Official Wiki: community operational documentation, https://wiki.nixos.org/
- awesome-nix: curated resources/tools, https://github.com/nix-community/awesome-nix

These are complementary. nix-trix's unit is an actionable technique with a small
independent example, attribution and narrowly stated validation evidence. This is
not a claim that no other recipe collections exist. General tips and videos also
cover several seed ideas; commonplace techniques are labeled accordingly.

## All 25 requested candidates

| # | Candidate | Decision and primary reference |
|---|---|---|
| 1 | Temporary packages | Included as temporary-toolbox; common, useful entry point. https://releases.nixos.org/nix/nix-2.18.0/manual/command-ref/new-cli/nix3-shell.html |
| 2 | GitHub apps | Included as github-apps; requires trusted flake/app output. https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-run.html |
| 3 | Historical packages | Included as package-time-travel; source revision example, old binaries not assured. https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-flake.html |
| 4 | Nix shebangs | Included as self-contained-scripts; default search path is explicitly unpinned. https://nix.dev/tutorials/first-steps/reproducible-scripts |
| 5 | Dev environments | Included as project-toolbox; environment isolation is not a security sandbox. https://nixos.org/manual/nixpkgs/stable/#sec-pkgs-mkShell |
| 6 | why-depends | Included as why-is-that-here; Linux closure example. https://nix.dev/manual/nix/2.24/command-ref/new-cli/nix3-why-depends |
| 7 | nix-du | Research retained, not published: needs graph renderer/GC-root reproduction and a useful small fixture. https://github.com/symphorien/nix-du |
| 8 | nix-tree | Research retained: needs an interactive closure-navigation example and current UI validation. https://github.com/utdemir/nix-tree |
| 9 | nvd | Held: initial guessed repository links were not accessible; confirm upstream and executable usage before publication. Homepage discovered through package metadata: https://khumba.net/projects/nvd |
| 10 | nix-output-monitor | Research retained: upstream is maralorn, not the initially assumed namespace; needs a real build-output demonstration. https://github.com/maralorn/nix-output-monitor |
| 11 | Override inputs | Included as override-one-input. https://nix.dev/manual/nix/2.24/command-ref/new-cli/nix3-flake-update |
| 12 | follows | Included as shared-flake-inputs; alignment can break dependency compatibility. https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-flake.html |
| 13 | Single input update | Included as update-one-input; positional syntax requires Nix 2.19+. https://nix.dev/manual/nix/2.24/command-ref/new-cli/nix3-flake-update |
| 14 | REPL configuration | Included as repl-system-inspection. https://nix.dev/manual/nix/2.24/command-ref/new-cli/nix3-repl |
| 15 | Non-flake inputs | Included as nonflake-inputs; no claim that upstream code is safe. https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-flake.html |
| 16 | Test activation | Included as test-without-boot-default; explicitly changes live state. https://wiki.nixos.org/wiki/Nixos-rebuild |
| 17 | Disposable configuration VM | Research retained: needs a runnable complete flake and boot/login fixture. https://nix.dev/tutorials/nixos/nixos-configuration-on-vm.html |
| 18 | Specialisations | Included as system-personalities. https://wiki.nixos.org/wiki/Specialisation |
| 19 | Remote rebuild | Research retained: SSH, sudo and recovery assumptions need a disposable two-machine test. https://wiki.nixos.org/wiki/Nixos-rebuild |
| 20 | VM integration tests | Included as vm-service-tests, explicitly unexecuted. https://nix.dev/tutorials/nixos/integration-testing-using-virtual-machines |
| 21 | writeShellApplication | Included as shell-applications. https://nixos.org/manual/nixpkgs/stable/#trivial-builder-writeShellApplication |
| 22 | Dockerless images | Included as dockerless-images; build and runtime evidence separate. https://nixos.org/manual/nixpkgs/stable/#sec-pkgs-dockerTools |
| 23 | Distributed builds | Research retained: builder trust and supported system features need real SSH validation. https://nix.dev/tutorials/nixos/distributed-builds-setup |
| 24 | Impermanence | Research retained: destructive storage assumptions make a short generic module misleading; needs a boot/reboot persistence VM. https://github.com/nix-community/impermanence |
| 25 | nix-direnv | Included as automatic-dev-shells; explicit .envrc approval. https://github.com/nix-community/nix-direnv |

## Local-pattern additions

`sandbox-writable-state` generalizes observed service hardening/state-directory
composition. `sqlite-before-restic` generalizes live SQLite snapshot preparation.
Both examples are new, with generic identifiers and no private source locations.
Equivalent mechanisms exist in systemd/SQLite/NixOS; these are original adaptations,
not claims of invention. The actual source locations, structural line matches,
private commit history and privacy assessment remain outside this repository.

Primary mechanism references:
https://www.freedesktop.org/software/systemd/man/256/systemd.exec.html
https://www.sqlite.org/backup.html
https://github.com/NixOS/nixpkgs/blob/master/nixos/modules/services/backup/restic.nix

## Licensing and verification limits

Public references are links and independently summarized ideas. No articles,
discussion bodies or configuration implementations were copied. Original examples
are MIT. Remote feed intake preserves title/URL metadata only and requires per-item
license review before adaptation. Hardware-specific local findings were deferred.
