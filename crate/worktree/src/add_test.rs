use std::path::Path;

use checkout::GitStep;

use crate::add::{AddError, AddRequest, Existing, FetchMode, add, step_list};
use crate::test_git::FakeGit;

const GIT_DIR: &str = "/root/.bare";
const DIRECTORY: &str = "/root/feature-x";

fn request_with(
	fetch: FetchMode,
	existing: Existing,
	has_remote_branch: bool,
) -> AddRequest<'static> {
	AddRequest {
		git_dir: Path::new(GIT_DIR),
		branch: "feature/x",
		directory: Path::new(DIRECTORY),
		start: None,
		default_branch: "main",
		has_remote_branch,
		existing,
		fetch,
	}
}

fn request() -> AddRequest<'static> {
	request_with(FetchMode::Strict, Existing::None, false)
}

#[test]
fn a_new_branch_starts_from_the_default_branch() {
	let git = FakeGit::new(Vec::new());
	add(&git, &request()).expect("add");
	assert_eq!(
		git.command_list(),
		[
			vec!["fetch", "--prune", "--quiet"],
			vec![
				"worktree",
				"add",
				"-b",
				"feature/x",
				"/root/feature-x",
				"main"
			],
		]
	);
}

#[test]
fn a_new_branch_uses_the_named_start() {
	let git = FakeGit::new(Vec::new());
	let mut add_request = request();
	add_request.start = Some("develop");
	add(&git, &add_request).expect("add");
	assert_eq!(
		git.command_list()[1],
		[
			"worktree",
			"add",
			"-b",
			"feature/x",
			"/root/feature-x",
			"develop"
		]
	);
}

#[test]
fn a_remote_branch_gains_its_upstream() {
	let git = FakeGit::new(Vec::new());
	let add_request = request_with(FetchMode::Strict, Existing::None, true);
	add(&git, &add_request).expect("add");
	assert_eq!(
		git.command_list(),
		[
			vec!["fetch", "--prune", "--quiet"],
			vec![
				"worktree",
				"add",
				"-B",
				"feature/x",
				"/root/feature-x",
				"origin/feature/x"
			],
			vec!["branch", "--set-upstream-to=origin/feature/x", "feature/x"],
		]
	);
}

#[test]
fn an_existing_worktree_of_the_same_branch_only_fetches() {
	let git = FakeGit::new(Vec::new());
	let add_request = request_with(FetchMode::Strict, Existing::SameBranch, false);
	add(&git, &add_request).expect("add");
	assert_eq!(git.command_list(), [vec!["fetch", "--prune", "--quiet"]]);
}

#[test]
fn another_branch_at_the_path_is_refused_without_touching_git() {
	let git = FakeGit::new(Vec::new());
	let add_request = request_with(FetchMode::Strict, Existing::OtherBranch, false);
	let error = add(&git, &add_request).expect_err("occupied");
	assert!(matches!(error, AddError::Occupied(_)));
	assert!(error.reason().contains(DIRECTORY));
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_failed_fetch_names_the_step() {
	let git = FakeGit::new(vec![FakeGit::failed("no remote")]);
	let error = add(&git, &request()).expect_err("fetch");
	assert_eq!(error.reason(), "git fetch failed: no remote");
}

#[test]
fn every_git_call_carries_its_name() {
	let git = FakeGit::new(Vec::new());
	let add_request = request_with(FetchMode::Strict, Existing::None, true);
	add(&git, &add_request).expect("add");
	assert_eq!(
		git.name_list(),
		["fetch", "worktree add", "branch --set-upstream-to"]
	);
}

#[test]
fn a_failed_worktree_add_stops_before_the_upstream() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::failed("already exists")]);
	let add_request = request_with(FetchMode::Strict, Existing::None, true);
	let error = add(&git, &add_request).expect_err("worktree add");
	assert!(error.reason().contains("git worktree add failed"));
	assert_eq!(git.command_list().len(), 2);
}

#[test]
fn the_step_list_holds_every_git_call_with_its_directory() {
	let git = FakeGit::new(Vec::new());
	let add_request = request_with(FetchMode::Strict, Existing::None, true);
	let list = step_list(&add_request).expect("step list");
	assert_eq!(
		list,
		[
			GitStep::new(
				Path::new(GIT_DIR),
				"fetch",
				&["fetch", "--prune", "--quiet"]
			),
			GitStep::new(
				Path::new(GIT_DIR),
				"worktree add",
				&[
					"worktree",
					"add",
					"-B",
					"feature/x",
					DIRECTORY,
					"origin/feature/x"
				],
			),
			GitStep::new(
				Path::new(GIT_DIR),
				"branch --set-upstream-to",
				&["branch", "--set-upstream-to=origin/feature/x", "feature/x"],
			),
		]
	);
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_tolerant_fetch_leaves_the_fetch_to_the_caller() {
	let add_request = request_with(FetchMode::Tolerant, Existing::None, false);
	let list = step_list(&add_request).expect("step list");
	assert_eq!(
		list,
		[GitStep::new(
			Path::new(GIT_DIR),
			"worktree add",
			&["worktree", "add", "-b", "feature/x", DIRECTORY, "main"],
		)]
	);
	let same_branch = request_with(FetchMode::Tolerant, Existing::SameBranch, false);
	assert_eq!(step_list(&same_branch).expect("step list"), []);
}

#[test]
fn the_step_list_refuses_another_branch_at_the_path() {
	let add_request = request_with(FetchMode::Strict, Existing::OtherBranch, false);
	let error = step_list(&add_request).expect_err("occupied");
	assert!(matches!(error, AddError::Occupied(_)));
}

#[test]
fn every_git_call_runs_in_the_git_dir() {
	let git = FakeGit::new(Vec::new());
	let add_request = request_with(FetchMode::Strict, Existing::None, true);
	add(&git, &add_request).expect("add");
	assert!(
		git.directory_list()
			.iter()
			.all(|directory| directory == Path::new(GIT_DIR))
	);
	assert_eq!(git.directory_list().len(), 3);
}
