use std::cmp::Reverse;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::git_dir_of::git_dir_of;
use crate::worktree::Worktree;
use crate::{branch_dir, git_dir, ref_store, upstream};

const REMOTE_PREFIX: &str = "refs/remotes/origin";
const LOCAL_PREFIX: &str = "refs/heads";
const LOCKED_FILE: &str = "locked";
const ORIGIN: &str = "origin";

#[derive(Debug, Clone)]
pub struct Checkout {
	root: PathBuf,
	git_dir: PathBuf,
}

impl Checkout {
	#[must_use]
	pub const fn new(root: PathBuf, git_dir: PathBuf) -> Self {
		Self { root, git_dir }
	}

	pub fn open(root: PathBuf) -> io::Result<Self> {
		let git_dir = git_dir_of(&root)?;
		Ok(Self { root, git_dir })
	}

	#[must_use]
	pub fn root(&self) -> &Path {
		&self.root
	}

	#[must_use]
	pub fn git_dir(&self) -> &Path {
		&self.git_dir
	}

	pub fn worktree_list(&self) -> io::Result<Vec<Worktree>> {
		git_dir::read_worktree_list(&self.git_dir).map(|all| {
			let mut list: Vec<Worktree> = all
				.into_iter()
				.filter(|worktree| worktree.branch.is_some() && worktree.path.is_dir())
				.collect();
			list.sort_by_key(|worktree| (Reverse(worktree.index_modified), worktree.name.clone()));
			list
		})
	}

	pub fn present_worktree_list(&self) -> io::Result<Vec<Worktree>> {
		git_dir::read_worktree_list(&self.git_dir).map(|all| {
			all.into_iter()
				.filter(|worktree| worktree.path.is_dir())
				.collect()
		})
	}

	pub fn kept_worktree_list(&self) -> io::Result<Vec<Worktree>> {
		git_dir::read_complete_worktree_list(&self.git_dir).and_then(|all| {
			let mut kept_list = Vec::new();
			for worktree in all {
				match fs::metadata(&worktree.path) {
					Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
					Err(_) if !self.is_locked(&worktree.name) => {}
					_ => kept_list.push(worktree),
				}
			}
			Ok(kept_list)
		})
	}

	pub fn stale_worktree_list(&self) -> io::Result<Vec<String>> {
		git_dir::read_worktree_list(&self.git_dir).map(|all| {
			let mut list: Vec<String> = all
				.into_iter()
				.filter(|worktree| !worktree.path.is_dir() && !self.is_locked(&worktree.name))
				.map(|worktree| worktree.name)
				.collect();
			list.sort();
			list
		})
	}

	fn is_locked(&self, name: &str) -> bool {
		self.git_dir
			.join("worktrees")
			.join(name)
			.join(LOCKED_FILE)
			.exists()
	}

	#[must_use]
	pub fn active(&self, cwd: &Path) -> Option<Worktree> {
		let resolved_cwd = cwd.canonicalize().ok()?;
		self.worktree_list()
			.unwrap_or_default()
			.into_iter()
			.find(|worktree| {
				worktree
					.path
					.canonicalize()
					.is_ok_and(|path| resolved_cwd.starts_with(path))
			})
	}

	#[must_use]
	pub fn dir_for(&self, branch: &str) -> PathBuf {
		self.root.join(branch_dir::dir_name(branch))
	}

	pub fn worktree_for(&self, branch: &str) -> io::Result<Option<Worktree>> {
		self.worktree_list().map(|list| {
			list.into_iter()
				.find(|worktree| worktree.branch.as_deref() == Some(branch))
		})
	}

	pub fn remote_branch_list(&self) -> io::Result<Vec<String>> {
		ref_store::branch_list(&self.git_dir, REMOTE_PREFIX)
	}

	pub fn worktree_branch_list(&self) -> io::Result<Vec<String>> {
		self.worktree_list().map(|list| {
			list.into_iter()
				.filter_map(|worktree| worktree.branch)
				.collect()
		})
	}

	pub fn remote_branch_without_worktree_list(&self) -> io::Result<Vec<String>> {
		self.worktree_branch_list().and_then(|checked_out_list| {
			self.remote_branch_list().map(|remote_list| {
				remote_list
					.into_iter()
					.filter(|branch| !checked_out_list.contains(branch))
					.collect()
			})
		})
	}

	pub fn local_branch_list(&self) -> io::Result<Vec<String>> {
		ref_store::branch_list(&self.git_dir, LOCAL_PREFIX)
	}

	pub fn has_remote_branch(&self, branch: &str) -> io::Result<bool> {
		self.remote_branch_list()
			.map(|list| list.iter().any(|name| name == branch))
	}

	pub fn tracks_origin(&self, branch: &str) -> io::Result<bool> {
		self.upstream_remote(branch)
			.map(|remote| remote.as_deref() == Some(ORIGIN))
	}

	pub fn upstream_remote(&self, branch: &str) -> io::Result<Option<String>> {
		fs::read_to_string(self.git_dir.join("config"))
			.map(|config| upstream::remote(&config, branch))
	}

	pub fn upstream(&self, branch: &str) -> io::Result<Option<String>> {
		fs::read_to_string(self.git_dir.join("config"))
			.map(|config| upstream::merge_ref(&config, branch))
	}
}
