use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};

use crate::board::{Board, SessionEntry};
use crate::render::render;
use crate::row::Row;

#[derive(Default)]
struct RowSpec<'a> {
	goal_name: Option<&'a str>,
	task: Option<&'a str>,
	wait: Option<&'a str>,
	updated: Option<&'a str>,
	question_count: usize,
	next: Option<&'a str>,
	usage: Option<&'a str>,
	sessions: Vec<SessionEntry>,
}

fn row(folder: &str, goal: &str, status: &str, spec: RowSpec<'_>) -> Row {
	Row {
		repo: String::from("alpha"),
		folder: folder.to_owned(),
		branch: folder.to_owned(),
		goal: goal.to_owned(),
		goal_name: spec.goal_name.map(str::to_owned),
		status: Some(status.to_owned()),
		task: spec.task.map(str::to_owned),
		wait: spec.wait.map(str::to_owned),
		updated: spec.updated.map(str::to_owned),
		next: spec.next.map(str::to_owned),
		question_count: spec.question_count,
		usage: spec.usage.map(str::to_owned),
		stalled: spec.sessions.is_empty(),
		sessions: spec.sessions,
		directory: None,
		state_folder: None,
		state_root: None,
		layout: None,
	}
}

fn session(id: &str, status: SessionStatus, cwd: &str) -> SessionEntry {
	SessionEntry {
		id: id.to_owned(),
		record: SessionRecord {
			cwd: PathBuf::from(cwd),
			status,
			time: 10,
			activity: None,
		},
	}
}

#[test]
fn empty_board_renders_empty_text() {
	let board = Board {
		row_list: Vec::new(),
		waiting_list: Vec::new(),
		action_list: Vec::new(),
		proposal_count: 0,
	};
	assert_eq!(render(&board), "");
}

#[test]
fn renders_grouped_table_sessions_stalled_proposals_and_waiting_footer() {
	let board = Board {
		row_list: vec![
			row(
				"user-new",
				"3",
				"build",
				RowSpec {
					goal_name: Some("toolkit on cli-core"),
					task: Some("3/5"),
					wait: Some("user"),
					updated: Some("2026-12-10"),
					question_count: 1,
					next: Some("user commits Task 3: on go"),
					usage: Some("usage 290 tok  3.0 min  0.75 usd"),
					sessions: vec![session("abcdefgh123", SessionStatus::Working, "/work/a")],
				},
			),
			row(
				"agent-new",
				"3",
				"review",
				RowSpec {
					goal_name: Some("toolkit on cli-core"),
					task: Some("4/5"),
					wait: Some("agent"),
					updated: Some("2026-12-11"),
					next: Some("review Task 4"),
					..RowSpec::default()
				},
			),
			row(
				"loose",
				"none",
				"plan",
				RowSpec {
					wait: Some("none"),
					updated: Some("2026-12-07"),
					next: Some("write plan"),
					sessions: vec![session("1234567890", SessionStatus::Waiting, "/work/b")],
					..RowSpec::default()
				},
			),
		],
		waiting_list: vec![session(
			"fedcba987654",
			SessionStatus::Waiting,
			"/work/unassociated",
		)],
		action_list: Vec::new(),
		proposal_count: 2,
	};
	let expected = concat!(
		"3 toolkit on cli-core\n",
		"  alpha/user-new   build   3/5  wait user   2026-12-10  q1  user commits Task 3: on go\n",
		"    usage 290 tok  3.0 min  0.75 usd\n",
		"    session abcdefgh working\n",
		"  alpha/agent-new  review  4/5  wait agent  2026-12-11  q0  review Task 4\n",
		"    stalled\n",
		"none\n",
		"  alpha/loose      plan    ?    wait none   2026-12-07  q0  write plan\n",
		"    session 12345678 waiting\n",
		"\n",
		"proposal: 2 open\n",
		"waiting fedcba987654 /work/unassociated\n",
	);
	assert_eq!(render(&board), expected);
}

#[test]
fn splits_groups_with_the_same_goal_number_and_different_names() {
	let board = Board {
		row_list: vec![
			row(
				"first",
				"9",
				"build",
				RowSpec {
					goal_name: Some("first name"),
					task: Some("1/2"),
					wait: Some("none"),
					updated: Some("2026-12-02"),
					next: Some("one"),
					..RowSpec::default()
				},
			),
			row(
				"second",
				"9",
				"build",
				RowSpec {
					goal_name: Some("second name"),
					task: Some("1/2"),
					wait: Some("none"),
					updated: Some("2026-12-01"),
					next: Some("two"),
					..RowSpec::default()
				},
			),
			row(
				"unknown",
				"9",
				"build",
				RowSpec {
					task: Some("1/2"),
					wait: Some("none"),
					updated: Some("2026-12-01"),
					next: Some("three"),
					..RowSpec::default()
				},
			),
		],
		waiting_list: Vec::new(),
		action_list: Vec::new(),
		proposal_count: 0,
	};
	let text = render(&board);
	assert!(text.contains("9 first name\n"));
	assert!(text.contains("9 second name\n"));
	assert!(text.contains("9 (unknown goal)\n"));
	assert_eq!(text.matches("\n    stalled\n").count(), 3);
}
