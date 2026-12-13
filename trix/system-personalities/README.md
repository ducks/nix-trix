## Why it is useful
A specialisation inherits the base configuration and applies a focused override. This example adds a rescue toolbox as an alternate generation personality.

## How to use it
Import this module into a NixOS configuration and rebuild with `switch`. The `rescue-tools` specialisation becomes available through the generated boot entries. It adds diagnostics without duplicating your whole system configuration.

Options merge using normal module semantics. Use priorities deliberately when an alternative must replace a base value. Bootloader support and hardware-sensitive differences need real-machine testing.
