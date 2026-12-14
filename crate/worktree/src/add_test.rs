use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use checkout::{Checkout, Git, GitOutput, GitStep};
use tempfile::TempDir;

use crate::add::{AddError, AddRequest, Existing, FetchMode, add, step_list};
use crate::test_git::FakeGit;

fn checkout() -> (TempDir, Checkout) {
	let dir = TempDir::new().expect("temp dir");
	let root = dir.path().join("repo");
	let bare = root.join(".bare");
	fs::create_dir_all(bare.join("objects")).expect("objects");
	fs::write(bare.join("HEAD"), "ref: refs/heads/main\n").expect("head");
	fs::write(bare.join("config"), "[core]\n").expect("config");
	let checkout = Checkout::open(root).expect("checkout");
	(dir, checkout)
}

fn add_remote_branch(checkout: &Checkout, branch: &str) {
	let path = checkout.git_dir().join("refs/remotes/origin").join(branch);
	fs::create_dir_all(path.parent().expect("parent")).expect("ref dir");
	fs::write(path, "0123456789abcdef0123456789abcdef01234567\n").expect("ref");
}

fn directory() -> PathBuf {
	PathBuf::from("/root/feature-x")
}

fn request<'a>(checkout: &'a Checkout, directory: &'a Path) -> AddRequest<'a> {
	AddRequest {
		checkout,
		branch: "feature/x",
		directory,
		start: None,
		default_branch: "main",
		existing: Existing::None,
		fetch: FetchMode::Strict,
	}
}

#[test]
fn a_new_branch_starts_from_the_default_branch() {
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git = FakeGit::new(Vec::new());
	add(&git, &request(&checkout, &directory)).expect("add");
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
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git = FakeGit::new(Vec::new());
	let mut add_request = request(&checkout, &directory);
	add_request.start = Some("release");
	add(&git, &add_request).expect("add");
	assert_eq!(
		git.command_list()[1],
		[
			"worktree",
			"add",
			"-b",
			"feature/x",
			"/root/feature-x",
			"release"
		]
	);
}

#[test]
fn a_remote_branch_gains_its_upstream() {
	let (_dir, checkout) = checkout();
	add_remote_branch(&checkout, "feature/x");
	let directory = directory();
	let git = FakeGit::new(Vec::new());
	add(&git, &request(&checkout, &directory)).expect("add");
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
fn the_remote_branch_is_read_after_the_fetch() {
	struct FetchingGit {
		ref_dir: PathBuf,
		call: RefCell<Vec<Vec<String>>>,
	}
	impl Git for FetchingGit {
		fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
			self.call.borrow_mut().push(step.argument.clone());
			if step.argument.first().map(String::as_str) == Some("fetch") {
				let ref_path = self.ref_dir.join("feature/x");
				fs::create_dir_all(ref_path.parent().expect("parent")).expect("ref dir");
				fs::write(ref_path, "sha\n").expect("ref");
			}
			Ok(GitOutput {
				passed: true,
				stdout: String::new(),
				stderr: String::new(),
			})
		}
	}
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git = FetchingGit {
		ref_dir: checkout.git_dir().join("refs/remotes/origin"),
		call: RefCell::new(Vec::new()),
	};
	add(&git, &request(&checkout, &directory)).expect("add");
	let call = git.call.into_inner();
	assert_eq!(call[1][2], "-B");
	assert_eq!(call[1][5], "origin/feature/x");
}

