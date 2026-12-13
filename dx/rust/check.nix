{
  craneLib,
  src,
  buildArgument ? { },
}:
let
  baseBuild = {
    inherit src;
    strictDeps = true;
    CARGO_PROFILE = "dev";
  }
  // buildArgument;
  cargoArtifacts = craneLib.buildDepsOnly baseBuild;
in
{
  clippy = craneLib.mkCargoDerivation (
    baseBuild
    // {
      inherit cargoArtifacts;
      pnameSuffix = "-clippy";
      doInstallCargoArtifacts = false;
      buildPhaseCargoCommand = ''
        cargo clippy --locked -- --deny warnings
        cargo clippy --locked --all-targets -- --deny warnings
      '';
    }
  );
  deny = craneLib.cargoDeny (
    baseBuild
    // {
      cargoDenyChecks = "bans licenses sources";
      cargoDenyExtraArgs = "--config ${./deny.toml}";
    }
  );
}
