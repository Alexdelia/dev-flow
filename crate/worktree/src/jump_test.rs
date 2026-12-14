use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};

use checkout::Checkout;
use tempfile::TempDir;

use crate::jump::{JumpRequest, jump};
use crate::test_support::{FakePicker, add_worktree, fake_checkout};

#[test]
fn an_explicit_branch_writes_the_cwd_file() {
	let (_checkout_dir, checkout) = fake_checkout();
	let directory = add_worktree(&checkout, "x", "feature/x");
	let cwd_dir = TempDir::new().expect("temp dir");
	let cwd_file = cwd_dir.path().join("cwd");
	let picker = FakePicker::default();
	let request = JumpRequest {
		checkout: &checkout,
		branch: Some("feature/x"),
		picker: &picker,
		cwd_file: Some(&cwd_file),
	};
	let jumped = jump(&request).expect("jump").expect("a branch");
	assert_eq!(jumped, directory);
	assert_eq!(
		fs::read_to_string(&cwd_file).expect("cwd file"),
		directory.display().to_string()
	);
}

#[test]
fn the_picker_chooses_the_branch() {
	let (_checkout_dir, checkout) = fake_checkout();
	let directory = add_worktree(&checkout, "x", "feature/x");
	let picker = FakePicker {
		choice: Some(String::from("feature/x")),
		..FakePicker::default()
	};
	let request = JumpRequest {
		checkout: &checkout,
		branch: None,
		picker: &picker,
		cwd_file: None,
	};
	assert_eq!(jump(&request).expect("jump"), Some(directory));
}

#[test]
fn the_picker_offers_the_worktree_branches() {
	let (_checkout_dir, checkout) = fake_checkout();
	let _directory = add_worktree(&checkout, "x", "feature/x");
	let picker = FakePicker::default();
	let request = JumpRequest {
		checkout: &checkout,
		branch: None,
		picker: &picker,
		cwd_file: None,
	};
	let _ = jump(&request).expect("jump");
	assert_eq!(*picker.candidate.borrow(), [String::from("feature/x")]);
}

#[test]
fn a_cancelled_picker_leaves_an_empty_cwd_file() {
	let (_checkout_dir, checkout) = fake_checkout();
	let cwd_dir = TempDir::new().expect("temp dir");
	let cwd_file = cwd_dir.path().join("cwd");
	fs::write(&cwd_file, "/stale").expect("stale");
	let picker = FakePicker::default();
	let request = JumpRequest {
		checkout: &checkout,
		branch: None,
		picker: &picker,
		cwd_file: Some(&cwd_file),
	};
	assert_eq!(jump(&request).expect("jump"), None);
	assert_eq!(fs::read_to_string(&cwd_file).expect("cwd file"), "");
}

#[test]
fn an_unknown_explicit_branch_is_an_error() {
	let (_checkout_dir, checkout) = fake_checkout();
	let picker = FakePicker::default();
	let request = JumpRequest {
		checkout: &checkout,
		branch: Some("absent"),
		picker: &picker,
		cwd_file: None,
	};
	assert!(jump(&request).is_err());
}

#[test]
fn a_non_utf8_worktree_path_is_written_raw() {
	let base = TempDir::new().expect("temp dir");
	let root = base.path().join(OsString::from_vec(b"raw-\xff".to_vec()));
	let git_dir = root.join(".bare");
	let metadata = git_dir.join("worktrees").join("x");
	let directory = root.join("feature-x");
	fs::create_dir_all(&metadata).expect("metadata");
	fs::create_dir_all(&directory).expect("worktree");
	fs::write(metadata.join("gitdir"), "../../../feature-x/.git\n").expect("gitdir");
	fs::write(metadata.join("HEAD"), "ref: refs/heads/feature/x\n").expect("head");
	fs::write(metadata.join("index"), "").expect("index");
	let checkout = Checkout::new(root, git_dir);
	let cwd_dir = TempDir::new().expect("temp dir");
	let cwd_file = cwd_dir.path().join("cwd");
	let picker = FakePicker::default();
	let request = JumpRequest {
		checkout: &checkout,
		branch: Some("feature/x"),
		picker: &picker,
		cwd_file: Some(&cwd_file),
	};
	let jumped = jump(&request).expect("jump").expect("a branch");
	assert_eq!(jumped, directory);
	assert_eq!(
		fs::read(&cwd_file).expect("cwd file"),
		directory.as_os_str().as_bytes()
	);
}
