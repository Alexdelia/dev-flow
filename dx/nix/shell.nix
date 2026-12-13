{
  pkgs,
  hook,
  packageList ? [ ],
  env ? { },
  shellHook ? "",
}:
pkgs.mkShell {
  inherit env;
  packages = packageList ++ hook.enabledPackages;
  shellHook = ''
    ${hook.shellHook}
    ${shellHook}
  '';
}
