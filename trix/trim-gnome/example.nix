{ pkgs, ... }: {
  environment.gnome.excludePackages = [ pkgs.gnome-tour ];
}
