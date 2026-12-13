{ pkgs, ... }: {
  services.restic.backups.field-guide = {
    repository = "/srv/restic/field-guide";
    passwordFile = "/run/secrets/restic-password";
    paths = [ "/var/backup/field-guide" ];
    timerConfig = { OnCalendar = "daily"; Persistent = true; };
    backupPrepareCommand = ''
      set -eu
      ${pkgs.coreutils}/bin/install -d -m 0700 /var/backup/field-guide
      ${pkgs.coreutils}/bin/rm -f /var/backup/field-guide/database.next
      ${pkgs.sqlite}/bin/sqlite3 /var/lib/field-guide/database.sqlite \
        ".timeout 5000" \
        ".backup /var/backup/field-guide/database.next"
      ${pkgs.coreutils}/bin/mv /var/backup/field-guide/database.next \
        /var/backup/field-guide/database.sqlite
    '';
  };
}
