use std::cell::RefCell;
use std::path::{Path, PathBuf};

use checkout::{Git, GitStep, step};
use worktree::{Observer, Placement, SeedRequest};

use crate::dispatch::{CliError, Session};
use crate::repo_selection::{self, Selected};

const LISTING_ARGUMENT: [&str; 6] = [
	"ls-files",
	"--others",
	"--ignored",
	"--exclude-standard",
	"--directory",
	"-z",
];

pub(crate) fn link_and_seed(
	session: &mut Session<'_>,
	selected: &Selected,
	directory: &Path,
	source_branch: &str,
) -> Result<(), CliError> {
	let link_dir = repo_selection::link_directory(session, &selected.name)?;
	let _failed = linked(session, link_dir.as_deref(), directory, false)?;
	seeded(session, selected, directory, source_branch)?;
	let _failed = linked(session, link_dir.as_deref(), directory, false)?;
	Ok(())
}

pub(crate) fn copied(
	session: &mut Session<'_>,
	selected: &Selected,
	source: &Path,
	destination: &Path,
) -> Result<(), CliError> {
	if selected.config.seed.is_empty() || !source.is_dir() {
		return Ok(());
	}
	let entry = ignored_entries(session.git, source, &selected.config.seed)?;
	let link_dir = repo_selection::link_directory(session, &selected.name)?;
	let warning = Warning::default();
	let request = SeedRequest {
		source,
		destination,
		link_dir: link_dir.as_deref(),
		entry,
		prune: &selected.config.prune,
		observer: &warning,
	};
	let report = worktree::seed(&request);
	for message in warning.into_message() {
		session.warned(&message)?;
	}
	if report.any_failed() {
		return Err(CliError::failure(format!(
			"cannot seed {}",
			destination.display()
		)));
	}
	Ok(())
}

pub(crate) fn linked(
	session: &mut Session<'_>,
	link_dir: Option<&Path>,
	worktree: &Path,
	verbose: bool,
) -> Result<bool, CliError> {
	let Some(link_dir) = link_dir else {
		return Ok(false);
	};
	let report = worktree::link_into(link_dir, worktree).map_err(|error| {
		CliError::io(format!("cannot link into {}: {error}", worktree.display()))
	})?;
	for item in &report.item {
		let text = format!("{} {}", item.relative.display(), placement(item.placement));
		if verbose {
			session.printed(&text)?;
		} else if item.placement == Placement::Failed {
			session.warned(&text)?;
		}
	}
	Ok(report.failed())
}

fn seeded(
	session: &mut Session<'_>,
	selected: &Selected,
	destination: &Path,
	source_branch: &str,
) -> Result<(), CliError> {
	if selected.config.seed.is_empty() || !destination.is_dir() {
		return Ok(());
	}
	let Some(source) = selected
		.checkout
		.worktree_for(source_branch)
		.map_err(|error| CliError::io(format!("cannot read the worktrees: {error}")))?
		.map(|worktree| worktree.path)
	else {
		return session.warned(&format!(
			"no worktree of {source_branch} to seed from, nothing to seed"
		));
	};
	copied(session, selected, &source, destination)
}

fn ignored_entries(
	git: &dyn Git,
	source: &Path,
	seed: &[String],
) -> Result<Vec<PathBuf>, CliError> {
	let output = step(git, &GitStep::new(source, "ls-files", &LISTING_ARGUMENT))
		.map_err(|error| CliError::failure(error.reason()))?;
	Ok(entry_list(&output.stdout, seed))
}

pub(crate) fn entry_list(stdout: &str, seed: &[String]) -> Vec<PathBuf> {
	stdout
		.split('\0')
		.filter(|raw| !raw.is_empty())
		.map(|raw| raw.strip_suffix('/').unwrap_or(raw))
		.map(PathBuf::from)
		.filter(|entry| seed.iter().any(|seed| entry.starts_with(seed)))
		.collect()
}

#[derive(Debug, Default)]
struct Warning(RefCell<Vec<String>>);

impl Warning {
	fn into_message(self) -> Vec<String> {
		self.0.into_inner()
	}
}

impl Observer for Warning {
	fn warn(&self, message: &str) {
		self.0.borrow_mut().push(message.to_owned());
	}
}

const fn placement(placement: Placement) -> &'static str {
	match placement {
		Placement::Linked => "linked",
		Placement::Kept => "kept",
		Placement::Removed => "removed",
		Placement::Failed => "failed",
	}
}
