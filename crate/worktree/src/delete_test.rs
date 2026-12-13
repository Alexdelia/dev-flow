use std::path::Path;

use crate::delete::{DeleteError, DeleteRequest, delete};
use crate::test_git::FakeGit;

const WORKTREE: &str = "/root/feature-x";

fn request(git: &FakeGit) -> DeleteRequest<'_> {
	DeleteRequest {
		git,
		git_dir: Path::new("/root/.bare"),
		worktree: Path::new(WORKTREE),
		branch: "feature/x",
		default_branch: "main",
		force: false,
		tracks_origin: true,
	}
}

#[test]
fn the_default_branch_is_refused_without_touching_git() {
	let git = FakeGit::new(Vec::new());
	let mut delete_request = request(&git);
	delete_request.branch = "main";
	let error = delete(&delete_request).expect_err("default branch");
	assert!(matches!(error, DeleteError::DefaultBranch(_)));
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_dirty_worktree_is_refused() {
	let git = FakeGit::new(vec![FakeGit::passed(" M src/lib.rs\n")]);
	let error = delete(&request(&git)).expect_err("dirty");
	assert!(matches!(error, DeleteError::Dirty(_)));
	assert_eq!(git.command_list().len(), 1);
}

#[test]
fn commits_missing_from_origin_are_refused() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::passed("2\n")]);
	let error = delete(&request(&git)).expect_err("unpushed");
	match error {
		DeleteError::Unpushed { count, .. } => assert_eq!(count, 2),
		other => panic!("expected unpushed, got {other:?}"),
	}
}

#[test]
fn a_clean_pushed_branch_is_removed_with_its_worktree() {
	let git = FakeGit::new(vec![
		FakeGit::passed(""),
		FakeGit::passed("0\n"),
		FakeGit::passed(""),
		FakeGit::passed(""),
	]);
	delete(&request(&git)).expect("delete");
	assert_eq!(
		git.command_list(),
		[
			vec!["status", "--porcelain"],
			vec!["rev-list", "--count", "origin/feature/x..feature/x"],
			vec!["worktree", "remove", "--force", WORKTREE],
			vec!["branch", "--delete", "--force", "feature/x"],
		]
	);
}

#[test]
fn force_skips_both_checks() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::passed("")]);
	let mut delete_request = request(&git);
	delete_request.force = true;
	delete(&delete_request).expect("forced");
	assert_eq!(
		git.command_list(),
		[
			vec!["worktree", "remove", "--force", WORKTREE],
			vec!["branch", "--delete", "--force", "feature/x"],
		]
	);
}

#[test]
fn a_branch_without_origin_is_counted_against_the_default_branch() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::passed("0\n")]);
	let mut delete_request = request(&git);
	delete_request.tracks_origin = false;
	delete(&delete_request).expect("delete");
	assert_eq!(
		git.command_list()[1],
		vec!["rev-list", "--count", "main..feature/x"]
	);
}

#[test]
fn a_branch_already_gone_is_accepted() {
	let git = FakeGit::new(vec![
		FakeGit::passed(""),
		FakeGit::passed(""),
		FakeGit::failed("error: branch 'feature/x' not found."),
	]);
	let mut delete_request = request(&git);
	delete_request.force = true;
	delete(&delete_request).expect("gone branch");
}

#[test]
fn a_failed_worktree_removal_names_the_step() {
	let git = FakeGit::new(vec![FakeGit::failed("locked")]);
	let mut delete_request = request(&git);
	delete_request.force = true;
	let error = delete(&delete_request).expect_err("locked");
	assert!(
		error
			.reason()
			.contains("git worktree remove failed: locked")
	);
}