#[test]
fn an_existing_worktree_of_the_same_branch_touches_no_git() {
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git = FakeGit::new(Vec::new());
	let mut add_request = request(&checkout, &directory);
	add_request.existing = Existing::SameBranch;
	add(&git, &add_request).expect("add");
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn another_branch_at_the_path_is_refused_without_touching_git() {
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git = FakeGit::new(Vec::new());
	let mut add_request = request(&checkout, &directory);
	add_request.existing = Existing::OtherBranch;
	let error = add(&git, &add_request).expect_err("occupied");
	assert!(matches!(error, AddError::Occupied(_)));
	assert!(error.reason().contains(directory.to_str().expect("utf8")));
	assert_eq!(git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_failed_fetch_names_the_step() {
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git = FakeGit::new(vec![FakeGit::failed("no remote")]);
	let error = add(&git, &request(&checkout, &directory)).expect_err("fetch");
	assert_eq!(error.reason(), "git fetch failed: no remote");
}

#[test]
fn every_git_call_carries_its_name() {
	let (_dir, checkout) = checkout();
	add_remote_branch(&checkout, "feature/x");
	let directory = directory();
	let git = FakeGit::new(Vec::new());
	add(&git, &request(&checkout, &directory)).expect("add");
	assert_eq!(
		git.name_list(),
		["fetch", "worktree add", "branch --set-upstream-to"]
	);
}

#[test]
fn a_failed_worktree_add_stops_before_the_upstream() {
	let (_dir, checkout) = checkout();
	add_remote_branch(&checkout, "feature/x");
	let directory = directory();
	let git = FakeGit::new(vec![FakeGit::passed(""), FakeGit::failed("already exists")]);
	let error = add(&git, &request(&checkout, &directory)).expect_err("worktree add");
	assert!(error.reason().contains("git worktree add failed"));
	assert_eq!(git.command_list().len(), 2);
}

#[test]
fn the_step_list_holds_every_git_call_with_its_directory() {
	let (_dir, checkout) = checkout();
	add_remote_branch(&checkout, "feature/x");
	let directory = directory();
	let git_dir = checkout.git_dir().to_path_buf();
	let add_request = request(&checkout, &directory);
	let list = step_list(&add_request).expect("step list");
	assert_eq!(
		list,
		[
			GitStep::new(&git_dir, "fetch", &["fetch", "--prune", "--quiet"]),
			GitStep::new(
				&git_dir,
				"worktree add",
				&[
					"worktree",
					"add",
					"-B",
					"feature/x",
					"/root/feature-x",
					"origin/feature/x"
				],
			),
			GitStep::new(
				&git_dir,
				"branch --set-upstream-to",
				&["branch", "--set-upstream-to=origin/feature/x", "feature/x"],
			),
		]
	);
}

#[test]
fn a_tolerant_fetch_leaves_the_fetch_to_the_caller() {
	let (_dir, checkout) = checkout();
	let directory = directory();
	let git_dir = checkout.git_dir().to_path_buf();
	let mut add_request = request(&checkout, &directory);
	add_request.fetch = FetchMode::Tolerant;
	let list = step_list(&add_request).expect("step list");
	assert_eq!(
		list,
		[GitStep::new(
			&git_dir,
			"worktree add",
			&[
				"worktree",
				"add",
				"-b",
				"feature/x",
				"/root/feature-x",
				"main"
			],
		)]
	);
	let mut same_branch = request(&checkout, &directory);
	same_branch.fetch = FetchMode::Tolerant;
	same_branch.existing = Existing::SameBranch;
	assert_eq!(step_list(&same_branch).expect("step list"), []);
}

#[test]
fn the_step_list_refuses_another_branch_at_the_path() {
	let (_dir, checkout) = checkout();
	let directory = directory();
	let mut add_request = request(&checkout, &directory);
	add_request.existing = Existing::OtherBranch;
	let error = step_list(&add_request).expect_err("occupied");
	assert!(matches!(error, AddError::Occupied(_)));
}

#[test]
fn every_git_call_runs_in_the_git_dir() {
	let (_dir, checkout) = checkout();
	add_remote_branch(&checkout, "feature/x");
	let directory = directory();
	let git_dir = checkout.git_dir().to_path_buf();
	let git = FakeGit::new(Vec::new());
	add(&git, &request(&checkout, &directory)).expect("add");
	assert!(
		git.directory_list()
			.iter()
			.all(|directory| directory == &git_dir)
	);
	assert_eq!(git.directory_list().len(), 3);
}
