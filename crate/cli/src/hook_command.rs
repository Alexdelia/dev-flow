use std::path::Path;

use serde_json::json;
use worktree::{AddRequest, DeleteRequest, Existing, FetchMode, SeedMode};

use crate::dispatch::{CliError, Session};
use crate::hook_input::{self, CreateInput, GuardInput, RemoveInput};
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
		crate::activity_rename::rename_planless_activity(session, &selected, &branch);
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
	crate::activity_rename::rename_planless_activity(session, &selected, &branch);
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

pub(crate) fn guard(session: &mut Session<'_>) -> Result<(), CliError> {
	let input: GuardInput = hook_input::read(session.input, "PreToolUse")?;
	let Some(command) = input.tool_input.command.as_deref() else {
		return Ok(());
	};
	let Some(route) = blocked_route(command) else {
		return Ok(());
	};
	let reason = guard_reason(route, session, input.cwd.as_deref());
	let output = json!({
		"hookSpecificOutput": {
			"hookEventName": "PreToolUse",
			"permissionDecision": "deny",
			"permissionDecisionReason": reason,
		}
	});
	session.printed(&output.to_string())
}

fn blocked_route(command: &str) -> Option<&'static str> {
	if command.contains("git worktree add") {
		return Some("dev-flow worktree add");
	}
	if command.contains("git worktree remove") {
		return Some("dev-flow worktree delete");
	}
	None
}

fn guard_reason(default_route: &str, session: &Session<'_>, cwd: Option<&Path>) -> String {
	let route = cwd
		.and_then(|cwd| hook_route_at(session, cwd))
		.unwrap_or_else(|| default_route.to_owned());
	format!("use {route}")
}

fn hook_route_at(session: &Session<'_>, cwd: &Path) -> Option<String> {
	let list = repo_selection::loaded(session).ok()?;
	let name = list.repo_name_for_path(cwd).ok()?;
	let config = list.repo(&name).ok()?;
	if config.hook {
		return None;
	}
	config.hook_route.clone()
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
