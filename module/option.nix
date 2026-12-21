{ self }:
{
  lib,
  pkgs,
  ...
}:
{
  options.devFlow = {
    package = lib.mkOption {
      description = "dev-flow package";
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
    };

    root = lib.mkOption {
      description = "repo roots the dev-flow repo list knows, key is a slug (p, dev); a null `state_root` disables branch folders there";
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            path = lib.mkOption {
              description = "root directory holding the repos, absolute";
              type = lib.types.str;
            };
            state_root = lib.mkOption {
              description = "llm-state checkout holding `repo/<repo>/branch/<branch>`";
              type = lib.types.nullOr lib.types.str;
              default = null;
            };
            default = lib.mkOption {
              description = "root chosen by a bare `dev-flow view` when no cwd matches; at most 1 root sets this";
              type = lib.types.bool;
              default = false;
            };
            plan = lib.mkOption {
              description = "where a root reads plan data for its rows";
              type = lib.types.nullOr (
                lib.types.submodule {
                  options = {
                    source = lib.mkOption {
                      description = "state_root: branch folders under `state_root`; worktree: progress file in each worktree";
                      type = lib.types.enum [
                        "state_root"
                        "worktree"
                      ];
                      default = "state_root";
                    };
                    progress_file = lib.mkOption {
                      description = "worktree progress file template with `{folder}` placeholder";
                      type = lib.types.str;
                      default = "progress.md";
                    };
                    question_file = lib.mkOption {
                      description = "worktree question file template with `{folder}` placeholder";
                      type = lib.types.nullOr lib.types.str;
                      default = null;
                    };
                  };
                }
              );
              default = null;
            };
            section = lib.mkOption {
              description = "ordered board sections for the root";
              type = lib.types.nullOr (
                lib.types.listOf (
                  lib.types.submodule {
                    options = {
                      name = lib.mkOption {
                        description = "section header word";
                        type = lib.types.str;
                      };
                      tone = lib.mkOption {
                        description = "section color tone";
                        type = lib.types.enum [
                          "attention"
                          "active"
                          "muted"
                          "good"
                          "bad"
                        ];
                      };
                      when = lib.mkOption {
                        description = "match objects; a row matches when any object matches every key";
                        type = lib.types.listOf (
                          lib.types.attrsOf (lib.types.either lib.types.str (lib.types.listOf lib.types.str))
                        );
                        default = [ ];
                      };
                      hint = lib.mkOption {
                        description = "detail line template under every row of the section";
                        type = lib.types.nullOr lib.types.str;
                        default = null;
                      };
                    };
                  }
                )
              );
              default = null;
            };
            column = lib.mkOption {
              description = "ordered fact keys after the plan id";
              type = lib.types.nullOr (lib.types.listOf lib.types.str);
              default = null;
            };
            fetch_parallel = lib.mkOption {
              description = "most slow jobs a root runs at once";
              type = lib.types.ints.positive;
              default = 4;
            };
          };
        }
      );
      default = { };
    };

    repo = lib.mkOption {
      description = "repos in the dev-flow repo list, key is the repo folder basename";
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            layout = lib.mkOption {
              description = "bare: git dir + worktrees, worktree commands allowed; plain: ordinary clone, worktree commands refused";
              type = lib.types.enum [
                "bare"
                "plain"
              ];
              default = "bare";
            };
            default_branch = lib.mkOption {
              description = "branch new worktrees start from and delete refuses";
              type = lib.types.str;
              default = "main";
            };
            link = lib.mkOption {
              description = "files symlinked into every worktree, key is the worktree-relative path, value the source file or a checked derivation of it";
              type = lib.types.attrsOf (lib.types.either lib.types.path lib.types.package);
              default = { };
            };
            seed = lib.mkOption {
              description = "ignored entries copied from the source worktree into a new one";
              type = lib.types.listOf lib.types.str;
              default = [ "target" ];
            };
            prune = lib.mkOption {
              description = "entries never copied into a new worktree, matched by name (glob) or by path prefix and again inside every copied tree";
              type = lib.types.listOf lib.types.str;
              default = [ ];
            };
            hook = lib.mkOption {
              description = "session hooks may create and delete this repo's worktrees; false keeps creation with the repo's own tool";
              type = lib.types.bool;
              default = true;
            };
            hook_route = lib.mkOption {
              description = "command a session should use when `hook` is false";
              type = lib.types.nullOr lib.types.str;
              default = null;
            };
            fetch = lib.mkOption {
              description = "fetch origin before computing this repo's git facts";
              type = lib.types.bool;
              default = false;
            };
            status_command = lib.mkOption {
              description = "provider argv template run once per worktree row; placeholders `{branch}`, `{folder}`, `{worktree}`, `{repo}`";
              type = lib.types.nullOr (lib.types.listOf lib.types.str);
              default = null;
            };
            status_timeout_second = lib.mkOption {
              description = "bound in seconds for every slow job of this repo";
              type = lib.types.ints.positive;
              default = 20;
            };
          };
        }
      );
      default = { };
    };
  };
}
