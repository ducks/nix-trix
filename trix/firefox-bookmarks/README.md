## Why it is useful

Firefox can seed bookmarks through its enterprise policy interface. You can keep the shared destinations in version control while users continue to manage personal bookmarks.

## How to use it

Import the module, change the destinations and rebuild. Fully quit Firefox before reopening the NixOS package. Use a fresh test profile to distinguish the policy from synced bookmarks. Bookmarks are editable, so this is a starting set for users.

## Check your work

Open about:policies and inspect Active and Errors. In the bookmarks library, find the Nix references folder and open both entries.
