{
  self,
  pkgs,
  home-manager,
}:
let
  configuration = home-manager.lib.homeManagerConfiguration {
    inherit pkgs;
    modules = [
      self.homeModules.default
      {
        home = {
          username = "test";
          homeDirectory = "/home/test";
          stateVersion = "26.11";
        };
        devFlow = {
          root = {
            p = {
              path = "/home/test/p";
              state_root = "/home/test/p/llm-state";
            };
            dev.path = "/home/test/dev";
          };
          repo = {
            bare = {
              layout = "bare";
              link."AGENTS.md" = pkgs.writeText "agents.md" "agents\n";
            };
            plain.layout = "plain";
          };
        };
      }
    ];
  };
in
pkgs.runCommand "module-check" { } ''
  home=${configuration.activationPackage}/home-files
  mkdir -p "$TMPDIR/home"
  HOME="$TMPDIR/home" XDG_CONFIG_HOME="$home/.config" XDG_RUNTIME_DIR= \
    ${configuration.activationPackage}/home-path/bin/dev-flow view
  ${pkgs.jq}/bin/jq -e '[.root[].name] | sort == ["dev", "p"]' \
    "$home/.config/dev-flow/repo-list.json"
  touch $out
''
