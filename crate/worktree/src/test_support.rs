use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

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
