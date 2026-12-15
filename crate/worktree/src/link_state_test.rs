use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use crate::link_record::RECORD_FILE;
use crate::link_state::{LinkState, link_state_list};
use crate::test_support::FakeWorktree;

fn write(path: &Path) {
	fs::create_dir_all(path.parent().expect("parent")).expect("dir");
	fs::write(path, "declared").expect("file");
}

#[test]
fn state_of_each_declared_file_is_named() {
	let fake = FakeWorktree::new();
	let dir = fake.link_dir();
	let worktree = fake.worktree();
	let store = fake.root().join("store");
	write(&store);
	for name in ["linked", "missing", "wrong", "blocked", "nested/deep/file"] {
		write(&dir.join(name));
	}
	symlink(&store, dir.join("from-store")).expect("link");
	symlink(fake.root().join("nowhere"), dir.join("dangling")).expect("dangling");
	symlink(&worktree, dir.join("dir-link")).expect("dir link");
	symlink(dir.join("linked"), worktree.join("linked")).expect("link");
	symlink(&store, worktree.join("wrong")).expect("wrong");
	fs::write(worktree.join("blocked"), "mine").expect("blocked");
	symlink(dir.join("from-store"), worktree.join("from-store")).expect("store link");
	assert_eq!(
		link_state_list(&dir, &worktree, &[]),
		[
			LinkState::Blocked(PathBuf::from("blocked")),
			LinkState::Linked(PathBuf::from("from-store")),
			LinkState::Linked(PathBuf::from("linked")),
			LinkState::Missing(PathBuf::from("missing")),
			LinkState::Missing(PathBuf::from("nested/deep/file")),
			LinkState::Wrong(PathBuf::from("wrong")),
		]
	);
}

#[test]
fn missing_link_dir_has_no_state() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	assert_eq!(
		link_state_list(&fake.root().join("link"), &worktree, &[]),
		[] as [LinkState; 0]
	);
}

#[test]
fn recorded_undeclared_link_is_stale() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let dir = fake.link_dir();
	write(&dir.join("CLAUDE.md"));
	symlink(dir.join("CLAUDE.md"), worktree.join("CLAUDE.md")).expect("link");
	symlink(dir.join("gone.md"), worktree.join("gone.md")).expect("gone");
	symlink(fake.root().join("elsewhere"), worktree.join("elsewhere.md")).expect("elsewhere");
	fs::write(worktree.join("regular.md"), "mine").expect("regular");
	let recorded = [
		PathBuf::from("CLAUDE.md"),
		PathBuf::from("gone.md"),
		PathBuf::from("elsewhere.md"),
		PathBuf::from("regular.md"),
		PathBuf::from("missing.md"),
	];
	assert_eq!(
		link_state_list(&dir, &worktree, &recorded),
		[
			LinkState::Stale(PathBuf::from("gone.md")),
			LinkState::Linked(PathBuf::from("CLAUDE.md")),
		]
	);
}

#[test]
fn relative_gitdir_is_followed() {
	let fake = FakeWorktree::new();
	let worktree = fake.root().join("worktree");
	fs::create_dir_all(&worktree).expect("worktree");
	let metadata = worktree.join("meta");
	fs::create_dir_all(&metadata).expect("metadata");
	fs::write(worktree.join(".git"), "gitdir: meta\n").expect("git file");
	fs::write(metadata.join(RECORD_FILE), "gone.md\n").expect("record");
	let dir = fake.link_dir();
	symlink(dir.join("gone.md"), worktree.join("gone.md")).expect("stale");
	assert_eq!(
		link_state_list(&dir, &worktree, &[PathBuf::from("gone.md")]),
		[LinkState::Stale(PathBuf::from("gone.md"))]
	);
}
