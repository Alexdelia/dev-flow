use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::row::Row;
use crate::status_command::{detail_line, expand_command, first_line};

fn row(directory: Option<&str>) -> Row {
	Row {
		repo: String::from("dev-flow"),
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
		directory: directory.map(PathBuf::from),
		state_folder: None,
		state_root: None,
		layout: None,
		default_branch: String::from("main"),
		plan_present: false,
		fact_map: BTreeMap::new(),
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	}
}

#[test]
fn expands_every_placeholder_and_leaves_literals_alone() {
	let template: Vec<String> = [
		"provider",
		"--branch",
		"{branch}",
		"repo={repo}",
		"{folder}",
		"cwd={worktree}",
		"literal",
	]
	.into_iter()
	.map(str::to_owned)
	.collect();
	let expanded = expand_command(&template, &row(Some("/work/feature-x")));
	assert_eq!(
		expanded,
		[
			"provider",
			"--branch",
			"feature/x",
			"repo=dev-flow",
			"feature-x",
			"cwd=/work/feature-x",
			"literal",
		]
	);
	let without_directory = expand_command(&template, &row(None));
	assert_eq!(
		without_directory,
		[
			"provider",
			"--branch",
			"feature/x",
			"repo=dev-flow",
			"feature-x",
			"cwd=",
			"literal",
		]
	);
	let mut placeholder_branch = row(Some("/work/feature-x"));
	placeholder_branch.branch = String::from("feature/{repo}");
	let nested = expand_command(
		&[String::from("provider"), String::from("{branch}")],
		&placeholder_branch,
	);
	assert_eq!(nested, ["provider", "feature/{repo}"]);
}

#[test]
fn first_line_trims_and_skips_empty_lines() {
	assert_eq!(first_line("\n  first line  \nsecond\n"), "first line");
	assert_eq!(first_line("single"), "single");
	assert_eq!(first_line(" \n\t\n"), "");
	assert_eq!(
		detail_line("\n  first line  \nsecond\n", "fallback"),
		"first line"
	);
	assert_eq!(detail_line(" \n\t\n", "fallback"), "fallback");
}
