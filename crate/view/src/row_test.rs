use std::cmp::Ordering;
use std::path::PathBuf;

use crate::row::Row;

fn row(id_folder: &str, goal: &str, wait: Option<&str>, updated: Option<&str>) -> Row {
	Row {
		repo: String::from("repo"),
		folder: id_folder.to_owned(),
		branch: id_folder.to_owned(),
		goal: goal.to_owned(),
		goal_name: None,
		status: None,
		task: None,
		wait: wait.map(str::to_owned),
		updated: updated.map(str::to_owned),
		next: None,
		question_count: 0,
		usage: None,
		sessions: Vec::new(),
		stalled: true,
		directory: None,
		state_folder: Some(PathBuf::from("/state/folder")),
		state_root: None,
		layout: None,
		default_branch: String::from("main"),
		plan_present: true,
		fact_map: std::collections::BTreeMap::new(),
		cell_state_map: std::collections::BTreeMap::new(),
		remote_map: std::collections::BTreeMap::new(),
		detail_list: Vec::new(),
	}
}

#[test]
fn row_id_and_present() {
	let mut value = row("feature-x", "3", Some("user"), None);
	assert_eq!(value.id(), "repo/feature-x");
	assert_eq!(Row::present(value.updated.as_deref()), "?");
	value.status = Some(String::from("build"));
	assert_eq!(Row::present(value.status.as_deref()), "build");
}

#[test]
fn rows_order_by_goal_wait_updated_and_id() {
	let mut rows = [
		row("z", "none", Some("user"), Some("2026-12-09")),
		row("b", "3", None, Some("2026-12-11")),
		row("a", "3", Some("user"), Some("2026-12-10")),
		row("c", "3", Some("user"), Some("2026-12-08")),
		row("d", "03", Some("user"), Some("2026-12-01")),
		row("e", "zzz", Some("agent"), Some("2026-12-06")),
	];
	rows.sort_by(Row::compare_rows);
	let order: Vec<String> = rows.iter().map(Row::id).collect();
	assert_eq!(
		order,
		["repo/d", "repo/a", "repo/c", "repo/b", "repo/e", "repo/z"]
	);
	assert_eq!(Row::compare_rows(&rows[0], &rows[1]), Ordering::Less);
}

#[test]
fn goal_name_splits_groups_with_same_number() {
	let left = row("a", "3", None, Some("2026-12-10"));
	let mut right = row("b", "3", None, Some("2026-12-09"));
	right.goal_name = Some(String::from("named"));
	assert_eq!(Row::compare_rows(&left, &right), Ordering::Less);
}
