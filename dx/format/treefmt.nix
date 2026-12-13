{
  projectRootFile = "flake.nix";

  programs = {
    nixfmt.enable = true;

    rustfmt.enable = true;

    shfmt = {
      enable = true;
      indent_size = 0;
    };
  };

  settings.excludes = [ "*.md" ];
}
