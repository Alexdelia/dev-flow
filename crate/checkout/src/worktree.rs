use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
	pub name: String,
	pub path: PathBuf,
	pub branch: Option<String>,
	pub operation_in_progress: bool,
	pub index_modified: Option<SystemTime>,
}
