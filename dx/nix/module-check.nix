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
              path = "/tmp";
              state_root = "/home/test/p/llm-state";
              default = true;
              plan = {
                source = "worktree";
                progress_file = "{folder}-PROGRESS.md";
                question_file = "{folder}-QUESTION.md";
              };
              section = [
                {
                  name = "needs you";
                  tone = "attention";
                  when = [
                    {
                      wait = "user";
                      "git.unpushed" = ">0";
                    }
                    {
                      session = [
                        "waiting"
                        "working"
                      ];
                    }
                  ];
                  hint = "open {worktree}";
                }
                {
                  name = "stalled";
                  tone = "muted";
                  when = [ ];
                }
              ];
              column = [
                "status"
                "git.dirty"
                "git.upstream"
                "next"
              ];
            };
            dev.path = "/tmp";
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
  ${pkgs.jq}/bin/jq -e '
    (.root[] | select(.name == "p")) as $p
    | $p.default == true
      and $p.plan.source == "worktree"
      and $p.plan.progress_file == "{folder}-PROGRESS.md"
      and $p.plan.question_file == "{folder}-QUESTION.md"
      and ($p.section | length) == 2
      and $p.section[0].tone == "attention"
      and $p.section[0].when[0].wait == "user"
      and $p.section[0].when[0]["git.unpushed"] == ">0"
      and $p.section[0].when[1].session == ["waiting", "working"]
      and $p.section[0].hint == "open {worktree}"
      and $p.column == ["status", "git.dirty", "git.upstream", "next"]
  ' "$home/.config/dev-flow/repo-list.json"
  touch $out
''
