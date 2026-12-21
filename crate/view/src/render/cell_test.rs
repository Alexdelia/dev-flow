use std::path::PathBuf;

use ui::resource::age;
use ui::{Fragment, Piece, Plain, Serializer, StyledLine, Tone};

use super::cell::{ColumnWidth, row_cells};
use crate::flow::default_column_list;
use crate::leaf::{missing, phase};
use crate::row::Row;
use crate::theme::THEME;

const NOW_SECOND: i64 = 1_797_395_700;

fn row(task: Option<&str>, updated: Option<&str>, question_count: usize) -> Row {
	let mut row = Row {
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
	};
	row.fact_map = crate::fact::fact_map(&row);
	row
}

fn plain(fragment: Fragment) -> String {
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Fragment(fragment)],
		tone: Tone::Normal,
	})
}

#[test]
fn cells_use_display_text_width() {
	let cells = row_cells(
		&row(Some("11/16"), Some("2026-12-16"), 0),
		&default_column_list(),
		NOW_SECOND,
	);
	assert_eq!(cells.id.width, 8);
	assert_eq!(cells.column_list[0].width, 5);
	assert_eq!(cells.column_list[1].width, 5);
	assert_eq!(cells.column_list[2].width, 10);
	assert_eq!(
		plain(cells.column_list[2].fragment.clone().expect("age")),
		"4h 35m ago"
	);
	assert_eq!(cells.column_list[3].fragment, None);
	assert_eq!(cells.column_list[3].width, 0);
}

#[test]
fn missing_task_age_status_and_goal_become_dashes() {
	let mut row = row(None, None, 0);
	row.status = None;
	row.goal = String::from("none");
	row.fact_map = crate::fact::fact_map(&row);
	let cells = row_cells(&row, &default_column_list(), NOW_SECOND);
	assert_eq!(cells.column_list[0].fragment, Some(missing::missing()));
	assert_eq!(cells.column_list[1].fragment, Some(missing::missing()));
	assert_eq!(cells.column_list[2].fragment, Some(missing::missing()));
	assert_eq!(cells.column_list[4].fragment, Some(missing::missing()));
	assert_eq!(cells.column_list[0].width, 1);
	assert_eq!(plain(age(std::time::Duration::from_secs(0))), "0s ago");
	assert_eq!(plain(phase::phase("build")), "build");
}

#[test]
fn column_width_is_the_maximum_across_rows() {
	let columns = default_column_list();
	let cells_list = [
		row_cells(&row(Some("1/2"), None, 0), &columns, NOW_SECOND),
		row_cells(&row(Some("100/200"), None, 12), &columns, NOW_SECOND),
	];
	let width = ColumnWidth::measure(&cells_list);
	assert_eq!(width.id, 8);
	assert_eq!(width.column_list[1], 7);
	assert_eq!(width.column_list[3], 3);
	assert_eq!(width.column_list[5], 4);

	let without_question: Vec<String> = columns
		.into_iter()
		.filter(|column| column != "question")
		.collect();
	let no_question_cells = [
		row_cells(&row(Some("1/2"), None, 0), &without_question, NOW_SECOND),
		row_cells(
			&row(Some("100/200"), None, 12),
			&without_question,
			NOW_SECOND,
		),
	];
	let no_question = ColumnWidth::measure(&no_question_cells);
	assert_eq!(no_question.column_list.len(), 5);
}
