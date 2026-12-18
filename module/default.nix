{ self }:
{
  imports = [
    (import ./option.nix { inherit self; })
    ./config.nix
  ];
}
