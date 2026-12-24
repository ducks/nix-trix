## Why it is useful

GNOME adds its own packages to the system profile. Its exclusion list lets you change those defaults without maintaining a copy of the desktop package list.

## How to use it

Import this module on a host that already uses GNOME. Add other optional packages one at a time. A package installed explicitly elsewhere can still appear, and exclusions do not remove libraries required by other programs.

## Check your work

Build a test generation and check whether result/sw/bin/gnome-tour exists. If it does, inspect other package lists before switching.
