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
          };
        }
      );
      default = { };
    };
  };
}
