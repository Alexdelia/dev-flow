use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use tempfile::TempDir;

use crate::Checkout;
use crate::branch_dir::dir_name;

const HEAD_PREFIX: &str = "ref: refs/heads/";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

pub(crate) struct FakeCheckout {
	dir: TempDir,
}

impl FakeCheckout {
	pub(crate) fn new() -> Self {
		let dir = TempDir::new().unwrap();
		fs::create_dir_all(dir.path().join(".bare")).unwrap();
		Self { dir }
	}

	pub(crate) fn root(&self) -> &Path {
		self.dir.path()
	}

	pub(crate) fn git_dir(&self) -> PathBuf {
		self.root().join(".bare")
	}

	pub(crate) fn checkout(&self) -> Checkout {
		Checkout::new(self.root().to_path_buf(), self.git_dir())
	}

	pub(crate) fn worktree(&self, name: &str, branch: &str, index_modified: Option<SystemTime>) {
		let dir = self.root().join(dir_name(branch));
		fs::create_dir_all(&dir).unwrap();
		self.metadata(
			name,
			&dir,
			&format!("{HEAD_PREFIX}{branch}\n"),
			index_modified,
		);
	}

	pub(crate) fn detached_worktree(&self, name: &str) {
		let dir = self.root().join(name);
		fs::create_dir_all(&dir).unwrap();
		self.metadata(name, &dir, &format!("{SHA}\n"), None);
	}

	pub(crate) fn operation_worktree(&self, name: &str, file: &str, content: &str) {
		self.detached_worktree(name);
		self.write(
			&format!(".bare/worktrees/{name}/{file}"),
			&format!("{content}\n"),
		);
	}

	pub(crate) fn orphan_worktree(&self, name: &str, branch: &str) {
		let dir = self.root().join(dir_name(branch));
		self.metadata(name, &dir, &format!("{HEAD_PREFIX}{branch}\n"), None);
	}

	pub(crate) fn relative_worktree(&self, name: &str, branch: &str) {
		let dir = self.root().join(dir_name(branch));
		fs::create_dir_all(&dir).unwrap();
		let gitdir = format!("../../.././{}/.git\n", dir_name(branch));
		self.metadata_with(name, &gitdir, &format!("{HEAD_PREFIX}{branch}\n"), None);
	}

	pub(crate) fn half_written_worktree(&self, name: &str) {
		let dir = self.metadata_dir(name);
		fs::create_dir_all(&dir).unwrap();
		fs::write(dir.join("HEAD"), format!("{HEAD_PREFIX}half\n")).unwrap();
	}

	pub(crate) fn half_written_worktree_without_head(&self, name: &str) {
		let dir = self.metadata_dir(name);
		fs::create_dir_all(&dir).unwrap();
		fs::write(
			dir.join("gitdir"),
			format!("{}\n", self.root().join("half/.git").display()),
		)
		.unwrap();
	}

	pub(crate) fn directory_gitdir_worktree(&self, name: &str) {
		let dir = self.metadata_dir(name);
		fs::create_dir_all(dir.join("gitdir")).unwrap();
		fs::write(dir.join("HEAD"), format!("{HEAD_PREFIX}dir\n")).unwrap();
	}

	pub(crate) fn loose_ref(&self, name: &str) {
		self.write(&format!(".bare/{name}"), &format!("{SHA}\n"));
	}

	pub(crate) fn packed_ref_file(&self, body: &str) {
		self.write(".bare/packed-refs", body);
	}

	pub(crate) fn corrupt_packed_ref_file(&self) {
		let path = self.root().join(".bare/packed-refs");
		fs::write(path, [0xff, 0xfe, b'\n']).unwrap();
	}

	pub(crate) fn config(&self, body: &str) {
		self.write(".bare/config", body);
	}

	fn metadata_dir(&self, name: &str) -> PathBuf {
		self.root().join(".bare/worktrees").join(name)
	}

	fn metadata(
		&self,
		name: &str,
		worktree_dir: &Path,
		head: &str,
		index_modified: Option<SystemTime>,
	) {
		let git_file = worktree_dir.join(".git");
		self.metadata_with(
			name,
			&format!("{}\n", git_file.display()),
			head,
			index_modified,
		);
	}

	fn metadata_with(
		&self,
		name: &str,
		gitdir: &str,
		head: &str,
		index_modified: Option<SystemTime>,
	) {
		let dir = self.metadata_dir(name);
		fs::create_dir_all(&dir).unwrap();
		fs::write(dir.join("gitdir"), gitdir).unwrap();
		fs::write(dir.join("HEAD"), head).unwrap();
		if let Some(time) = index_modified {
			File::create(dir.join("index"))
				.unwrap()
				.set_modified(time)
				.unwrap();
		}
	}

	pub(crate) fn write(&self, relative: &str, body: &str) {
		let path = self.root().join(relative);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, body).unwrap();
	}
}
