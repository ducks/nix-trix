## Why it is useful

A library includes a metadata.db file alongside the book directories. Pointing the server at a directory of loose ebooks leaves it without a catalogue. A systemd condition makes a missing database visible in the unit status.

## How to use it

Use the desktop application to prepare a library. Close it and copy the complete directory to /srv/books with suitable permissions for calibre-server. Keep it outside /home because the unit uses ProtectHome. This example assumes a trusted single-user machine. Other local users can reach the unauthenticated listener.

## Check your work

Start calibre-server.service and inspect systemctl status for a skipped condition. Visit http://127.0.0.1:8099 and open a known book. A file check alone cannot establish database integrity.
