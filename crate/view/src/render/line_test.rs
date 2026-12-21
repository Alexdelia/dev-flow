use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};
use ui::{Plain, Serializer, StyledLine};

use super::line::{
	blank_line, detail_line, empty_section_line, proposal_line, row_line, section_line,
	session_line, waiting_line,
};
use crate::board::SessionEntry;
use crate::flow::default_column_list;
use crate::leaf::section::SectionTone;
use crate::render::cell::{ColumnWidth, row_cells};
use crate::row::Row;
use crate::theme::THEME;

const NOW_SECOND: i64 = 1_797_395_700;

fn row() -> Row {
	let mut row = Row {
		repo: String::from("dev"),
		folder: String::from("flow"),
		branch: String::from("flow"),
		goal: String::from("7"),
		goal_name: None,
		status: Some(String::from("build")),
		task: Some(String::from("1/2")),
		wait: None,
		updated: Some(String::from("2026-12-16")),
		next: Some(String::from("next")),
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
		fact_map: std::collections::BTreeMap::new(),
		cell_state_map: std::collections::BTreeMap::new(),
		remote_map: std::collections::BTreeMap::new(),
		detail_list: Vec::new(),
	};
	row.fact_map = crate::fact::fact_map(&row);
	row
}

fn text(line: &StyledLine) -> String {
	Plain::new(&THEME).line(line)
}

fn entry(id: &str, status: SessionStatus) -> SessionEntry {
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
fn blank_and_section_lines_have_expected_text() {
	assert_eq!(text(&blank_line()), "");
	assert_eq!(
		text(&section_line("needs you", SectionTone::Attention, 4)),
		"needs you 4"
	);
	assert_eq!(text(&empty_section_line()), "none");
}

#[test]
fn row_line_pads_columns_and_skips_question_when_hidden() {
	let columns: Vec<String> = default_column_list()
		.into_iter()
		.filter(|column| column != "question")
		.collect();
	let cells = row_cells(&row(), &columns, NOW_SECOND);
	let width = ColumnWidth::measure(std::slice::from_ref(&cells));
	assert_eq!(
		text(&row_line(&cells, &width)),
		"dev/flow  build  1/2  4h 35m ago  g7  next"
	);
	let mut wide = width;
	wide.column_list[3] += 2;
	assert_eq!(
		text(&row_line(&cells, &wide)),
		"dev/flow  build  1/2  4h 35m ago  g7    next"
	);
}

#[test]
fn detail_session_waiting_and_proposal_lines_keep_their_shapes() {
	assert_eq!(text(&detail_line("usage 1 tok")), "    usage 1 tok");
	assert_eq!(
		text(&session_line(&entry("1234567890", SessionStatus::Waiting))),
		"    session 12345678 waiting"
	);
	assert_eq!(
		text(&waiting_line(&entry("abcdef", SessionStatus::Waiting))),
		"waiting abcdef /work"
	);
	assert_eq!(text(&proposal_line(45)), "45 proposals open");
}
