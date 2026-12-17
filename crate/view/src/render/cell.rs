use ui::resource::age;
use ui::{Fragment, Piece, Plain, Serializer, StyledLine, Tone};
use unicode_width::UnicodeWidthStr;

use crate::age::updated_age;
use crate::leaf::{goal, missing, note, phase, plan_id, progress, question};
use crate::row::Row;
use crate::theme::THEME;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cell {
	pub(crate) fragment: Option<Fragment>,
	pub(crate) width: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowCells {
	pub(crate) age: Cell,
	pub(crate) goal: Cell,
	pub(crate) id: Cell,
	pub(crate) next: Cell,
	pub(crate) progress: Cell,
	pub(crate) question: Cell,
	pub(crate) status: Cell,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ColumnWidth {
	pub(crate) age: usize,
	pub(crate) goal: usize,
	pub(crate) id: usize,
	pub(crate) progress: usize,
	pub(crate) question: usize,
	pub(crate) status: usize,
}

impl ColumnWidth {
	pub(crate) fn measure(cells_list: &[RowCells], show_question: bool) -> Self {
		let mut width = Self::default();
		for cells in cells_list {
			width.age = width.age.max(cells.age.width);
			width.goal = width.goal.max(cells.goal.width);
			width.id = width.id.max(cells.id.width);
			width.progress = width.progress.max(cells.progress.width);
			width.status = width.status.max(cells.status.width);
			if show_question {
				width.question = width.question.max(cells.question.width);
			}
		}
		width
	}
}

pub(crate) fn row_cells(row: &Row, now_second: i64) -> RowCells {
	RowCells {
		age: age_cell(row.updated.as_deref(), now_second),
		goal: goal_cell(&row.goal),
		id: cell(plan_id::plan_id(&row.repo, &row.folder)),
		next: next_cell(row.next.as_deref()),
		progress: progress::progress(row.task.as_deref())
			.map_or_else(|| cell(missing::missing()), cell),
		question: question_cell(row.question_count),
		status: status_cell(row.status.as_deref()),
	}
}

fn cell(fragment: Fragment) -> Cell {
	let line = StyledLine {
		piece_list: vec![Piece::Fragment(fragment.clone())],
		tone: Tone::Normal,
	};
	let width = Plain::new(&THEME).line(&line).as_str().width();
	Cell {
		fragment: Some(fragment),
		width,
	}
}

const fn blank_cell() -> Cell {
	Cell {
		fragment: None,
		width: 0,
	}
}

fn age_cell(updated: Option<&str>, now_second: i64) -> Cell {
	updated_age(updated, now_second)
		.map_or_else(|| cell(missing::missing()), |duration| cell(age(duration)))
}

fn goal_cell(goal: &str) -> Cell {
	if goal.is_empty() || goal == "none" {
		return cell(missing::missing());
	}
	cell(goal::goal(goal))
}

fn next_cell(next: Option<&str>) -> Cell {
	match next {
		Some(text) if !text.is_empty() => cell(note::note(text)),
		_ => cell(missing::missing()),
	}
}

fn question_cell(count: usize) -> Cell {
	if count == 0 {
		return blank_cell();
	}
	cell(question::question(count))
}

fn status_cell(status: Option<&str>) -> Cell {
	match status {
		Some(word) if !word.is_empty() => cell(phase::phase(word)),
		_ => cell(missing::missing()),
	}
}
