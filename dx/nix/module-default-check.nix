{
  self,
  pkgs,
  home-manager,
}:
let
  invalid = home-manager.lib.homeManagerConfiguration {
    inherit pkgs;
    modules = [
      self.homeModules.default
      {
        home = {
          username = "test";
          homeDirectory = "/home/test";
          stateVersion = "26.11";
        };
        devFlow.root = {
          p = {
            path = "/tmp";
            default = true;
          };
          dev = {
            path = "/tmp";
            default = true;
          };
        };
      }
    ];
  };
  attempted = builtins.tryEval invalid.activationPackage;
in
if attempted.success then
  throw "two default devFlow roots were accepted"
else
  pkgs.runCommand "module-default-check" { } "touch $out"
