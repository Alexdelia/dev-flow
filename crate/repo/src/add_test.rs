use std::fs;

use tempfile::TempDir;

use crate::add::{AddError, AddRequest, add};
use crate::test_git::FakeGit;

fn request<'a>(git: &'a FakeGit, root: &'a std::path::Path) -> AddRequest<'a> {
	AddRequest {
		git,
		root,
		url: "git@github.com:Alexdelia/x.git",
	}
}

#[test]
fn a_local_repo_gets_the_layout_the_refspec_and_a_main_worktree() {
	let dir = TempDir::new().expect("temp dir");
	let git = FakeGit::new(vec![
		FakeGit::passed(""),
		FakeGit::passed("sha1\n"),
		FakeGit::passed(""),
		FakeGit::passed(""),
	]);
	let main = add(&request(&git, dir.path())).expect("add");
	assert_eq!(main, dir.path().join("main"));
	assert_eq!(
		git.command_list(),
		[
			vec![
				"clone",
				"--bare",
				"git@github.com:Alexdelia/x.git",
				&format!("{}/.bare", dir.path().display()),
			],
			vec!["rev-parse", "--show-object-format"],
			vec![
				"config",
				"remote.origin.fetch",
				"+refs/heads/*:refs/remotes/origin/*",
			],
			vec!["worktree", "add", &format!("{}/main", dir.path().display()),],
		]
	);
	assert_eq!(
		fs::read_to_string(dir.path().join(".git")).expect("git file"),
		"gitdir: ./.bare\n"
	);
}

#[test]
fn an_existing_bare_dir_is_refused_without_touching_git() {
	let dir = TempDir::new().expect("temp dir");
	fs::create_dir_all(dir.path().join(".bare")).expect("bare dir");
	let git = FakeGit::new(Vec::new());
	let error = add(&request(&git, dir.path())).expect_err("exists");
	assert!(matches!(error, AddError::Exists(_)));
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_sha256_repo_is_removed_and_refused() {
	let dir = TempDir::new().expect("temp dir");
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::passed("sha256\n")]);
	let error = add(&request(&git, dir.path())).expect_err("sha256");
	assert!(matches!(error, AddError::ObjectFormat(_)));
	assert!(error.reason().contains("sha256"));
	assert!(!dir.path().join(".bare").exists());
	assert!(!dir.path().join(".git").exists());
}

#[test]
fn a_failed_clone_names_the_step() {
	let dir = TempDir::new().expect("temp dir");
	let git = FakeGit::new(vec![FakeGit::failed("repository not found")]);
	let error = add(&request(&git, dir.path())).expect_err("clone");
	assert!(error.reason().contains("git clone --bare failed"));
	assert!(error.reason().contains("repository not found"));
}
