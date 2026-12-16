use std::io;
use std::path::{Path, PathBuf};

use checkout::{Checkout, step};
use worktree::{
	AddRequest, DeleteError, DeleteRequest, Existing, FetchMode, JumpError, JumpRequest, PathError,
	RECENT_SECOND, SeedMode,
};

use crate::command::{
	AddArgs, DeleteArgs, JumpArgs, LinkArgs, PathArgs, SeedArgs, WorktreeCommand,
};
use crate::cwd_file;
use crate::dispatch::{CliError, Session};
use crate::hook_command;
use crate::picker::{self, Picker, TerminalPicker};
use crate::repo_selection;
use crate::worktree_seed::{copied, link_and_seed, linked};

pub(crate) fn run(command: &WorktreeCommand, session: &mut Session<'_>) -> Result<(), CliError> {
	match command {
		WorktreeCommand::Add(args) => add(args, session),
		WorktreeCommand::Delete(args) => delete(args, session),
		WorktreeCommand::Jump(args) => jump(args, session),
		WorktreeCommand::Link(args) => link(args, session),
		WorktreeCommand::Path(args) => show_path(args, session),
		WorktreeCommand::Seed(args) => copy(args, session),
		WorktreeCommand::Guard(_) => hook_command::guard(session),
	}
}

fn add(args: &AddArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	if args.hook {
		return hook_command::add(session);
	}
	let selected = repo_selection::selected(session, &args.repo)?;
	let (branch, fetch) = branch_and_fetch(args, session, &selected.checkout)?;
	let Some(branch) = branch else {
		return record_cwd(args.cwd_file.as_deref(), None);
	};
	let directory = selected.checkout.dir_for(&branch);
	let existing = existing(&selected.checkout, &branch, &directory)?;
	let default_branch = selected.config.default_branch.clone();
	let start = args
		.new
		.then(|| args.start.as_deref().unwrap_or(&default_branch));
	let request = AddRequest {
		checkout: &selected.checkout,
		branch: &branch,
		directory: &directory,
		start,
		default_branch: &default_branch,
		existing,
		fetch,
	};
	worktree::add(session.git, &request).map_err(|error| CliError::failure(error.reason()))?;
	let source_branch = start.unwrap_or(&default_branch);
	link_and_seed(
		session,
		&selected,
		&directory,
		source_branch,
		SeedMode::Background,
	)?;
	allow_direnv(session, &directory)?;
	record_cwd(args.cwd_file.as_deref(), Some(&directory))?;
	crate::activity_rename::rename_planless_activity(session, &selected, &branch);
	session.printed(&directory.display().to_string())
}

pub(crate) fn allow_direnv(session: &Session<'_>, directory: &Path) -> Result<(), CliError> {
	if !directory.join("flake.nix").is_file() {
		return Ok(());
	}
	session.direnv.allow(directory).map_err(|error| {
		CliError::failure(format!(
			"direnv allow {} failed: {error}",
			directory.display()
		))
	})
}

fn branch_and_fetch(
	args: &AddArgs,
	session: &mut Session<'_>,
	checkout: &Checkout,
) -> Result<(Option<String>, FetchMode), CliError> {
	if let Some(branch) = &args.branch {
		return Ok((Some(branch.clone()), FetchMode::Strict));
	}
	let git_dir = checkout.git_dir();
	let fetch_step = worktree::fetch_step(git_dir);
	let _ = step(session.git, &fetch_step).map_err(|error| CliError::failure(error.reason()))?;
	let output = step(session.git, &worktree::recent_branch_step(git_dir))
		.map_err(|error| CliError::failure(error.reason()))?;
	let checked_out = checkout
		.worktree_branch_list()
		.map_err(|error| read_error("cannot read the worktrees", &error))?;
	let cutoff = session.now_second - RECENT_SECOND;
	let candidate = worktree::recent_branch_list(&output.stdout, cutoff, &checked_out);
	Ok((choose(session, &candidate)?, FetchMode::Tolerant))
}

fn delete(args: &DeleteArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	if args.hook {
		return hook_command::delete(session);
	}
	let selected = repo_selection::selected(session, &args.repo)?;
	let default_branch = selected.config.default_branch.clone();
	let branch = if let Some(branch) = &args.branch {
		branch.clone()
	} else {
		let candidate: Vec<String> = selected
			.checkout
			.worktree_branch_list()
			.map_err(|error| read_error("cannot read the worktrees", &error))?
			.into_iter()
			.filter(|branch| branch != &default_branch)
			.collect();
		let Some(branch) = choose(session, &candidate)? else {
			return record_cwd(args.cwd_file.as_deref(), None);
		};
		branch
	};
	if branch == default_branch {
		return Err(CliError::usage(format!(
			"{branch} is the default branch, not deleting it"
		)));
	}
	let directory =
		worktree::path(&selected.checkout, &branch).map_err(|error| path_error(&error))?;
	let origin_branch = selected
		.checkout
		.has_remote_branch(&branch)
		.map_err(|error| read_error("cannot read the remote branches", &error))?;
	let inside = session
		.cwd
		.as_deref()
		.and_then(|cwd| selected.checkout.active(cwd))
		.is_some_and(|worktree| worktree.path == directory);
	let request = DeleteRequest {
		git_dir: selected.checkout.git_dir(),
		worktree: &directory,
		branch: &branch,
		default_branch: &default_branch,
		force: args.force,
		origin_branch,
	};
	worktree::delete(session.git, &request).map_err(|error| delete_error(&error))?;
	let moved_to = inside.then_some(selected.directory.as_path());
	record_cwd(args.cwd_file.as_deref(), moved_to)
}

