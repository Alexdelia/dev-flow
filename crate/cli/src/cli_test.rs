use clap::Parser as _;
use clap::error::ErrorKind;

use crate::Cli;

#[test]
fn command_definition_is_valid() {
	crate::command().debug_assert();
}

#[test]
fn no_argument_parses() {
	let _cli = Cli::try_parse_from(["dev-flow"]).expect_err("a command is required");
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

#[test]
fn worktree_help_hides_seed() {
	let help = crate::command()
		.find_subcommand("worktree")
		.expect("worktree command")
		.clone()
		.render_help()
		.to_string();
	assert!(!help.contains("seed"));
}

#[test]
fn help_lists_commit() {
	let help = crate::command().render_help().to_string();
	assert!(
		help.contains("commit staged changes as an agent, with the Assisted-by trailer"),
		"{help}"
	);
}

#[test]
fn help_snapshot() {
	let help = crate::command().render_help().to_string();
	let mut settings = insta::Settings::clone_current();
	settings.set_prepend_module_to_snapshot(false);
	settings.set_snapshot_path("snapshot");
	settings.bind(|| insta::assert_snapshot!("help", help));
}
