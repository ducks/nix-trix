## Why it is useful
`--override-input` changes the input used for an invocation. It implies that the lock file is not written, which is useful for experiments you may discard.

## How to use it
Run this from a flake with an input named `nixpkgs` and a default package. The explicit no-write flag documents the intention. Replace the branch with a commit to record a reproducible experiment.

Overriding one input can invalidate assumptions in dependent inputs. A successful build does not prove the full project is compatible. Review and update the real lock only after the experiment passes its relevant tests.
