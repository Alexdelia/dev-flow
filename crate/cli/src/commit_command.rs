use std::path::{Path, PathBuf};

use checkout::{GitStep, step};
use commit::{Agent, TrailerFlag, checked_subject, detected, folded, trailer};

use crate::command::CommitArgs;
use crate::dispatch::{CliError, Session};

pub(crate) fn run(args: &CommitArgs, session: &Session<'_>) -> Result<(), CliError> {
	let agent = present_agent(args, session)?;
	let directory = work_tree(args, session)?;
	let subject = folded(&args.subject);
	checked_subject(&subject).map_err(|refusal| refused(&refusal.reason()))?;
	if !args.amend && nothing_staged(session, &directory)? {
		return Err(refused("nothing staged, `git add` the changes first"));
	}
	let flag = TrailerFlag {
		model: args.model.clone(),
		effort: args.effort.clone(),
	};
	let found = detected(agent, flag, session.variable, session.home.as_deref());
	let trailer = trailer(agent, &found);
	let mut argument = vec!["commit", "-q"];
	if args.amend {
		argument.push("--amend");
	}
	argument.extend(["--message", &subject, "--trailer", &trailer]);
	let _ = step(session.git, &GitStep::new(&directory, "commit", &argument))
		.map_err(|error| CliError::failure(error.reason()))?;
	Ok(())
}

fn present_agent(args: &CommitArgs, session: &Session<'_>) -> Result<Agent, CliError> {
	match Agent::from_lookup(session.variable) {
		Some(agent) => Ok(agent),
		None if args.model.is_some() || args.effort.is_some() => Err(CliError::usage(
			"--model and --effort need an agent: CLAUDECODE or OPENCODE set",
		)),
		None => Err(refused(
			"no agent detected, dev-flow commit signs agent commits only; commit with git",
		)),
	}
}

fn work_tree(args: &CommitArgs, session: &Session<'_>) -> Result<PathBuf, CliError> {
	let directory = match &args.directory {
		Some(directory) => session.joined(directory),
		None => session
			.cwd
			.clone()
			.ok_or_else(|| CliError::usage("cannot read the current directory, pass -C"))?,
	};
	if inside_work_tree(session, &directory) {
		Ok(directory)
	} else {
		Err(refused(&format!(
			"{directory} is not a git work tree",
			directory = directory.display()
		)))
	}
}

fn inside_work_tree(session: &Session<'_>, directory: &Path) -> bool {
	let probe = GitStep::new(
		directory,
		"rev-parse",
		&["rev-parse", "--is-inside-work-tree"],
	);
	step(session.git, &probe).is_ok_and(|output| output.stdout.trim() == "true")
}

fn nothing_staged(session: &Session<'_>, directory: &Path) -> Result<bool, CliError> {
	let probe = GitStep::new(directory, "diff", &["diff", "--cached", "--quiet"]);
	session
		.git
		.run(&probe)
		.map(|output| output.passed)
		.map_err(|error| CliError::failure(format!("cannot run git: {error}")))
}

fn refused(reason: &str) -> CliError {
	CliError::refused(format!("warning: {reason}"))
}
