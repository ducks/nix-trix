## Why it is useful
SQLite's backup operation reads a consistent database snapshot. Running it as a backup preparation step ensures the backup tool receives that snapshot rather than an arbitrary copy of a live file.

## How to use it
Import the module after replacing the example database, repository and password-file paths. Provision the restic repository and password separately. The prepare hook creates a private directory, writes a new snapshot, and atomically replaces the previous one only on success.

Back up the snapshot directory, not the live database in parallel. Test restoration into an isolated service before relying on the backup. Protect the password file outside the Nix store. This example uses a local restic repository to stay independently understandable; choose a separate failure domain for real backups.

## Where it came from
Independently adapted from local SQLite backup preparation hooks. No live database paths, repository locations, service identifiers or credentials were retained.
