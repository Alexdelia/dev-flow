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
    root = lib.mapAttrsToList (name: root: {
      inherit name;
      inherit (root) path state_root;
    }) cfg.root;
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
    xdg.configFile."dev-flow/repo-list.json".text = builtins.toJSON json;
    xdg.dataFile = dataFile;
    home.packages = [ cfg.package ];
  };
}
