use std::collections::BTreeMap;

use crate::frontmatter::{Frontmatter, goal_names, open_question_count};

#[test]
fn parses_frontmatter_fields_and_trims_trailing_whitespace() {
	let text = "---\ngoal: 3 \nrepo: alpha\nbranch: feature/x\nstatus: build\ntask: 1/2\nwait: user \nupdated: 2026-12-01 \nnext: one\ttwo\nignored: no\n---\nbody: goal: 9\n";
	let frontmatter = Frontmatter::parse(text);
	assert_eq!(frontmatter.goal.as_deref(), Some("3"));
	assert_eq!(frontmatter.repo.as_deref(), Some("alpha"));
	assert_eq!(frontmatter.branch.as_deref(), Some("feature/x"));
	assert_eq!(frontmatter.status.as_deref(), Some("build"));
	assert_eq!(frontmatter.task.as_deref(), Some("1/2"));
	assert_eq!(frontmatter.wait.as_deref(), Some("user"));
	assert_eq!(frontmatter.updated.as_deref(), Some("2026-12-01"));
	assert_eq!(frontmatter.next.as_deref(), Some("one two"));
}

#[test]
fn parses_fields_without_space_and_missing_fields_are_none() {
	let frontmatter = Frontmatter::parse("---\ngoal:3\nnext:   keep\n---\n");
	assert_eq!(frontmatter.goal.as_deref(), Some("3"));
	assert_eq!(frontmatter.next.as_deref(), Some("  keep"));
	assert_eq!(frontmatter.status, None);
	assert_eq!(frontmatter.branch, None);
}

#[test]
fn no_frontmatter_is_empty() {
	assert_eq!(
		Frontmatter::parse("text\ngoal: 3\n"),
		Frontmatter::default()
	);
}

#[test]
fn open_questions_count_empty_answers() {
	let text = "## one\nanswer: ok\n\n## two\nanswer:\n\n## three\nanswer:   \n\nanswer: done\n";
	assert_eq!(open_question_count(text), 2);
}

#[test]
fn goal_names_read_only_sub_goal_numbers() {
	let text = "# Goal\n\n## Sub-goal\n\n3. toolkit on cli-core\n   status: active\n4. toolkit environment matches prod, preflight passes\n5. parallel work (worktree)\n\n## Design\n\n1. design note\n3. must not rename\n6. must not invent\n";
	let names = goal_names(text);
	let expected = BTreeMap::from([
		(String::from("3"), String::from("toolkit on cli-core")),
		(
			String::from("4"),
			String::from("toolkit environment matches prod"),
		),
		(String::from("5"), String::from("parallel work")),
	]);
	assert_eq!(names, expected);
}
