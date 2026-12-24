{
  programs.firefox = {
    enable = true;
    policies.Bookmarks = map (site: site // {
      Folder = "Nix references";
      Placement = "menu";
    }) [
      { Title = "Nix tutorials"; URL = "https://nix.dev/"; }
      { Title = "Package search"; URL = "https://search.nixos.org/packages"; }
    ];
  };
}
