use session::SessionStatus;
use ui::{Joint, Piece, StyledLine, Tone};

use crate::board::SessionEntry;
use crate::leaf::section::SectionTone;
use crate::leaf::{muted, note, proposal, section};
use crate::render::cell::{Cell, ColumnWidth, RowCells};

const SESSION_PREFIX_LENGTH: usize = 8;

pub(crate) const fn blank_line() -> StyledLine {
	StyledLine {
		piece_list: Vec::new(),
		tone: Tone::Normal,
	}
}

pub(crate) fn section_line(name: &str, tone: SectionTone, count: usize) -> StyledLine {
	fragment_line(section::section_heading(name, tone, count))
}

pub(crate) fn empty_section_line() -> StyledLine {
	fragment_line(muted::muted("none"))
}

pub(crate) fn row_line(cells: &RowCells, width: &ColumnWidth) -> StyledLine {
	let mut line = blank_line();
	if cells.column_list.is_empty() {
		push_fragment(&mut line, &cells.id);
		return line;
	}
	push_cell(&mut line, &cells.id, width.id, true);
	for (index, cell) in cells.column_list.iter().enumerate() {
		if index + 1 == cells.column_list.len() {
			push_fragment(&mut line, cell);
		} else {
			let cell_width = width.column_list.get(index).copied().unwrap_or(0);
			push_cell(&mut line, cell, cell_width, true);
		}
	}
	line
}

fn push_fragment(line: &mut StyledLine, cell: &Cell) {
	if let Some(fragment) = &cell.fragment {
		line.piece_list.push(Piece::Fragment(fragment.clone()));
	}
}

pub(crate) fn detail_line(text: &str) -> StyledLine {
	let mut line = blank_line();
	push_spaces(&mut line, 4);
	line.piece_list.push(Piece::Fragment(note::note(text)));
	line
}

pub(crate) fn session_line(entry: &SessionEntry) -> StyledLine {
	let prefix: String = entry.id.chars().take(SESSION_PREFIX_LENGTH).collect();
	let status = match entry.record.status {
		SessionStatus::Working => "working",
		SessionStatus::Waiting => "waiting",
	};
	detail_line(&format!("session {prefix} {status}"))
}

pub(crate) fn waiting_line(entry: &SessionEntry) -> StyledLine {
	fragment_line(note::note(format!(
		"waiting {} {}",
		entry.id,
		entry.record.cwd.display()
	)))
}

pub(crate) fn proposal_line(count: usize) -> StyledLine {
	fragment_line(proposal::proposal(count))
}

fn fragment_line(fragment: ui::Fragment) -> StyledLine {
	let mut line = blank_line();
	line.piece_list.push(Piece::Fragment(fragment));
	line
}

fn push_cell(line: &mut StyledLine, cell: &Cell, width: usize, separator: bool) {
	push_fragment(line, cell);
	push_spaces(line, width.saturating_sub(cell.width));
	if separator {
		push_spaces(line, 2);
	}
}

fn push_spaces(line: &mut StyledLine, count: usize) {
	line.piece_list
		.extend(std::iter::repeat_n(Piece::Joint(Joint::Space), count));
}
