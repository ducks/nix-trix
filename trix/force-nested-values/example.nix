let
  data = { ports = [ 80 (throw "missing TLS port") ]; };
in {
  shallow = (builtins.tryEval data).success;
  deep = (builtins.tryEval (builtins.deepSeq data true)).success;
}
