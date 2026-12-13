use std::path::Path;

use crate::SILENT;
use crate::add::{AddError, AddRequest, Existing, FetchMode, add};
use crate::observer::Observer;
use crate::test_git::FakeGit;

fn request<'a>(git: &'a FakeGit, directory: &'a Path) -> AddRequest<'a> {
	request_with(git, directory, FetchMode::Strict, &SILENT)
}

fn request_with<'a>(
	git: &'a FakeGit,
	directory: &'a Path,
	fetch: FetchMode,
	observer: &'a dyn Observer,
) -> AddRequest<'a> {
	AddRequest {
		git,
		git_dir: Path::new("/root/.bare"),
		branch: "feature/x",
		directory,
		start: None,
		default_branch: "main",
		has_remote_branch: false,
		existing: Existing::None,
		fetch,
		observer,
	}
}

#[derive(Debug, Default)]
struct Recording(std::cell::RefCell<Vec<String>>);

impl Observer for Recording {
	fn warn(&self, message: &str) {
		self.0.borrow_mut().push(message.to_owned());
	}
}

#[test]
fn a_new_branch_starts_from_the_default_branch() {
	let git = FakeGit::new(Vec::new());
	let directory = Path::new("/root/feature-x");
	add(&request(&git, directory)).expect("add");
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
	let directory = Path::new("/root/feature-x");
	let mut add_request = request(&git, directory);
	add_request.start = Some("develop");
	add(&add_request).expect("add");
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
	let directory = Path::new("/root/feature-x");
	let mut add_request = request(&git, directory);
	add_request.has_remote_branch = true;
	add(&add_request).expect("add");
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
	let directory = Path::new("/root/feature-x");
	let mut add_request = request(&git, directory);
	add_request.existing = Existing::SameBranch;
	add(&add_request).expect("add");
	assert_eq!(git.command_list(), [vec!["fetch", "--prune", "--quiet"]]);
}

#[test]
fn another_branch_at_the_path_is_refused_without_touching_git() {
	let git = FakeGit::new(Vec::new());
	let directory = Path::new("/root/feature-x");
	let mut add_request = request(&git, directory);
	add_request.existing = Existing::OtherBranch;
	let error = add(&add_request).expect_err("occupied");
	assert!(matches!(error, AddError::Occupied(_)));
	assert!(error.reason().contains("/root/feature-x"));
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_failed_fetch_names_the_step() {
	let git = FakeGit::new(vec![FakeGit::failed("no remote")]);
	let directory = Path::new("/root/feature-x");
	let error = add(&request(&git, directory)).expect_err("fetch");
	assert_eq!(error.reason(), "git fetch failed: no remote");
}

#[test]
fn every_git_call_carries_its_name() {
	let git = FakeGit::new(Vec::new());
	let directory = Path::new("/root/feature-x");
	let mut add_request = request(&git, directory);
	add_request.has_remote_branch = true;
	add(&add_request).expect("add");
	assert_eq!(
		git.name_list(),
		["fetch", "worktree add", "branch --set-upstream-to"]
	);
}

#[test]
fn a_tolerant_fetch_warns_and_goes_on() {
	let git = FakeGit::new(vec![FakeGit::failed("no remote")]);
	let recording = Recording::default();
	let directory = Path::new("/root/feature-x");
	let add_request = request_with(&git, directory, FetchMode::Tolerant, &recording);
	add(&add_request).expect("add");
	assert_eq!(
		recording.0.into_inner(),
		[String::from("git fetch failed: no remote")]
	);
	assert_eq!(git.command_list().len(), 2);
}

#[test]
fn a_failed_worktree_add_stops_before_the_upstream() {
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::failed("already exists")]);
	let directory = Path::new("/root/feature-x");
	let mut add_request = request(&git, directory);
	add_request.has_remote_branch = true;
	let error = add(&add_request).expect_err("worktree add");
	assert!(error.reason().contains("git worktree add failed"));
	assert_eq!(git.command_list().len(), 2);
}
