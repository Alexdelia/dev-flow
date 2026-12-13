use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::git_dir_of;

fn git_dir_at(path: &Path) {
	fs::create_dir_all(path.join("objects")).expect("objects dir");
	fs::write(path.join("HEAD"), "ref: refs/heads/main\n").expect("head");
	fs::write(path.join("config"), "[core]\n").expect("config");
}

#[test]
fn dot_bare_shape_is_found() {
	let dir = TempDir::new().expect("temp dir");
	git_dir_at(&dir.path().join(".bare"));
	assert_eq!(
		git_dir_of(dir.path()).expect("dot bare"),
		dir.path().join(".bare")
	);
}

#[test]
fn bare_at_root_shape_is_found() {
	let dir = TempDir::new().expect("temp dir");
	git_dir_at(dir.path());
	assert_eq!(git_dir_of(dir.path()).expect("bare at root"), dir.path());
}

#[test]
fn dot_bare_wins_when_both_shapes_exist() {
	let dir = TempDir::new().expect("temp dir");
	git_dir_at(dir.path());
	git_dir_at(&dir.path().join(".bare"));
	assert_eq!(
		git_dir_of(dir.path()).expect("dot bare wins"),
		dir.path().join(".bare")
	);
}

#[test]
fn plain_clone_is_not_a_bare_git_dir() {
	let dir = TempDir::new().expect("temp dir");
	git_dir_at(&dir.path().join(".git"));
	assert_eq!(
		git_dir_of(dir.path()).expect_err("plain clone").kind(),
		std::io::ErrorKind::NotFound
	);
}

#[test]
fn absent_root_is_not_a_git_dir() {
	let dir = TempDir::new().expect("temp dir");
	assert!(git_dir_of(dir.path()).is_err());
}

#[test]
fn error_names_both_candidate_paths() {
	let dir = TempDir::new().expect("temp dir");
	let message = git_dir_of(dir.path()).expect_err("absent").to_string();
	assert!(message.contains(".bare"));
	assert!(message.contains(dir.path().to_str().expect("utf-8 path")));
}
