use std::path::{Path, PathBuf};

use checkout::{Git, GitError, GitOutput, GitStep, step};

pub struct DeleteRequest<'a> {
	pub git_dir: &'a Path,
	pub worktree: &'a Path,
	pub branch: &'a str,
	pub default_branch: &'a str,
	pub force: bool,
	pub origin_branch: bool,
}

#[derive(Debug)]
pub enum DeleteError {
	DefaultBranch(String),
	Dirty(PathBuf),
	Unpushed { branch: String, count: u64 },
	IncompleteCheck,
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
				"{branch} has {count} commit(s) not on origin or the default branch, not deleting it; pass --force"
			),
			Self::IncompleteCheck => String::from("delete checks produced incomplete output"),
			Self::Git(error) => error.reason(),
		}
	}
}

pub fn delete(git: &dyn Git, request: &DeleteRequest<'_>) -> Result<(), DeleteError> {
	if request.branch == request.default_branch {
		return Err(DeleteError::DefaultBranch(request.branch.to_owned()));
	}
	let mut check = Vec::new();
	for git_step in check_step_list(request) {
		check.push(step(git, &git_step).map_err(DeleteError::Git)?);
	}
	verdict(request, &check)?;
	let _ = step(git, &removal_step(request)).map_err(DeleteError::Git)?;
	let output = git
		.run(&branch_step(request))
		.map_err(|error| DeleteError::Git(GitError::Spawn(error)))?;
	accept_missing(output, request.branch).map_err(DeleteError::Git)
}

#[must_use]
pub fn check_step_list(request: &DeleteRequest<'_>) -> Vec<GitStep> {
	if request.force {
		return Vec::new();
	}
	vec![status_step(request), rev_list_step(request)]
}

pub fn verdict(request: &DeleteRequest<'_>, check: &[GitOutput]) -> Result<(), DeleteError> {
	if request.branch == request.default_branch {
		return Err(DeleteError::DefaultBranch(request.branch.to_owned()));
	}
	if request.force {
		return Ok(());
	}
	let [status, rev_list, ..] = check else {
		return Err(DeleteError::IncompleteCheck);
	};
	if !status.stdout.trim().is_empty() {
		return Err(DeleteError::Dirty(request.worktree.to_path_buf()));
	}
	let count = rev_list
		.stdout
		.trim()
		.parse()
		.map_err(|_| DeleteError::IncompleteCheck)?;
	if count > 0 {
		return Err(DeleteError::Unpushed {
			branch: request.branch.to_owned(),
			count,
		});
	}
	Ok(())
}

#[must_use]
pub fn step_list(request: &DeleteRequest<'_>) -> Vec<GitStep> {
	vec![removal_step(request), branch_step(request)]
}

#[must_use]
pub fn removal_step(request: &DeleteRequest<'_>) -> GitStep {
	let directory = request.worktree.to_string_lossy();
	GitStep::new(
		request.git_dir,
		"worktree remove",
		&["worktree", "remove", "--force", &directory],
	)
}

#[must_use]
pub fn branch_step(request: &DeleteRequest<'_>) -> GitStep {
	GitStep::new(
		request.git_dir,
		"branch --delete",
		&["branch", "--delete", "--force", request.branch],
	)
}

fn status_step(request: &DeleteRequest<'_>) -> GitStep {
	GitStep::new(request.worktree, "status", &["status", "--porcelain"])
}

fn rev_list_step(request: &DeleteRequest<'_>) -> GitStep {
	let mut argument = vec![
		String::from("rev-list"),
		String::from("--count"),
		request.branch.to_owned(),
		format!("^{}", request.default_branch),
	];
	if request.origin_branch {
		argument.push(format!("^origin/{}", request.branch));
	}
	let argument_list: Vec<&str> = argument.iter().map(String::as_str).collect();
	GitStep::new(request.git_dir, "rev-list", &argument_list)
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
			.field("origin_branch", &self.origin_branch)
			.finish_non_exhaustive()
	}
}
