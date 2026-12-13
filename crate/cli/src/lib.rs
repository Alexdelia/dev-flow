use clap::Command;

#[derive(Clone, Copy, Debug, clap::Parser)]
#[command(
	name = "dev-flow",
	version,
	about = "worktree lifecycle for personal repos"
)]
pub struct Cli;

#[must_use]
pub fn command() -> Command {
	<Cli as clap::CommandFactory>::command()
}

#[cfg(test)]
mod cli_test;
