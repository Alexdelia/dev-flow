{ pkgs }:
name:
pkgs.writeShellApplication {
  inherit name;
  runtimeInputs = [
    pkgs.ripgrep
    pkgs.uutils-coreutils-noprefix
  ];
  text = builtins.readFile ./${name}.bash;
}
