use ui::resource::age;
use ui::{Fragment, Piece, Plain, Serializer, StyledLine, Tone};
use unicode_width::UnicodeWidthStr;

use crate::age::updated_age;
use crate::cell_state::CellState;
use crate::leaf::{
	failed, fetching, git, goal, missing, note, phase, plan_id, progress, question, remote,
};
use crate::row::Row;
use crate::theme::THEME;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cell {
	pub(crate) fragment: Option<Fragment>,
	pub(crate) width: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowCells {
	pub(crate) id: Cell,
	pub(crate) column_list: Vec<Cell>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ColumnWidth {
	pub(crate) id: usize,
	pub(crate) column_list: Vec<usize>,
}

impl ColumnWidth {
	pub(crate) fn measure(cells_list: &[RowCells]) -> Self {
		let mut width = Self::default();
		for cells in cells_list {
			width.id = width.id.max(cells.id.width);
			if width.column_list.len() < cells.column_list.len() {
				width.column_list.resize(cells.column_list.len(), 0);
			}
			for (index, cell) in cells.column_list.iter().enumerate() {
				if let Some(slot) = width.column_list.get_mut(index) {
					*slot = (*slot).max(cell.width);
				}
			}
		}
		width
	}
}

pub(crate) fn row_cells(row: &Row, column_list: &[String], now_second: i64) -> RowCells {
	RowCells {
		id: cell(plan_id::plan_id(&row.repo, &row.folder)),
		column_list: column_list
			.iter()
			.map(|key| column_cell(row, key, now_second))
			.collect(),
	}
}

fn column_cell(row: &Row, key: &str, now_second: i64) -> Cell {
	match row.cell_state_map.get(key) {
		Some(CellState::Fetching) => return cell(fetching::fetching()),
		Some(CellState::Failed) => return cell(failed::failed()),
		Some(CellState::Fresh) | None => {}
	}
	if let Some(field_key) = key.strip_prefix("remote.") {
		return row.remote_map.get(field_key).map_or_else(
			|| cell(missing::missing()),
			|field| cell(remote::remote(&field.text, field.tone.map(Into::into))),
		);
	}
	let value = row.fact_map.get(key).map(String::as_str);
	match key {
		"status" => status_cell(value),
		"task" => task_cell(value),
		"updated" | "git.commit_age" => age_cell(value, now_second),
		"question" => question_cell(row.question_count),
		"goal" => goal_cell(value.unwrap_or("")),
		"next" => next_cell(value),
		"git.upstream" => upstream_cell(value),
		_ => git_label(key).map_or_else(|| text_cell(value), |label| git_count_cell(value, label)),
	}
}

fn git_label(key: &str) -> Option<&'static str> {
	match key {
		"git.dirty" => Some("dirty"),
		"git.unpushed" => Some("to push"),
		"git.unpulled" => Some("behind"),
		"git.default_unpulled" => Some("to pull"),
		"git.default_unmerged" => Some("to merge"),
		_ => None,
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

fn task_cell(task: Option<&str>) -> Cell {
	progress::progress(task).map_or_else(|| cell(missing::missing()), cell)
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

fn git_count_cell(value: Option<&str>, label: &str) -> Cell {
	match value {
		Some(value) if !value.is_empty() => cell(git::count(value, label)),
		_ => cell(missing::missing()),
	}
}

fn upstream_cell(value: Option<&str>) -> Cell {
	match value {
		Some(value) if !value.is_empty() => cell(git::upstream(value)),
		_ => cell(missing::missing()),
	}
}

fn text_cell(value: Option<&str>) -> Cell {
	match value {
		Some(text) if !text.is_empty() => cell(note::note(text)),
		_ => cell(missing::missing()),
	}
}
