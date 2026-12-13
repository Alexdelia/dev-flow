use clap::Parser as _;
use clap::error::ErrorKind;

use crate::Cli;

#[test]
fn command_definition_is_valid() {
	crate::command().debug_assert();
}

#[test]
fn no_argument_parses() {
	let _cli = Cli::try_parse_from(["dev-flow"]).expect("no argument is a run");
}

#[test]
fn help_prints_display_help() {
	assert_eq!(
		Cli::try_parse_from(["dev-flow", "--help"])
			.expect_err("help is not a run")
			.kind(),
		ErrorKind::DisplayHelp
	);
}

#[test]
fn version_prints_display_version() {
	assert_eq!(
		Cli::try_parse_from(["dev-flow", "--version"])
			.expect_err("version is not a run")
			.kind(),
		ErrorKind::DisplayVersion
	);
}
