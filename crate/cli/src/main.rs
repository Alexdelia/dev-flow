use std::process::ExitCode;

use clap::Parser as _;

fn main() -> ExitCode {
	let _cli: cli::Cli = cli::Cli::parse();
	ExitCode::SUCCESS
}
