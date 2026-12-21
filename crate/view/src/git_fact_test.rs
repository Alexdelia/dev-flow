use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use checkout::{Git, GitOutput, GitStep};
use repo_list::{Layout, RepoList, RootConfig};

use crate::git_fact::{needed_key_set, row_facts};
use crate::row::Row;
use crate::test_support::{NoopGit, Workspace, load_board};

struct FakeGit {
	call_list: RefCell<Vec<Vec<String>>>,
	output_list: Vec<(Vec<String>, GitOutput)>,
}

impl FakeGit {
	fn new(output_list: Vec<(Vec<&str>, GitOutput)>) -> Self {
		let output_list = output_list
			.into_iter()
			.map(|(argument, output)| (argument.into_iter().map(str::to_owned).collect(), output))
			.collect();
		Self {
			call_list: RefCell::new(Vec::new()),
			output_list,
		}
	}
}

impl Git for FakeGit {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		self.call_list.borrow_mut().push(step.argument.clone());
		for (argument, output) in &self.output_list {
			if argument == &step.argument {
				return Ok(output.clone());
			}
		}
		Ok(GitOutput::default())
	}
}

fn passed(stdout: &str) -> GitOutput {
	GitOutput {
		passed: true,
		stdout: stdout.to_owned(),
		stderr: String::new(),
	}
}

fn row(layout: Option<Layout>, directory: Option<&Path>) -> Row {
	Row {
		repo: String::from("work"),
		folder: String::from("feature-x"),
		branch: String::from("feature/x"),
		goal: String::from("none"),
		goal_name: None,
		status: None,
		task: None,
		wait: None,
		updated: None,
		next: None,
		question_count: 0,
		usage: None,
		sessions: Vec::new(),
		stalled: true,
		directory: directory.map(Path::to_path_buf),
		state_folder: None,
		state_root: None,
		layout,
		default_branch: String::from("main"),
		plan_present: false,
		fact_map: BTreeMap::new(),
	}
}

fn all_keys() -> BTreeSet<String> {
	[
		"git.dirty",
		"git.unpushed",
		"git.unpulled",
		"git.upstream",
		"git.default_unpulled",
		"git.default_unmerged",
		"git.commit_age",
	]
	.into_iter()
	.map(str::to_owned)
	.collect()
}

#[test]
fn computes_needed_git_facts_through_the_runner() {
	let git = FakeGit::new(vec![
		(
			vec!["status", "--porcelain"],
			passed(" M a.rs\n?? b.rs\n\n"),
		),
		(
			vec!["config", "--get", "branch.feature/x.merge"],
			passed("refs/heads/main\n"),
		),
		(
			vec![
				"rev-parse",
				"--abbrev-ref",
				"--symbolic-full-name",
				"@{upstream}",
			],
			passed("origin/feature/x\n"),
		),
		(
			vec!["rev-list", "--count", "@{upstream}..HEAD"],
			passed("3\n"),
		),
		(
			vec!["rev-list", "--count", "HEAD..@{upstream}"],
			passed("2\n"),
		),
		(
			vec!["rev-list", "--count", "main..origin/main"],
			passed("4\n"),
		),
		(
			vec!["rev-list", "--count", "HEAD..origin/main"],
			passed("5\n"),
		),
		(
			vec!["log", "-1", "--format=%cs", "HEAD"],
			passed("2026-12-16\n"),
		),
	]);
	let directory = PathBuf::from("/work/feature-x");
	let facts = row_facts(
		&row(Some(Layout::Bare), Some(&directory)),
		&git,
		&all_keys(),
	);
	assert_eq!(facts.get("git.dirty").map(String::as_str), Some("2"));
	assert_eq!(facts.get("git.unpushed").map(String::as_str), Some("3"));
	assert_eq!(facts.get("git.unpulled").map(String::as_str), Some("2"));
	assert_eq!(
		facts.get("git.upstream").map(String::as_str),
		Some("present")
	);
	assert_eq!(
		facts.get("git.default_unpulled").map(String::as_str),
		Some("4")
	);
	assert_eq!(
		facts.get("git.default_unmerged").map(String::as_str),
		Some("5")
	);
	assert_eq!(
		facts.get("git.commit_age").map(String::as_str),
		Some("2026-12-16")
	);
	assert_eq!(git.call_list.borrow().len(), 8);
}

