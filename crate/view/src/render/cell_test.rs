use std::path::PathBuf;

use ui::resource::age;
use ui::{Fragment, Piece, Plain, Serializer, StyledLine, Tone};

use super::cell::{ColumnWidth, row_cells};
use crate::leaf::{missing, phase};
use crate::row::Row;
use crate::theme::THEME;

const NOW_SECOND: i64 = 1_797_395_700;

fn row(task: Option<&str>, updated: Option<&str>, question_count: usize) -> Row {
	Row {
		repo: String::from("dev"),
		folder: String::from("flow"),
		branch: String::from("flow"),
		goal: String::from("7"),
		goal_name: None,
		status: Some(String::from("build")),
		task: task.map(str::to_owned),
		wait: None,
		updated: updated.map(str::to_owned),
		next: Some(String::from("next")),
		question_count,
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
	}
}

fn plain(fragment: Fragment) -> String {
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Fragment(fragment)],
		tone: Tone::Normal,
	})
}

#[test]
fn cells_use_display_text_width() {
	let cells = row_cells(&row(Some("11/16"), Some("2026-12-16"), 0), NOW_SECOND);
	assert_eq!(cells.id.width, 8);
	assert_eq!(cells.status.width, 5);
	assert_eq!(cells.progress.width, 5);
	assert_eq!(cells.age.width, 10);
	assert_eq!(plain(cells.age.fragment.expect("age")), "4h 35m ago");
	assert_eq!(cells.question.fragment, None);
	assert_eq!(cells.question.width, 0);
}

#[test]
fn missing_task_age_status_and_goal_become_dashes() {
	let mut row = row(None, None, 0);
	row.status = None;
	row.goal = String::from("none");
	let cells = row_cells(&row, NOW_SECOND);
	assert_eq!(cells.status.fragment, Some(missing::missing()));
	assert_eq!(cells.progress.fragment, Some(missing::missing()));
	assert_eq!(cells.age.fragment, Some(missing::missing()));
	assert_eq!(cells.goal.fragment, Some(missing::missing()));
	assert_eq!(cells.status.width, 1);
	assert_eq!(plain(age(std::time::Duration::from_secs(0))), "0s ago");
	assert_eq!(plain(phase::phase("build")), "build");
}

#[test]
fn column_width_is_the_maximum_across_rows() {
	let cells_list = [
		row_cells(&row(Some("1/2"), None, 0), NOW_SECOND),
		row_cells(&row(Some("100/200"), None, 12), NOW_SECOND),
	];
	let width = ColumnWidth::measure(&cells_list, true);
	assert_eq!(width.id, 8);
	assert_eq!(width.progress, 7);
	assert_eq!(width.question, 3);
	let no_question = ColumnWidth::measure(&cells_list, false);
	assert_eq!(no_question.question, 0);
}
