use worktree::{AddRequest, DeleteRequest, Existing, FetchMode, SeedMode};

use crate::dispatch::{CliError, Session};
use crate::hook_input::{self, CreateInput, RemoveInput};
use crate::repo_selection::{self, RepoArg, Selected};
use crate::worktree_command;
use crate::worktree_seed::link_and_seed;

pub(crate) fn add(session: &mut Session<'_>) -> Result<(), CliError> {
	let input: CreateInput = hook_input::read(session.input, "WorktreeCreate")?;
	let selected = repo_selection::selected_at(session, &RepoArg { repo: None }, Some(&input.cwd))?;
	allow_hook(&selected)?;
	let branch = input.name;
	let directory = selected.checkout.dir_for(&branch);
	let existing = worktree_command::existing(&selected.checkout, &branch, &directory)?;
	if existing == Existing::SameBranch {
		return session.printed(&directory.display().to_string());
	}
	let default_branch = selected.config.default_branch.clone();
	let start_branch = selected
		.checkout
		.active(&input.cwd)
		.and_then(|worktree| worktree.branch)
		.unwrap_or_else(|| default_branch.clone());
	let request = AddRequest {
		checkout: &selected.checkout,
		branch: &branch,
		directory: &directory,
		start: Some(&start_branch),
		default_branch: &default_branch,
		existing,
		fetch: FetchMode::Strict,
	};
	worktree::add(session.git, &request).map_err(|error| CliError::failure(error.reason()))?;
	link_and_seed(
		session,
		&selected,
		&directory,
		&start_branch,
		SeedMode::Foreground,
	)?;
	worktree_command::allow_direnv(session, &directory)?;
	session.printed(&directory.display().to_string())
}

pub(crate) fn delete(session: &Session<'_>) -> Result<(), CliError> {
	let input: RemoveInput = hook_input::read(session.input, "WorktreeRemove")?;
	let selected =
		repo_selection::selected_at(session, &RepoArg { repo: None }, Some(&input.worktree_path))?;
	allow_hook(&selected)?;
	let worktree = selected
		.checkout
		.active(&input.worktree_path)
		.ok_or_else(|| {
			CliError::usage(format!(
				"{} is not a worktree of {}",
				input.worktree_path.display(),
				selected.name
			))
		})?;
	let Some(branch) = worktree.branch else {
		return Err(CliError::usage(format!(
			"{} has no branch",
			worktree.path.display()
		)));
	};
	let default_branch = selected.config.default_branch.clone();
	let origin_branch = selected
		.checkout
		.has_remote_branch(&branch)
		.map_err(|error| worktree_command::read_error("cannot read the remote branches", &error))?;
	let request = DeleteRequest {
		git_dir: selected.checkout.git_dir(),
		worktree: &worktree.path,
		branch: &branch,
		default_branch: &default_branch,
		force: false,
		origin_branch,
	};
	worktree::delete(session.git, &request).map_err(|error| worktree_command::delete_error(&error))
}

fn allow_hook(selected: &Selected) -> Result<(), CliError> {
	if selected.config.hook {
		return Ok(());
	}
	let route = selected
		.config
		.hook_route
		.as_deref()
		.unwrap_or("its own worktree tool");
	Err(CliError::usage(format!(
		"{} disables session hooks; use {route}",
		selected.name
	)))
}
