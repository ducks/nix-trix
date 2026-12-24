## Why it is useful

A lookup inside mapAttrs can fail long after the set is constructed. Attach a label at the lookup itself so the trace includes the key being evaluated. Use public labels because traces can end up in build logs.

## How to use it

Save the function as ports.nix. Run the command below. The missing port on west should produce a trace containing “Reading port for west”.

```sh
nix-instantiate --eval --strict --show-trace -E 'import ./ports.nix { east.port = 80; west = {}; }'
```

## Check your work

Change west = {} to west.port = 443 and run the command again. Expect both numbers. Without strict evaluation the bad field can remain unevaluated.
