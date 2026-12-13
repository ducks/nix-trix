## Why it is useful
A NixOS test boots a VM and runs assertions against the actual machine. It catches integration failures that evaluation and package builds cannot.

## How to use it
Save this as `test.nix` and run `nix-build test.nix` on a Linux builder with virtualization available. The test starts nginx and asserts that its response contains the expected marker.

The test covers one machine and one HTTP response. It does not establish production readiness, external networking, or hardware compatibility. Pin Nixpkgs before using this in CI; VM tests consume more memory and time than evaluation checks.
