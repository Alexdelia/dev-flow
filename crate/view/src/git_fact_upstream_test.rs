use std::collections::BTreeSet;
use std::path::PathBuf;

use checkout::GitOutput;
use repo_list::Layout;

use crate::git_fact_test::{FakeGit, failed, git_facts, passed, row};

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
	let gone_facts = git_facts(&row(Some(Layout::Bare), Some(&directory)), &gone, &needed);
	assert_eq!(
		gone_facts.value_map.get("git.upstream").map(String::as_str),
		Some("gone")
	);
	assert_eq!(
		gone_facts.value_map.get("git.unpushed").map(String::as_str),
		Some("-")
	);
	assert_eq!(
		gone_facts.value_map.get("git.unpulled").map(String::as_str),
		Some("0")
	);
	assert!(gone_facts.failed_key_set.is_empty());
	assert_eq!(gone.call_list.borrow().len(), 2);

	let none = FakeGit::new(vec![]);
	let none_facts = git_facts(&row(Some(Layout::Bare), Some(&directory)), &none, &needed);
	assert_eq!(
		none_facts.value_map.get("git.upstream").map(String::as_str),
		Some("none")
	);
	assert_eq!(
		none_facts.value_map.get("git.unpushed").map(String::as_str),
		Some("-")
	);
	assert_eq!(
		none_facts.value_map.get("git.unpulled").map(String::as_str),
		Some("0")
	);
	assert!(none_facts.failed_key_set.is_empty());
	assert_eq!(none.call_list.borrow().len(), 2);
}

#[test]
fn failed_upstream_commands_mark_keys_failed() {
	let directory = PathBuf::from("/work/feature-x");
	let needed: BTreeSet<String> = ["git.upstream", "git.unpushed", "git.unpulled"]
		.into_iter()
		.map(str::to_owned)
		.collect();
	let git = FakeGit::new(vec![
		(
			vec!["config", "--get", "branch.feature/x.merge"],
			failed("fatal: not a git repository"),
		),
		(
			vec![
				"rev-parse",
				"--abbrev-ref",
				"--symbolic-full-name",
				"@{upstream}",
			],
			failed("fatal: not a git repository"),
		),
	]);
	let facts = git_facts(&row(Some(Layout::Bare), Some(&directory)), &git, &needed);
	assert!(facts.value_map.is_empty());
	assert_eq!(
		facts.failed_key_set,
		BTreeSet::from([
			String::from("git.unpulled"),
			String::from("git.unpushed"),
			String::from("git.upstream"),
		])
	);
}
