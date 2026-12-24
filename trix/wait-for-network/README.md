## Why it is useful

After orders units that are already in the boot transaction. Wants pulls in the target. The basic network.target is useful for shutdown ordering but says little about usable connections. The online target depends on the wait service provided by your network manager.

## How to use it

Import this module on a test machine with the appropriate wait-online service enabled. Replace the example URL with a small health endpoint you control. The probe discards the response. Its time limit applies to curl, and waiting for the target can add more time to boot.

## Check your work

Inspect systemd-analyze critical-chain link-probe.service and journalctl -u link-probe.service -b. Test an unreachable endpoint too. The target is a boot milestone and cannot guarantee DNS or ongoing connectivity.