#[test]
fn gone_and_missing_upstream_do_not_run_rev_list() {
	let directory = PathBuf::from("/work/feature-x");
	let needed: BTreeSet<String> = ["git.upstream", "git.unpushed", "git.unpulled"]
		.into_iter()
		.map(str::to_owned)
		.collect();
	let gone = FakeGit::new(vec![
		(
			vec!["config", "--get", "branch.feature/x.merge"],
			passed("refs/heads/main\n"),
		),
		(
			vec![
				"rev-parse",
				"--abbrev-ref",
				"--symbolic-full-name",
				"@{upstream}",
			],
			GitOutput::default(),
		),
	]);
	let facts = row_facts(&row(Some(Layout::Bare), Some(&directory)), &gone, &needed);
	assert_eq!(facts.get("git.upstream").map(String::as_str), Some("gone"));
	assert_eq!(facts.get("git.unpushed").map(String::as_str), Some("-"));
	assert_eq!(facts.get("git.unpulled").map(String::as_str), Some("0"));
	assert_eq!(gone.call_list.borrow().len(), 2);

	let none = FakeGit::new(vec![]);
	let facts = row_facts(&row(Some(Layout::Bare), Some(&directory)), &none, &needed);
	assert_eq!(facts.get("git.upstream").map(String::as_str), Some("none"));
	assert_eq!(facts.get("git.unpushed").map(String::as_str), Some("-"));
	assert_eq!(facts.get("git.unpulled").map(String::as_str), Some("0"));
	assert_eq!(none.call_list.borrow().len(), 2);
}

#[test]
fn failed_or_empty_commands_omit_their_keys() {
	let directory = PathBuf::from("/work/feature-x");
	let needed: BTreeSet<String> = [
		"git.dirty",
		"git.default_unpulled",
		"git.default_unmerged",
		"git.commit_age",
	]
	.into_iter()
	.map(str::to_owned)
	.collect();
	let git = FakeGit::new(vec![
		(vec!["status", "--porcelain"], GitOutput::default()),
		(
			vec!["rev-list", "--count", "main..origin/main"],
			passed("\n"),
		),
		(
			vec!["rev-list", "--count", "HEAD..origin/main"],
			passed("not-a-number\n"),
		),
	]);
	let facts = row_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &needed);
	assert!(facts.is_empty());
}

#[test]
fn unused_facts_make_no_calls() {
	let directory = PathBuf::from("/work/feature-x");
	let git = FakeGit::new(vec![(vec!["status", "--porcelain"], passed(" M a.rs\n"))]);
	let needed = BTreeSet::from([String::from("git.dirty")]);
	let facts = row_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &needed);
	assert_eq!(facts.len(), 1);
	assert_eq!(git.call_list.borrow().len(), 1);
	let unpushed = BTreeSet::from([String::from("git.unpushed")]);
	let git = FakeGit::new(vec![]);
	let _ = row_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &unpushed);
	assert_eq!(git.call_list.borrow().len(), 1);
	assert_eq!(git.call_list.borrow()[0][0], "rev-parse");
	let git = FakeGit::new(vec![]);
	let facts = row_facts(
		&row(Some(Layout::Bare), Some(&directory)),
		&git,
		&BTreeSet::new(),
	);
	assert!(facts.is_empty());
	assert!(git.call_list.borrow().is_empty());
}

#[test]
fn non_bare_or_directory_less_rows_have_no_git_facts() {
	let directory = PathBuf::from("/work/feature-x");
	let needed = all_keys();
	let plain = row(Some(Layout::Plain), Some(&directory));
	let plain_git = FakeGit::new(vec![]);
	assert!(row_facts(&plain, &plain_git, &needed).is_empty());
	assert!(plain_git.call_list.borrow().is_empty());

	let folder = row(Some(Layout::Bare), None);
	let folder_git = FakeGit::new(vec![]);
	assert!(row_facts(&folder, &folder_git, &needed).is_empty());
	assert!(folder_git.call_list.borrow().is_empty());
}

#[test]
fn needed_keys_come_from_columns_and_section_conditions() {
	let text = r#"{"version":1,"root":[{"name":"dev","path":"/tmp","state_root":null,"column":["status","git.dirty"],"section":[{"name":"pushed","tone":"active","when":[{"git.unpushed":"0"},{"wait":"user"}]}]}],"repo":{}}"#;
	let list = RepoList::parse(text).expect("list");
	let root: &RootConfig = &list.root[0];
	let needed = needed_key_set(root);
	let expected: BTreeSet<String> = ["git.dirty", "git.unpushed"]
		.into_iter()
		.map(str::to_owned)
		.collect();
	assert_eq!(needed, expected);

	let default_text =
		r#"{"version":1,"root":[{"name":"p","path":"/tmp","state_root":null}],"repo":{}}"#;
	let default_list = RepoList::parse(default_text).expect("list");
	assert!(needed_key_set(&default_list.root[0]).is_empty());
}

#[test]
fn default_root_board_makes_zero_git_calls() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = workspace.list();
	let git = NoopGit::new();
	let board = load_board(&list, "p", &[], &git);
	assert_eq!(board.rows().len(), 1);
	assert!(git.call_list.borrow().is_empty());

	let text = format!(
		r#"{{"version":1,"root":[{{"name":"dev","path":"{}","state_root":null,"column":["git.dirty"]}}],"repo":{{"dev":{{"layout":"bare"}}}}}}"#,
		workspace.p_root.display()
	);
	let list = RepoList::parse(&text).expect("list");
	let git = NoopGit::new();
	let column_board = load_board(&list, "dev", &[], &git);
	assert_eq!(column_board.rows().len(), 1);
	assert_eq!(git.call_list.borrow().len(), 1);
}
