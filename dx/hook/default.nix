{
  git-hooks,
  pkgs,
  src,
  treefmt,
  extraHook ? { },
  exclude ? [ ],
}:
let
  inherit (pkgs) lib;
  policy = import ./policy.nix { inherit pkgs; };
  restage = import ./restage { inherit pkgs; };
  policyHook = name: script: {
    enable = true;
    inherit name;
    entry = lib.getExe script;
    types = [ "text" ];
    excludes = exclude;
  };
  policyHookSet = lib.mapAttrs policyHook policy;
  builtinHook = policyHookSet // {
    no-node = policyHookSet.no-node // {
      types = [ "file" ];
    };

    typos.enable = true;

    shellcheck = {
      enable = true;
      files = "\\.(sh|bash)$";
      args = [
        "--shell=bash"
        "--enable=all"
      ];
    };

    deadnix.enable = true;

    statix = {
      enable = true;
      settings.format = "stderr";
    };
  };
  formatterHook =
    { config, ... }:
    let
      followsTreefmt = name: name != "treefmt" && !(lib.elem "treefmt" config.hooks.${name}.before);
    in
    {
      hooks.treefmt = {
        enable = true;
        packageOverrides.treefmt = treefmt;
        entry = lib.mkForce "${lib.getExe restage} ${lib.getExe treefmt} --no-cache";
        require_serial = true;
        before = lib.filter followsTreefmt (lib.attrNames config.hooks);
      };
    };
in
git-hooks.lib.${pkgs.stdenv.hostPlatform.system}.run {
  inherit src;
  package = pkgs.prek;
  imports = [
    formatterHook
    { hooks = builtinHook; }
    { hooks = extraHook; }
  ];
}
