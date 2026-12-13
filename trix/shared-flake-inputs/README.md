## Why it is useful
`follows` represents an edge in the input graph rather than another independent revision. It can simplify the graph and avoid evaluating several package sets.

## How to use it
Merge the inputs below into your flake. Run `nix flake lock`, inspect the diff, and run your checks. The empty outputs make this a complete minimal flake but intentionally expose no Home Manager configuration.

Input sharing is a compatibility decision. A dependency may rely on a particular Nixpkgs version; do not flatten every input automatically. This is a common pattern, not a guarantee of smaller runtime closures.
