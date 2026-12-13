use std::path::{Path, PathBuf};

use checkout::{Git, GitError, GitStep, step};

use crate::Observer;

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
	pub git: &'a dyn Git,
	pub git_dir: &'a Path,
	pub branch: &'a str,
	pub directory: &'a Path,
	pub start: Option<&'a str>,
	pub default_branch: &'a str,
	pub has_remote_branch: bool,
	pub existing: Existing,
	pub fetch: FetchMode,
	pub observer: &'a dyn Observer,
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

pub fn add(request: &AddRequest<'_>) -> Result<(), AddError> {
	match request.existing {
		Existing::SameBranch => return fetch(request).map_err(AddError::Git),
		Existing::OtherBranch => {
			return Err(AddError::Occupied(request.directory.to_path_buf()));
		}
		Existing::None => {}
	}
	fetch(request).map_err(AddError::Git)?;
	if request.has_remote_branch {
		checkout_remote_branch(request).map_err(AddError::Git)
	} else {
		create_branch(request).map_err(AddError::Git)
	}
}

fn fetch(request: &AddRequest<'_>) -> Result<(), GitError> {
	match step(
		request.git,
		request.git_dir,
		&GitStep::new("fetch", &["fetch", "--prune", "--quiet"]),
	) {
		Ok(_) => Ok(()),
		Err(error) if request.fetch == FetchMode::Tolerant => {
			request.observer.warn(&error.reason());
			Ok(())
		}
		Err(error) => Err(error),
	}
}

fn checkout_remote_branch(request: &AddRequest<'_>) -> Result<(), GitError> {
	let directory = request.directory.to_string_lossy();
	let remote = format!("origin/{}", request.branch);
	let upstream = format!("--set-upstream-to={remote}");
	let _ = step(
		request.git,
		request.git_dir,
		&GitStep::new(
			"worktree add",
			&["worktree", "add", "-B", request.branch, &directory, &remote],
		),
	)?;
	step(
		request.git,
		request.git_dir,
		&GitStep::new(
			"branch --set-upstream-to",
			&["branch", &upstream, request.branch],
		),
	)
	.map(|_| ())
}

fn create_branch(request: &AddRequest<'_>) -> Result<(), GitError> {
	let directory = request.directory.to_string_lossy();
	let start = request.start.unwrap_or(request.default_branch);
	step(
		request.git,
		request.git_dir,
		&GitStep::new(
			"worktree add",
			&["worktree", "add", "-b", request.branch, &directory, start],
		),
	)
	.map(|_| ())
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
