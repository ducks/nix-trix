## Why it is useful

Reading a secret with builtins.readFile while generating a script can put its contents in the store. A quoted runtime filename lets systemd load the bytes when the unit starts.

## How to use it

Provision a nonempty root-only file at /run/secrets/catalog-token through your secret manager. Import the module. The probe only checks the file size. For a real client, pass the credential filename to its token-file option. Keep the source path a string and never print the token.

## Check your work

Start catalog-probe.service with a dummy credential. Check the exit status with systemctl status. Rotate the file and start the unit again to load the replacement.
