use std::path::{Path, PathBuf};

use checkout::{Git, GitError, GitStep, step};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Existing {
	None,
	SameBranch,
	OtherBranch,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FetchMode {
	#[default]
	Strict,
	Tolerant,
}

pub struct AddRequest<'a> {
	pub git_dir: &'a Path,
	pub branch: &'a str,
	pub directory: &'a Path,
	pub start: Option<&'a str>,
	pub default_branch: &'a str,
	pub has_remote_branch: bool,
	pub existing: Existing,
	pub fetch: FetchMode,
}

#[derive(Debug)]
pub enum AddError {
	Occupied(PathBuf),
	Git(GitError),
}

impl AddError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Occupied(path) => format!("{} is another branch's worktree", path.display()),
			Self::Git(error) => error.reason(),
		}
	}
}

pub fn add(git: &dyn Git, request: &AddRequest<'_>) -> Result<(), AddError> {
	for git_step in step_list(request)? {
		let _ = step(git, &git_step).map_err(AddError::Git)?;
	}
	Ok(())
}

pub fn step_list(request: &AddRequest<'_>) -> Result<Vec<GitStep>, AddError> {
	match request.existing {
		Existing::SameBranch => Ok(fetch_step_list(request)),
		Existing::OtherBranch => Err(AddError::Occupied(request.directory.to_path_buf())),
		Existing::None => {
			let mut list = fetch_step_list(request);
			list.extend(branch_step_list(request));
			Ok(list)
		}
	}
}

fn fetch_step_list(request: &AddRequest<'_>) -> Vec<GitStep> {
	match request.fetch {
		FetchMode::Strict => vec![GitStep::new(
			request.git_dir,
			"fetch",
			&["fetch", "--prune", "--quiet"],
		)],
		FetchMode::Tolerant => Vec::new(),
	}
}

fn branch_step_list(request: &AddRequest<'_>) -> Vec<GitStep> {
	if request.has_remote_branch {
		checkout_remote_branch_step_list(request)
	} else {
		vec![create_branch_step(request)]
	}
}

fn checkout_remote_branch_step_list(request: &AddRequest<'_>) -> Vec<GitStep> {
	let directory = request.directory.to_string_lossy();
	let remote = format!("origin/{}", request.branch);
	let upstream = format!("--set-upstream-to={remote}");
	vec![
		GitStep::new(
			request.git_dir,
			"worktree add",
			&["worktree", "add", "-B", request.branch, &directory, &remote],
		),
		GitStep::new(
			request.git_dir,
			"branch --set-upstream-to",
			&["branch", &upstream, request.branch],
		),
	]
}

fn create_branch_step(request: &AddRequest<'_>) -> GitStep {
	let directory = request.directory.to_string_lossy();
	let start = request.start.unwrap_or(request.default_branch);
	GitStep::new(
		request.git_dir,
		"worktree add",
		&["worktree", "add", "-b", request.branch, &directory, start],
	)
}

impl std::fmt::Debug for AddRequest<'_> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("AddRequest")
			.field("git_dir", &self.git_dir)
			.field("branch", &self.branch)
			.field("directory", &self.directory)
			.field("start", &self.start)
			.field("default_branch", &self.default_branch)
			.field("has_remote_branch", &self.has_remote_branch)
			.field("existing", &self.existing)
			.field("fetch", &self.fetch)
			.finish_non_exhaustive()
	}
}
