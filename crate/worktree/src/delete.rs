use std::path::{Path, PathBuf};

use checkout::{Git, GitError, GitOutput, GitStep, step};

pub struct DeleteRequest<'a> {
	pub git: &'a dyn Git,
	pub git_dir: &'a Path,
	pub worktree: &'a Path,
	pub branch: &'a str,
	pub default_branch: &'a str,
	pub force: bool,
	pub tracks_origin: bool,
}

#[derive(Debug)]
pub enum DeleteError {
	DefaultBranch(String),
	Dirty(PathBuf),
	Unpushed { branch: String, count: u64 },
	Git(GitError),
}

impl DeleteError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::DefaultBranch(branch) => {
				format!("{branch} is the default branch, not deleting it")
			}
			Self::Dirty(path) => format!(
				"{} has uncommitted changes, not deleting it; pass --force",
				path.display()
			),
			Self::Unpushed { branch, count } => format!(
				"{branch} has {count} commit(s) not on origin, not deleting it; pass --force"
			),
			Self::Git(error) => error.reason(),
		}
	}
}

pub fn delete(request: &DeleteRequest<'_>) -> Result<(), DeleteError> {
	if request.branch == request.default_branch {
		return Err(DeleteError::DefaultBranch(request.branch.to_owned()));
	}
	if !request.force {
		if dirty(request).map_err(DeleteError::Git)? {
			return Err(DeleteError::Dirty(request.worktree.to_path_buf()));
		}
		let count = unpushed(request).map_err(DeleteError::Git)?;
		if count > 0 {
			return Err(DeleteError::Unpushed {
				branch: request.branch.to_owned(),
				count,
			});
		}
	}
	remove_worktree(request).map_err(DeleteError::Git)?;
	remove_branch(request).map_err(DeleteError::Git)
}

fn dirty(request: &DeleteRequest<'_>) -> Result<bool, GitError> {
	step(
		request.git,
		request.worktree,
		&GitStep::new("status", &["status", "--porcelain"]),
	)
	.map(|output| !output.stdout.trim().is_empty())
}

fn unpushed(request: &DeleteRequest<'_>) -> Result<u64, GitError> {
	let upstream = if request.tracks_origin {
		format!("origin/{}", request.branch)
	} else {
		request.default_branch.to_owned()
	};
	let range = format!("{upstream}..{}", request.branch);
	let output = step(
		request.git,
		request.git_dir,
		&GitStep::new("rev-list", &["rev-list", "--count", &range]),
	)?;
	Ok(output.stdout.trim().parse().unwrap_or(0))
}

fn remove_worktree(request: &DeleteRequest<'_>) -> Result<(), GitError> {
	let directory = request.worktree.to_string_lossy();
	step(
		request.git,
		request.git_dir,
		&GitStep::new(
			"worktree remove",
			&["worktree", "remove", "--force", &directory],
		),
	)
	.map(|_| ())
}

fn remove_branch(request: &DeleteRequest<'_>) -> Result<(), GitError> {
	let output = request
		.git
		.run(
			request.git_dir,
			&GitStep::new(
				"branch --delete",
				&["branch", "--delete", "--force", request.branch],
			),
		)
		.map_err(GitError::Spawn)?;
	accept_missing(output, request.branch)
}

fn accept_missing(output: GitOutput, branch: &str) -> Result<(), GitError> {
	if output.passed {
		return Ok(());
	}
	let stderr = output.stderr;
	if stderr.contains(branch) && stderr.contains("not found") {
		return Ok(());
	}
	Err(GitError::Failed {
		step: "branch --delete",
		stderr,
	})
}

impl std::fmt::Debug for DeleteRequest<'_> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("DeleteRequest")
			.field("git_dir", &self.git_dir)
			.field("worktree", &self.worktree)
			.field("branch", &self.branch)
			.field("default_branch", &self.default_branch)
			.field("force", &self.force)
			.field("tracks_origin", &self.tracks_origin)
			.finish_non_exhaustive()
	}
}
