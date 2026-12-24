{ pkgs, ... }: {
  system.extraDependencies = [ pkgs.path ];
}
