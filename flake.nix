{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    crane.url = "github:ipetkov/crane";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    home-manager = {
      url = "github:nix-community/home-manager/release-26.11";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      git-hooks,
      treefmt-nix,
      crane,
      rust-overlay,
      home-manager,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      rustBin = rust-overlay.lib.mkRustBin { } pkgs;
      toolchain = rustBin.fromRustupToolchainFile ./dx/rust/rust-toolchain.toml;
      craneLib = (crane.mkLib pkgs).overrideToolchain (_: toolchain);
      src = pkgs.lib.cleanSourceWith {
        src = ./.;
        filter = path: type: (craneLib.filterCargoSources path type) || (pkgs.lib.hasSuffix ".snap" path);
        name = "source";
      };
      format = treefmt-nix.lib.evalModule pkgs {
        imports = [ ./dx/format/treefmt.nix ];
        programs.rustfmt.package = toolchain;
      };
      treefmt = format.config.build.wrapper;
      hook = import ./dx/hook {
        inherit git-hooks pkgs treefmt;
        src = ./.;
      };
      rustCheck = import ./dx/rust/check.nix { inherit craneLib src; };
      build = {
        inherit src;
        strictDeps = true;
        pname = "dev-flow";
        nativeBuildInputs = [ pkgs.git ];
      };
      devShell = import ./dx/nix/shell.nix {
        inherit pkgs hook;
        packageList = [
          toolchain
          pkgs.cargo-deny
          pkgs.cargo-nextest
          pkgs.ripgrep
        ];
      };
    in
    {
      formatter.${system} = treefmt;

      homeModules.default = import ./module { inherit self; };

      packages.${system}.default = craneLib.buildPackage (
        build // { cargoArtifacts = craneLib.buildDepsOnly build; }
      );

      devShells.${system}.default = devShell;

      checks.${system} = {
        module = import ./dx/nix/module-check.nix {
          inherit self pkgs home-manager;
        };
        module-default = import ./dx/nix/module-default-check.nix {
          inherit self pkgs home-manager;
        };
        pre-commit = hook;
        inherit (rustCheck) clippy deny;
        treefmt = format.config.build.check ./.;
      };
    };
}
