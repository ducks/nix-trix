{
  inputs.jq-source = {
    url = "github:jqlang/jq/jq-1.7.1";
    flake = false;
  };
  outputs = inputs: {
    sourceRevision = inputs.jq-source.rev;
  };
}
