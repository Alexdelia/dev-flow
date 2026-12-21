use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use checkout::{Git, GitOutput, GitStep};
use repo_list::Layout;

use crate::git_fact::{GitFacts, row_facts};
use crate::row::Row;

const TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) struct FakeGit {
	pub(crate) call_list: RefCell<Vec<Vec<String>>>,
	output_list: Vec<(Vec<String>, GitOutput)>,
	timeout_record: RefCell<Vec<Option<Duration>>>,
}

impl FakeGit {
	pub(crate) fn new(output_list: Vec<(Vec<&str>, GitOutput)>) -> Self {
		let output_list = output_list
			.into_iter()
			.map(|(argument, output)| (argument.into_iter().map(str::to_owned).collect(), output))
			.collect();
		Self {
			call_list: RefCell::new(Vec::new()),
			output_list,
			timeout_record: RefCell::new(Vec::new()),
		}
	}
}

impl Git for FakeGit {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		self.call_list.borrow_mut().push(step.argument.clone());
		self.timeout_record.borrow_mut().push(step.timeout);
		for (argument, output) in &self.output_list {
			if argument == &step.argument {
				return Ok(output.clone());
			}
		}
		Ok(GitOutput::default())
	}
}

pub(crate) fn passed(stdout: &str) -> GitOutput {
	GitOutput {
		passed: true,
		stdout: stdout.to_owned(),
		stderr: String::new(),
	}
}

pub(crate) fn failed(stderr: &str) -> GitOutput {
	GitOutput {
		passed: false,
		stdout: String::new(),
		stderr: stderr.to_owned(),
	}
}

pub(crate) fn row(layout: Option<Layout>, directory: Option<&Path>) -> Row {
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
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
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

pub(crate) fn git_facts(row: &Row, git: &dyn Git, needed: &BTreeSet<String>) -> GitFacts {
	row_facts(row, git, needed, TIMEOUT)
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
	let facts = git_facts(
		&row(Some(Layout::Bare), Some(&directory)),
		&git,
		&all_keys(),
	);
	let values = &facts.value_map;
	assert_eq!(values.get("git.dirty").map(String::as_str), Some("2"));
	assert_eq!(values.get("git.unpushed").map(String::as_str), Some("3"));
	assert_eq!(values.get("git.unpulled").map(String::as_str), Some("2"));
	assert_eq!(
		values.get("git.upstream").map(String::as_str),
		Some("present")
	);
	assert_eq!(
		values.get("git.default_unpulled").map(String::as_str),
		Some("4")
	);
	assert_eq!(
		values.get("git.default_unmerged").map(String::as_str),
		Some("5")
	);
	assert_eq!(
		values.get("git.commit_age").map(String::as_str),
		Some("2026-12-16")
	);
	assert!(facts.failed_key_set.is_empty());
	assert_eq!(git.call_list.borrow().len(), 8);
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
	let facts = git_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &needed);
	assert!(facts.value_map.is_empty());
	assert_eq!(
		facts.failed_key_set.into_iter().collect::<Vec<String>>(),
		[String::from("git.commit_age"), String::from("git.dirty")]
	);
}

#[test]
fn failed_call_marks_key_failed_and_timeout_is_forwarded() {
	let directory = PathBuf::from("/work/feature-x");
	let needed = BTreeSet::from([String::from("git.dirty")]);
	let git = FakeGit::new(vec![(
		vec!["status", "--porcelain"],
		failed("fatal: not a git repository"),
	)]);
	let facts = row_facts(
		&row(Some(Layout::Bare), Some(&directory)),
		&git,
		&needed,
		Duration::from_secs(7),
	);
	assert!(facts.value_map.is_empty());
	assert_eq!(
		facts.failed_key_set.into_iter().collect::<Vec<String>>(),
		[String::from("git.dirty")]
	);
	assert_eq!(
		*git.timeout_record.borrow(),
		vec![Some(Duration::from_secs(7))]
	);
}

#[test]
fn unused_keys_run_no_command() {
	let directory = PathBuf::from("/work/feature-x");
	let git = FakeGit::new(vec![(vec!["status", "--porcelain"], passed(" M a.rs\n"))]);
	let needed = BTreeSet::from([String::from("git.dirty")]);
	let facts = git_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &needed);
	assert_eq!(facts.value_map.len(), 1);
	assert_eq!(git.call_list.borrow().len(), 1);
	let unpushed = BTreeSet::from([String::from("git.unpushed")]);
	let git = FakeGit::new(vec![]);
	let _ = git_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &unpushed);
	assert_eq!(git.call_list.borrow().len(), 1);
	assert_eq!(git.call_list.borrow()[0][0], "rev-parse");
	let git = FakeGit::new(vec![]);
	let facts = git_facts(
		&row(Some(Layout::Bare), Some(&directory)),
		&git,
		&BTreeSet::new(),
	);
	assert!(facts.value_map.is_empty());
	assert!(git.call_list.borrow().is_empty());
}

#[test]
fn non_bare_or_directory_less_rows_have_no_git_facts() {
	let directory = PathBuf::from("/work/feature-x");
	let needed = all_keys();
	let plain = row(Some(Layout::Plain), Some(&directory));
	let plain_git = FakeGit::new(vec![]);
	assert!(git_facts(&plain, &plain_git, &needed).value_map.is_empty());
	assert!(plain_git.call_list.borrow().is_empty());

	let folder = row(Some(Layout::Bare), None);
	let folder_git = FakeGit::new(vec![]);
	assert!(
		git_facts(&folder, &folder_git, &needed)
			.value_map
			.is_empty()
	);
	assert!(folder_git.call_list.borrow().is_empty());
}
