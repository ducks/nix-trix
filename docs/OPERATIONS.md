# Deploy and operate

The selected public host is GitHub Pages; follow docs/PAGES.md. The server
deployments below remain optional alternatives and local curation interfaces.

## Binary

Run `make build`. Copy the binary, `trix/` and a reviewed site config to an application
directory. Set `base_url` to the externally visible origin (no trailing slash),
`bind` to a loopback address behind your TLS proxy, `content` to the reviewed content,
and `database` to an operator-owned writable path. Configure `repository_url` after
the public GitHub repository exists. No rebuild is needed for config changes.

```sh
./nix-trix --config config/production.toml serve
curl --fail http://127.0.0.1:3187/healthz
```

The service handles SIGINT/SIGTERM gracefully. Startup is fail-fast: invalid content,
missing files or database errors stop the process before it listens. Request errors
are logged to stderr without returning their details to clients.

## NixOS

The pinned flake exposes `packages.<system>.default`, `devShells.<system>.default`,
`apps.<system>.default`, `checks.<system>.application` and `nixosModules.default`.
Supported package targets are x86_64-linux and aarch64-linux; only this environment's
platform is locally exercised. Import the module and set:

```nix
services.nix-trix = {
  enable = true;
  package = inputs.nix-trix.packages.${pkgs.system}.default;
  baseUrl = "https://trix.example.org";
};
```

The module declares persistent state and a hardened service; it does not invent DNS,
open firewall ports or configure a reverse proxy. Put HTTPS routing in your host's
existing proxy configuration. No deployment to an existing host has been performed.

## Docker alternative

`docker compose up --build` binds 127.0.0.1:3187 and persists SQLite in an owned named
volume. Configure the public base URL by mounting a production TOML file at
`/app/config/site.toml`. The runtime is non-root, read-only except state, drops
capabilities, and has process/memory limits. The image requires registry access
and was not assumed to be available locally. Docker base tags are versioned but
not digest-pinned; the Nix flake and Cargo locks are the reproducibility path.
Do not mount a Docker socket or credentials into the web container.

## State, backups, upgrades and rollback

Git owns recipes. SQLite contains a rebuildable index plus non-rebuildable review
and validation history. Back up the complete database using SQLite's online backup
operation; copying only a live main file can omit WAL data. Protect backups and
restore to a separate path to verify integrity before relying on them.

For rollout: back up SQLite, prepare an immutable binary/content bundle, run the
checks, start it on an alternate loopback port, verify `/healthz`, search and detail,
then change proxy routing. For rollback restore the earlier binary/content/config;
reindexing runs on startup. Future destructive schema migrations must supply a
database backup/restore plan. Current schema only creates additive tables.

## Discovery and validation

Install the example discovery service/timer only after editing its user, working
directory and config paths. It creates pending candidates, never published content.
No recurring task has been enabled by this work. Feed failures appear in the digest.
Use a separate operator workflow for validation; the web process cannot run checks.

`scripts/verify.py` supports isolated parse, explicit evaluation assertions and
shell tests on Linux. It uses an empty environment, private PID/user/network/mount
namespaces, no capabilities, only the selected recipe and public runtime files,
an allowlisted Nix executable closure, optional reviewed Nixpkgs, and temporary
scratch space. Time, address-space, file-size, descriptor and process limits apply.
It never mounts home directories, `/run`, host `/etc`, the whole store or daemon
sockets. A missing namespace capability is a runner failure, not host fallback.

Bubblewrap shares the host kernel and per-process limits are not a total VM quota.
Hostile third-party build/VM execution therefore belongs on dedicated disposable
workers with cgroup and disk quotas. Build/flake/VM worker orchestration is planned;
the current runner deliberately does not offer those modes. Its shell mode can
record Verified only for the assertions in the checked-in test. Human import can
record build/manual/VM evidence with explicit scope and environment.

## Troubleshooting

- Port busy: change `bind` and `base_url` together in a local config.
- FTS5 unavailable: the Rust server bundles SQLite; Python operator tools need an
  FTS-enabled SQLite only for setup/index interaction.
- Empty catalogue/schema error: fix the offending recipe; the previous index remains.
- Sandbox `Operation not permitted`: run on a host allowing unprivileged namespaces;
  never disable isolation to make a recipe pass.
- No source entries: inspect `make digest`; robots, rate limits and network errors
  intentionally stop progress rather than silently bypass restrictions.
- No recently verified entries: expected until runtime/manual evidence is recorded.
