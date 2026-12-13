## Why it is useful
systemd automatically makes a declared state directory writable inside a `ProtectSystem=strict` service. You can avoid a broad writable exception and let systemd create the directory with the correct ownership.

## How to use it
Import this module into a disposable NixOS configuration. After rebuilding, inspect `journalctl -u field-note` and `/var/lib/field-note/note`. The oneshot writes a marker as a dynamic user.

`StateDirectory` persists after the unit stops; it is not disposable scratch space. Filesystem restrictions are not a complete security sandbox. Check the unit's actual restrictions on the target system.

## Where it came from
Independently generalized from local service configurations using state directories and systemd hardening. Private service names, commands and paths were not copied. The underlying systemd capability is established, not claimed as a new invention.
