use std::path::PathBuf;

use checkout::Checkout;

#[derive(Debug)]
pub enum PathError {
	UnknownBranch(String),
	Read(std::io::Error),
}

impl PathError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::UnknownBranch(branch) => format!("no worktree for branch {branch}"),
			Self::Read(error) => format!("cannot read the worktrees: {error}"),
		}
	}
}

pub fn path(checkout: &Checkout, branch: &str) -> Result<PathBuf, PathError> {
	checkout
		.worktree_for(branch)
		.map_err(PathError::Read)?
		.map(|worktree| worktree.path)
		.ok_or_else(|| PathError::UnknownBranch(branch.to_owned()))
}
