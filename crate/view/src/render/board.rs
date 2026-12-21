use ui::StyledLine;

use crate::board::Board;
use crate::render::cell::{ColumnWidth, RowCells, row_cells};
use crate::render::line;
use crate::render::section;
use crate::row::Row;

#[must_use]
pub fn render(board: &Board, now_second: i64) -> Vec<StyledLine> {
	let show_question = board.row_list.iter().any(|row| row.question_count > 0);
	let column_list: Vec<String> = board
		.column_list
		.iter()
		.filter(|column| show_question || column.as_str() != "question")
		.cloned()
		.collect();
	let cells_list: Vec<RowCells> = board
		.row_list
		.iter()
		.map(|row| row_cells(row, &column_list, now_second))
		.collect();
	let width = ColumnWidth::measure(&cells_list);
	let mut line_list = Vec::new();
	if !board.row_list.is_empty() {
		append_sections(&mut line_list, board, &cells_list, &width);
	}
	append_waiting(&mut line_list, board);
	append_proposals(&mut line_list, board);
	line_list
}

fn append_sections(
	line_list: &mut Vec<StyledLine>,
	board: &Board,
	cells_list: &[RowCells],
	width: &ColumnWidth,
) {
	let group_list = section::group_rows(&board.row_list, &board.section_list);
	for (group_index, group) in group_list.iter().enumerate() {
		if group_index > 0 {
			line_list.push(line::blank_line());
		}
		line_list.push(line::section_line(
			&group.name,
			group.tone,
			group.row_index_list.len(),
		));
		if group.row_index_list.is_empty() {
			line_list.push(line::empty_section_line());
			continue;
		}
		for &row_index in &group.row_index_list {
			let (Some(row), Some(cells)) =
				(board.row_list.get(row_index), cells_list.get(row_index))
			else {
				continue;
			};
			line_list.push(line::row_line(cells, width));
			if let Some(usage) = &row.usage {
				line_list.push(line::detail_line(usage));
			}
			for entry in &row.sessions {
				line_list.push(line::session_line(entry));
			}
			for detail in &row.detail_list {
				line_list.push(line::detail_line(detail));
			}
			if let Some(hint) = &group.hint {
				line_list.push(line::detail_line(&hint_text(hint, row)));
			}
		}
	}
}

fn hint_text(template: &str, row: &Row) -> String {
	let worktree = row
		.directory
		.as_ref()
		.map_or_default(|path| path.display().to_string());
	template
		.replace(&placeholder("branch"), &row.branch)
		.replace(&placeholder("folder"), &row.folder)
		.replace(&placeholder("repo"), &row.repo)
		.replace(&placeholder("worktree"), &worktree)
}

fn placeholder(name: &str) -> String {
	format!("{{{name}}}")
}

fn append_waiting(line_list: &mut Vec<StyledLine>, board: &Board) {
	if board.waiting_list.is_empty() {
		return;
	}
	if !line_list.is_empty() {
		line_list.push(line::blank_line());
	}
	for entry in &board.waiting_list {
		line_list.push(line::waiting_line(entry));
	}
}

fn append_proposals(line_list: &mut Vec<StyledLine>, board: &Board) {
	if board.proposal_count == 0 {
		return;
	}
	if !line_list.is_empty() {
		line_list.push(line::blank_line());
	}
	line_list.push(line::proposal_line(board.proposal_count));
}
