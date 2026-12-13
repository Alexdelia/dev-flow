use std::fs;
use std::path::{Path, PathBuf};

use checkout::Checkout;
use tempfile::TempDir;

use crate::Picker;

pub(crate) struct FakeWorktree {
	pub(crate) dir: TempDir,
}

impl FakeWorktree {
	pub(crate) fn new() -> Self {
		Self {
			dir: TempDir::new().expect("temp dir"),
		}
	}

	pub(crate) fn root(&self) -> &Path {
		self.dir.path()
	}

	pub(crate) fn link_dir(&self) -> PathBuf {
		let path = self.root().join("link");
		fs::create_dir_all(&path).expect("link dir");
		path
	}

	pub(crate) fn declare(&self, relative: &str) -> PathBuf {
		let path = self.link_dir().join(relative);
		fs::create_dir_all(path.parent().expect("parent")).expect("declared dir");
		fs::write(&path, relative).expect("declared file");
		path
	}

	pub(crate) fn worktree(&self) -> PathBuf {
		let path = self.root().join("worktree");
		let metadata = self.root().join("metadata");
		fs::create_dir_all(&metadata).expect("metadata");
		fs::create_dir_all(&path).expect("worktree");
		fs::write(
			path.join(".git"),
			format!("gitdir: {}\n", metadata.display()),
		)
		.expect("git file");
		path
	}

	pub(crate) fn record(link_dir: &Path) -> PathBuf {
		crate::record_path(link_dir).expect("record path")
	}
}

pub(crate) fn fake_checkout() -> (TempDir, Checkout) {
	let dir = TempDir::new().expect("temp dir");
	let root = dir.path().to_path_buf();
	let git_dir = root.join(".bare");
	fs::create_dir_all(git_dir.join("worktrees")).expect("worktrees");
	let checkout = Checkout::new(root, git_dir);
	(dir, checkout)
}

pub(crate) fn add_worktree(checkout: &Checkout, name: &str, branch: &str) -> PathBuf {
	let path = checkout.root().join(branch.replace('/', "-"));
	fs::create_dir_all(&path).expect("worktree dir");
	let metadata = checkout.git_dir().join("worktrees").join(name);
	fs::create_dir_all(&metadata).expect("metadata");
	fs::write(
		metadata.join("gitdir"),
		format!("{}/.git\n", path.display()),
	)
	.expect("gitdir");
	fs::write(metadata.join("HEAD"), format!("ref: refs/heads/{branch}\n")).expect("head");
	fs::write(metadata.join("index"), "").expect("index");
	path
}

#[derive(Debug, Default)]
pub(crate) struct FakePicker {
	pub(crate) choice: Option<String>,
	pub(crate) candidate: std::cell::RefCell<Vec<String>>,
}

impl Picker for FakePicker {
	fn pick(&self, candidate: &[String]) -> std::io::Result<Option<String>> {
		self.candidate.borrow_mut().extend_from_slice(candidate);
		Ok(self.choice.clone())
	}
}