fn jump(args: &JumpArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	let selected = repo_selection::selected_checkout(session, &args.repo)?;
	let branch = if let Some(branch) = &args.branch {
		Some(branch.clone())
	} else {
		let candidate = selected
			.checkout
			.worktree_branch_list()
			.map_err(|error| read_error("cannot read the worktrees", &error))?;
		choose(session, &candidate)?
	};
	let Some(branch) = branch else {
		return record_cwd(args.cwd_file.as_deref(), None);
	};
	let request = JumpRequest {
		checkout: &selected.checkout,
		branch: Some(&branch),
		picker: &picker::ABSENT,
		cwd_file: args.cwd_file.as_deref(),
	};
	let directory = worktree::jump(&request).map_err(|error| jump_error(&error))?;
	if let Some(directory) = directory {
		session.printed(&directory.display().to_string())?;
	}
	Ok(())
}

fn link(args: &LinkArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	let selected = repo_selection::selected_checkout(session, &args.repo)?;
	let target: Vec<PathBuf> = if args.all {
		selected
			.checkout
			.worktree_list()
			.map_err(|error| read_error("cannot read the worktrees", &error))?
			.into_iter()
			.map(|worktree| worktree.path)
			.collect()
	} else {
		let cwd = session
			.cwd
			.clone()
			.ok_or_else(|| CliError::usage("cannot read the current directory"))?;
		match selected.checkout.active(&cwd) {
			Some(worktree) => vec![worktree.path],
			None => {
				return Err(CliError::usage(
					"the current directory is in no worktree, pass --all",
				));
			}
		}
	};
	let link_dir = repo_selection::link_directory(session, &selected.name)?;
	for directory in target {
		if linked(session, link_dir.as_deref(), &directory, true)? {
			return Err(CliError::failure("some files could not be linked"));
		}
	}
	Ok(())
}

fn show_path(args: &PathArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	let selected = repo_selection::selected_checkout(session, &args.repo)?;
	let directory =
		worktree::path(&selected.checkout, &args.branch).map_err(|error| path_error(&error))?;
	session.printed(&directory.display().to_string())
}

fn copy(args: &SeedArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	let selected = repo_selection::selected(session, &args.repo)?;
	let source = session.joined(&args.source);
	let destination = session.joined(&args.destination);
	let link_dir = repo_selection::link_directory(session, &selected.name)?;
	let seeded = copied(session, &selected, &source, &destination);
	let link_failed = linked(session, link_dir.as_deref(), &destination, false)?;
	seeded?;
	if link_failed {
		return Err(CliError::failure("some files could not be linked"));
	}
	Ok(())
}

fn choose(session: &mut Session<'_>, candidate: &[String]) -> Result<Option<String>, CliError> {
	TerminalPicker.pick(session.stdio, session.mode, candidate)
}

pub(crate) fn existing(
	checkout: &Checkout,
	branch: &str,
	directory: &Path,
) -> Result<Existing, CliError> {
	if checkout
		.worktree_for(branch)
		.map_err(|error| read_error("cannot read the worktrees", &error))?
		.is_some_and(|worktree| worktree.path == directory)
	{
		return Ok(Existing::SameBranch);
	}
	Ok(if directory.symlink_metadata().is_ok() {
		Existing::OtherBranch
	} else {
		Existing::None
	})
}

fn record_cwd(cwd_file: Option<&Path>, directory: Option<&Path>) -> Result<(), CliError> {
	cwd_file::record(cwd_file, directory)
		.map_err(|error| CliError::cant_create(format!("cannot write the cwd file: {error}")))
}

pub(crate) fn read_error(context: &str, error: &io::Error) -> CliError {
	CliError::io(format!("{context}: {error}"))
}

pub(crate) fn delete_error(error: &DeleteError) -> CliError {
	match error {
		DeleteError::Git(_) | DeleteError::IncompleteCheck => CliError::failure(error.reason()),
		DeleteError::DefaultBranch(_) | DeleteError::Dirty(_) | DeleteError::Unpushed { .. } => {
			CliError::usage(error.reason())
		}
	}
}

fn path_error(error: &PathError) -> CliError {
	match error {
		PathError::UnknownBranch(_) => CliError::usage(error.reason()),
		PathError::Read(_) => CliError::io(error.reason()),
	}
}

fn jump_error(error: &JumpError) -> CliError {
	match error {
		JumpError::Path(inner) => path_error(inner),
		JumpError::Pick(_) => CliError::io(error.reason()),
		JumpError::CwdFile(_) => CliError::cant_create(error.reason()),
	}
}
