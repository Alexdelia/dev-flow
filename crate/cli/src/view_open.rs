use std::path::PathBuf;

use repo_list::{Layout, RepoList};
use view::Row;
use worktree::{AddRequest, FetchMode, SeedMode};

use crate::claude_session;
use crate::dispatch::{CliError, Session};
use crate::repo_selection::{self, RepoArg};
use crate::worktree_command;
use crate::worktree_seed::link_and_seed;

pub(crate) fn open(row: &Row, session: &mut Session<'_>, list: &RepoList) -> Result<(), CliError> {
	let directory = target_directory(row, session, list)?;
	let claude_argument_list =
		claude_session::argument_list(session, &directory, row.state_folder.as_deref());
	let activity = format!("{}/{}", row.repo, row.folder);
	session
		.desktop
		.open_activity(&activity, &directory, &claude_argument_list)
		.map_err(|error| {
			CliError::failure(format!(
				"cannot open {activity} in {}: {error}",
				directory.display()
			))
		})
}

fn target_directory(
	row: &Row,
	session: &mut Session<'_>,
	list: &RepoList,
) -> Result<PathBuf, CliError> {
	let config = list.repo(&row.repo).map_err(|error| {
		CliError::failure(format!(
			"cannot open {}/{}: {}",
			row.repo,
			row.branch,
			error.reason()
		))
	})?;
	let root = list.root_for_repo(&row.repo).map_err(|error| {
		CliError::failure(format!(
			"cannot open {}/{}: {}",
			row.repo,
			row.branch,
			error.reason()
		))
	})?;
	match config.layout {
		Layout::Plain => {
			let directory = root.path.join(&row.repo);
			if directory.is_dir() {
				Ok(directory)
			} else {
				Err(CliError::failure(format!(
					"cannot open {}/{}: {} is missing",
					row.repo,
					row.branch,
					directory.display()
				)))
			}
		}
		Layout::Bare => open_bare(row, session),
	}
}

fn open_bare(row: &Row, session: &mut Session<'_>) -> Result<PathBuf, CliError> {
	let selected = repo_selection::selected_at(
		session,
		&RepoArg {
			repo: Some(row.repo.clone()),
		},
		None,
	)?;
	if let Some(worktree) = selected
		.checkout
		.worktree_for(&row.branch)
		.map_err(|error| CliError::io(format!("cannot read the worktrees: {error}")))?
	{
		return Ok(worktree.path);
	}
	let default_branch = selected.config.default_branch.clone();
	if row.branch == default_branch {
		return Err(CliError::failure(format!(
			"no worktree for default branch {} of {}",
			row.branch, selected.name
		)));
	}
	let directory = selected.checkout.dir_for(&row.branch);
	let existing = worktree_command::existing(&selected.checkout, &row.branch, &directory)?;
	let request = AddRequest {
		checkout: &selected.checkout,
		branch: &row.branch,
		directory: &directory,
		start: None,
		default_branch: &default_branch,
		existing,
		fetch: FetchMode::Strict,
	};
	worktree::add(session.git, &request).map_err(|error| {
		CliError::failure(format!(
			"cannot add worktree for {}/{}: {}",
			selected.name,
			row.branch,
			error.reason()
		))
	})?;
	link_and_seed(
		session,
		&selected,
		&directory,
		&default_branch,
		SeedMode::Background,
	)?;
	worktree_command::allow_direnv(session, &directory)?;
	Ok(directory)
}
