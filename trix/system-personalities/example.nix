{ pkgs, ... }: {
  specialisation.rescue-tools.configuration = {
    system.nixos.tags = [ "rescue-tools" ];
    environment.systemPackages = [ pkgs.strace pkgs.tcpdump ];
  };
}
