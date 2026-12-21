use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};

use crate::board::SessionEntry;
use crate::fact::fact_map;
use crate::row::Row;

fn row() -> Row {
	Row {
		repo: String::from("dev"),
		folder: String::from("feature-x"),
		branch: String::from("feature/x"),
		goal: String::from("3"),
		goal_name: None,
		status: Some(String::from("build")),
		task: Some(String::from("1/2")),
		wait: Some(String::from("user")),
		updated: Some(String::from("2026-12-10")),
		next: Some(String::from("link")),
		question_count: 2,
		usage: None,
		sessions: Vec::new(),
		stalled: true,
		directory: None,
		state_folder: None,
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

fn session(id: &str, status: SessionStatus) -> SessionEntry {
	SessionEntry {
		id: id.to_owned(),
		record: SessionRecord {
			cwd: PathBuf::from("/work"),
			status,
			time: 10,
			activity: None,
		},
	}
}

#[test]
fn facts_expose_plan_frontmatter_and_question() {
	let facts = fact_map(&row());
	assert_eq!(facts.get("plan").map(String::as_str), Some("present"));
	assert_eq!(facts.get("status").map(String::as_str), Some("build"));
	assert_eq!(facts.get("wait").map(String::as_str), Some("user"));
	assert_eq!(facts.get("task").map(String::as_str), Some("1/2"));
	assert_eq!(facts.get("updated").map(String::as_str), Some("2026-12-10"));
	assert_eq!(facts.get("next").map(String::as_str), Some("link"));
	assert_eq!(facts.get("goal").map(String::as_str), Some("3"));
	assert_eq!(facts.get("question").map(String::as_str), Some("2"));
	assert_eq!(facts.get("session").map(String::as_str), Some("none"));
}

#[test]
fn missing_plan_is_missing_and_no_session_is_none() {
	let mut row = row();
	row.plan_present = false;
	row.goal.clear();
	row.status = None;
	row.task = None;
	row.wait = None;
	row.updated = None;
	row.next = None;
	row.question_count = 0;
	let facts = fact_map(&row);
	assert_eq!(facts.get("plan").map(String::as_str), Some("missing"));
	assert_eq!(facts.get("status"), None);
	assert_eq!(facts.get("wait"), None);
	assert_eq!(facts.get("question").map(String::as_str), Some("0"));
}

#[test]
fn waiting_session_wins_over_working() {
	let mut row = row();
	row.sessions = vec![
		session("a", SessionStatus::Working),
		session("b", SessionStatus::Waiting),
	];
	assert_eq!(
		fact_map(&row).get("session").map(String::as_str),
		Some("waiting")
	);
	row.sessions = vec![session("a", SessionStatus::Working)];
	assert_eq!(
		fact_map(&row).get("session").map(String::as_str),
		Some("working")
	);
}
