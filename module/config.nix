{
  config,
  lib,
  ...
}:
let
  cfg = config.devFlow;
  linkSource =
    source: if lib.isDerivation source then source else config.lib.file.mkOutOfStoreSymlink source;
  json = {
    version = 1;
    root = lib.mapAttrsToList (
      name: root:
      {
        inherit name;
        inherit (root) path state_root default;
      }
      // lib.optionalAttrs (root.plan != null) { inherit (root) plan; }
      // lib.optionalAttrs (root.section != null) { inherit (root) section; }
      // lib.optionalAttrs (root.column != null) { inherit (root) column; }
    ) cfg.root;
    repo = lib.mapAttrs (_: repo: {
      inherit (repo)
        layout
        default_branch
        seed
        prune
        hook
        hook_route
        ;
      link = lib.mapAttrs (_: toString) repo.link;
    }) cfg.repo;
  };
  dataFile = lib.concatMapAttrs (
    name: repo:
    lib.mapAttrs' (
      relative: source:
      lib.nameValuePair "dev-flow/worktree-link/${name}/${relative}" {
        source = linkSource source;
      }
    ) repo.link
  ) cfg.repo;
in
{
  config = {
    assertions = [
      {
        assertion = builtins.length (lib.filter (root: root.default) (lib.attrValues cfg.root)) <= 1;
        message = "devFlow.root.<name>.default: at most one root may set `default = true`";
      }
    ];
    xdg.configFile."dev-flow/repo-list.json".text = builtins.toJSON json;
    xdg.dataFile = dataFile;
    home.packages = [ cfg.package ];
  };
}
