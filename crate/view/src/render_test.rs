use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};

use crate::board::{Board, SessionEntry};
use crate::render::render;
use crate::row::Row;

fn row(
	folder: &str,
	goal: &str,
	goal_name: Option<&str>,
	status: &str,
	task: Option<&str>,
	wait: Option<&str>,
	updated: Option<&str>,
	question_count: usize,
	next: Option<&str>,
	usage: Option<&str>,
	sessions: Vec<SessionEntry>,
) -> Row {
	Row {
		repo: String::from("alpha"),
		folder: folder.to_owned(),
		branch: folder.to_owned(),
		goal: goal.to_owned(),
		goal_name: goal_name.map(str::to_owned),
		status: Some(status.to_owned()),
		task: task.map(str::to_owned),
		wait: wait.map(str::to_owned),
		updated: updated.map(str::to_owned),
		next: next.map(str::to_owned),
		question_count,
		usage: usage.map(str::to_owned),
		stalled: sessions.is_empty(),
		sessions,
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
				Some("toolkit on cli-core"),
				"build",
				Some("3/5"),
				Some("user"),
				Some("2026-12-10"),
				1,
				Some("user commits Task 3: on go"),
				Some("usage 290 tok  3.0 min  0.75 usd"),
				vec![session("abcdefgh123", SessionStatus::Working, "/work/a")],
			),
			row(
				"agent-new",
				"3",
				Some("toolkit on cli-core"),
				"review",
				Some("4/5"),
				Some("agent"),
				Some("2026-12-11"),
				0,
				Some("review Task 4"),
				None,
				Vec::new(),
			),
			row(
				"loose",
				"none",
				None,
				"plan",
				None,
				Some("none"),
				Some("2026-12-07"),
				0,
				Some("write plan"),
				None,
				vec![session("1234567890", SessionStatus::Waiting, "/work/b")],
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
				Some("first name"),
				"build",
				Some("1/2"),
				Some("none"),
				Some("2026-12-02"),
				0,
				Some("one"),
				None,
				Vec::new(),
			),
			row(
				"second",
				"9",
				Some("second name"),
				"build",
				Some("1/2"),
				Some("none"),
				Some("2026-12-01"),
				0,
				Some("two"),
				None,
				Vec::new(),
			),
			row(
				"unknown",
				"9",
				None,
				"build",
				Some("1/2"),
				Some("none"),
				Some("2026-12-01"),
				0,
				Some("three"),
				None,
				Vec::new(),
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
