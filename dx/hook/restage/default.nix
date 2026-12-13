{ pkgs }:
pkgs.writeShellApplication {
  name = "restage";
  runtimeInputs = [
    pkgs.git
    pkgs.uutils-coreutils-noprefix
  ];
  text = builtins.readFile ./restage.bash;
}
