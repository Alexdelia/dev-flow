use std::path::Path;

use checkout::{GitOutput, GitStep};

use crate::delete::{DeleteError, DeleteRequest, check_step_list, delete, step_list, verdict};
use crate::test_git::FakeGit;

const GIT_DIR: &str = "/root/.bare";
const WORKTREE: &str = "/root/feature-x";

fn request() -> DeleteRequest<'static> {
	DeleteRequest {
		git_dir: Path::new(GIT_DIR),
		worktree: Path::new(WORKTREE),
		branch: "feature/x",
		default_branch: "main",
		force: false,
		origin_branch: true,
	}
}

fn output(stdout: &str) -> GitOutput {
	FakeGit::passed(stdout)
}

#[test]
fn the_default_branch_is_refused_without_touching_git() {
	let git = FakeGit::new(Vec::new());
	let mut delete_request = request();
	delete_request.branch = "main";
	let error = delete(&git, &delete_request).expect_err("default branch");
	assert!(matches!(error, DeleteError::DefaultBranch(_)));
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_dirty_worktree_is_refused() {
	let git = FakeGit::new(vec![FakeGit::passed(" M src/lib.rs\n")]);
	let error = delete(&git, &request()).expect_err("dirty");
	assert!(matches!(error, DeleteError::Dirty(_)));
	assert_eq!(git.command_list().len(), 2);
}

#[test]
fn commits_missing_from_origin_are_refused() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::passed("2\n")]);
	let error = delete(&git, &request()).expect_err("unpushed");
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
	delete(&git, &request()).expect("delete");
	assert_eq!(
		git.command_list(),
		[
			vec!["status", "--porcelain"],
			vec![
				"rev-list",
				"--count",
				"feature/x",
				"^main",
				"^origin/feature/x"
			],
			vec!["worktree", "remove", "--force", WORKTREE],
			vec!["branch", "--delete", "--force", "feature/x"],
		]
	);
}

#[test]
fn force_skips_both_checks() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::passed("")]);
	let mut delete_request = request();
	delete_request.force = true;
	delete(&git, &delete_request).expect("forced");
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
	let mut delete_request = request();
	delete_request.origin_branch = false;
	delete(&git, &delete_request).expect("delete");
	assert_eq!(
		git.command_list()[1],
		vec!["rev-list", "--count", "feature/x", "^main"]
	);
}

#[test]
fn a_branch_already_gone_is_accepted() {
	let git = FakeGit::new(vec![
		FakeGit::passed(""),
		FakeGit::passed(""),
		FakeGit::failed("error: branch 'feature/x' not found."),
	]);
	let mut delete_request = request();
	delete_request.force = true;
	delete(&git, &delete_request).expect("gone branch");
}

#[test]
fn a_failed_worktree_removal_names_the_step() {
	let git = FakeGit::new(vec![FakeGit::failed("locked")]);
	let mut delete_request = request();
	delete_request.force = true;
	let error = delete(&git, &delete_request).expect_err("locked");
	assert!(
		error
			.reason()
			.contains("git worktree remove failed: locked")
	);
}

#[test]
fn the_check_step_list_holds_the_status_and_the_rev_list() {
	assert_eq!(
		check_step_list(&request()),
		[
			GitStep::new(Path::new(WORKTREE), "status", &["status", "--porcelain"]),
			GitStep::new(
				Path::new(GIT_DIR),
				"rev-list",
				&[
					"rev-list",
					"--count",
					"feature/x",
					"^main",
					"^origin/feature/x"
				],
			),
		]
	);
}

#[test]
fn a_forced_delete_plans_no_check() {
	let mut delete_request = request();
	delete_request.force = true;
	assert_eq!(check_step_list(&delete_request), []);
}

#[test]
fn the_step_list_holds_the_removal_and_the_branch_delete() {
	assert_eq!(
		step_list(&request()),
		[
			GitStep::new(
				Path::new(GIT_DIR),
				"worktree remove",
				&["worktree", "remove", "--force", WORKTREE],
			),
			GitStep::new(
				Path::new(GIT_DIR),
				"branch --delete",
				&["branch", "--delete", "--force", "feature/x"],
			),
		]
	);
}

#[test]
fn the_verdict_refuses_a_dirty_worktree_from_its_output() {
	let error =
		verdict(&request(), &[output(" M src/lib.rs\n"), output("0\n")]).expect_err("dirty");
	assert!(matches!(error, DeleteError::Dirty(_)));
	assert!(error.reason().contains(WORKTREE));
}

#[test]
fn the_verdict_counts_unpushed_commits_from_its_output() {
	let error = verdict(&request(), &[output(""), output("3\n")]).expect_err("unpushed");
	match error {
		DeleteError::Unpushed { count, branch } => {
			assert_eq!(count, 3);
			assert_eq!(branch, "feature/x");
		}
		other => panic!("expected unpushed, got {other:?}"),
	}
}

#[test]
fn the_verdict_passes_a_clean_pushed_branch() {
	verdict(&request(), &[output(""), output("0\n")]).expect("clean");
}

#[test]
fn the_verdict_refuses_a_short_check_list() {
	let error = verdict(&request(), &[output("")]).expect_err("incomplete");
	assert!(matches!(error, DeleteError::IncompleteCheck));
}

#[test]
fn the_verdict_refuses_the_default_branch() {
	let mut delete_request = request();
	delete_request.branch = "main";
	let error = verdict(&delete_request, &[]).expect_err("default branch");
	assert!(matches!(error, DeleteError::DefaultBranch(_)));
}

#[test]
fn the_verdict_passes_a_forced_delete_without_checks() {
	let mut delete_request = request();
	delete_request.force = true;
	verdict(&delete_request, &[]).expect("forced");
}

#[test]
fn the_status_runs_in_the_worktree_and_the_rest_in_the_git_dir() {
	let git = FakeGit::new(vec![
		FakeGit::passed(""),
		FakeGit::passed("0\n"),
		FakeGit::passed(""),
		FakeGit::passed(""),
	]);
	delete(&git, &request()).expect("delete");
	let directory_list = git.directory_list();
	let directory_list: Vec<&Path> = directory_list
		.iter()
		.map(std::path::PathBuf::as_path)
		.collect();
	assert_eq!(
		directory_list,
		[
			Path::new(WORKTREE),
			Path::new(GIT_DIR),
			Path::new(GIT_DIR),
			Path::new(GIT_DIR),
		]
	);
}
