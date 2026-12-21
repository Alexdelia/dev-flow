use std::collections::BTreeMap;
use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};
use ui::{Plain, Serializer, StyledLine};

use crate::board::{Board, SessionEntry};
use crate::cell_state::CellState;
use crate::render::render;
use crate::row::Row;
use crate::theme::THEME;

const NOW_SECOND: i64 = 1_797_395_700;

fn row(folder: &str) -> Row {
	let mut row = Row {
		repo: String::from("alpha"),
		folder: folder.to_owned(),
		branch: folder.to_owned(),
		goal: String::from("3"),
		goal_name: None,
		status: Some(String::from("build")),
		task: None,
		wait: Some(String::from("user")),
		updated: None,
		next: None,
		question_count: 0,
		usage: None,
		sessions: Vec::new(),
		stalled: true,
		directory: None,
		state_folder: Some(PathBuf::from("/state")),
		state_root: None,
		layout: None,
		default_branch: String::from("main"),
		plan_present: true,
		fact_map: BTreeMap::new(),
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	};
	row.fact_map = crate::fact::fact_map(&row);
	row
}

fn board(row: Row) -> Board {
	Board {
		row_list: vec![row],
		waiting_list: Vec::new(),
		action_list: Vec::new(),
		proposal_count: 0,
		section_list: crate::flow::default_section_list(),
		column_list: crate::flow::default_column_list(),
	}
}

fn plain_text(board: &Board) -> String {
	render(board, NOW_SECOND)
		.iter()
		.map(|line: &StyledLine| Plain::new(&THEME).line(line))
		.collect::<Vec<_>>()
		.join("\n")
}

fn session(id: &str, status: SessionStatus) -> SessionEntry {
	SessionEntry {
		id: id.to_owned(),
		record: SessionRecord {
			cwd: PathBuf::from("/work"),
			status,
			time: 0,
			activity: None,
		},
	}
}

#[test]
fn detail_lines_follow_usage_and_sessions_in_order() {
	let mut feature = row("feature");
	feature.usage = Some(String::from("usage 1 tok"));
	feature.sessions = vec![session("abcdefgh123", SessionStatus::Working)];
	feature.detail_list = vec![String::from("ci: broken"), String::from("pr: timeout")];
	let text = plain_text(&board(feature));
	let row_end = text.find("alpha/feature").expect("row");
	let usage = text.find("    usage 1 tok").expect("usage");
	let session_line = text.find("    session abcdefgh working").expect("session");
	let first_detail = text.find("    ci: broken").expect("ci detail");
	let second_detail = text.find("    pr: timeout").expect("pr detail");
	assert!(row_end < usage && usage < session_line);
	assert!(session_line < first_detail && first_detail < second_detail);
}

#[test]
fn section_counts_update_when_a_state_changes() {
	let mut feature = row("feature");
	let _ = feature
		.cell_state_map
		.insert(String::from("wait"), CellState::Fetching);
	let fetching_text = plain_text(&board(feature.clone()));
	assert!(fetching_text.contains("needs you 0"));
	assert!(fetching_text.contains("stalled 1"));
	let _ = feature
		.cell_state_map
		.insert(String::from("wait"), CellState::Fresh);
	let fresh_text = plain_text(&board(feature));
	assert!(fresh_text.contains("needs you 1"));
	assert!(fresh_text.contains("stalled 0"));
}
