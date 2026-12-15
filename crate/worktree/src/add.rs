use std::io;
use std::path::{Path, PathBuf};

use checkout::{Checkout, Git, GitError, GitStep, step};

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
	pub checkout: &'a Checkout,
	pub branch: &'a str,
	pub directory: &'a Path,
	pub start: Option<&'a str>,
	pub default_branch: &'a str,
	pub existing: Existing,
	pub fetch: FetchMode,
}

#[derive(Debug)]
pub enum AddError {
	Occupied(PathBuf),
	Read(io::Error),
	Git(GitError),
}

impl AddError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Occupied(path) => format!("{} is another branch's worktree", path.display()),
			Self::Read(error) => format!("cannot read the remote branches: {error}"),
			Self::Git(error) => error.reason(),
		}
	}
}

pub fn add(git: &dyn Git, request: &AddRequest<'_>) -> Result<(), AddError> {
	match request.existing {
		Existing::SameBranch => return Ok(()),
		Existing::OtherBranch => {
			return Err(AddError::Occupied(request.directory.to_path_buf()));
		}
		Existing::None => {}
	}
	if request.fetch == FetchMode::Strict {
		let _ = step(git, &fetch_step(request.checkout.git_dir())).map_err(AddError::Git)?;
	}
	for git_step in branch_step_list(request)? {
		let _ = step(git, &git_step).map_err(AddError::Git)?;
	}
	Ok(())
}

#[must_use]
pub fn fetch_step(git_dir: &Path) -> GitStep {
	GitStep::new(git_dir, "fetch", &["fetch", "--prune", "--quiet"])
}

pub fn step_list(request: &AddRequest<'_>) -> Result<Vec<GitStep>, AddError> {
	match request.existing {
		Existing::SameBranch => Ok(Vec::new()),
		Existing::OtherBranch => Err(AddError::Occupied(request.directory.to_path_buf())),
		Existing::None => {
			let mut list = fetch_step_list(request);
			list.extend(branch_step_list(request)?);
			Ok(list)
		}
	}
}

fn fetch_step_list(request: &AddRequest<'_>) -> Vec<GitStep> {
	match request.fetch {
		FetchMode::Strict => vec![fetch_step(request.checkout.git_dir())],
		FetchMode::Tolerant => Vec::new(),
	}
}

fn branch_step_list(request: &AddRequest<'_>) -> Result<Vec<GitStep>, AddError> {
	let creates = request.start.is_some();
	let remote = !creates
		&& request
			.checkout
			.has_remote_branch(request.branch)
			.map_err(AddError::Read)?;
	if remote {
		Ok(checkout_remote_branch_step_list(request))
	} else {
		Ok(vec![create_branch_step(request)])
	}
}

fn checkout_remote_branch_step_list(request: &AddRequest<'_>) -> Vec<GitStep> {
	let directory = request.directory.to_string_lossy();
	let remote = format!("origin/{}", request.branch);
	let upstream = format!("--set-upstream-to={remote}");
	vec![
		GitStep::new(
			request.checkout.git_dir(),
			"worktree add",
			&["worktree", "add", "-B", request.branch, &directory, &remote],
		),
		GitStep::new(
			request.checkout.git_dir(),
			"branch --set-upstream-to",
			&["branch", &upstream, request.branch],
		),
	]
}

fn create_branch_step(request: &AddRequest<'_>) -> GitStep {
	let directory = request.directory.to_string_lossy();
	let start = request.start.unwrap_or(request.default_branch);
	GitStep::new(
		request.checkout.git_dir(),
		"worktree add",
		&["worktree", "add", "-b", request.branch, &directory, start],
	)
}

impl std::fmt::Debug for AddRequest<'_> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("AddRequest")
			.field("git_dir", &self.checkout.git_dir())
			.field("branch", &self.branch)
			.field("directory", &self.directory)
			.field("start", &self.start)
			.field("default_branch", &self.default_branch)
			.field("existing", &self.existing)
			.field("fetch", &self.fetch)
			.finish_non_exhaustive()
	}
}
