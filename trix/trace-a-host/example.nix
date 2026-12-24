hosts:
builtins.mapAttrs (name: host:
  builtins.addErrorContext "Reading port for ${name}" host.port
) hosts
