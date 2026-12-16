use std::fmt::Write as _;

use session::SessionStatus;

use crate::board::{Board, SessionEntry};
use crate::row::Row;

const SESSION_PREFIX_LENGTH: usize = 8;

#[must_use]
pub fn render(board: &Board) -> String {
	let mut output = String::new();
	let id_list: Vec<String> = board.row_list.iter().map(Row::id).collect();
	let width = ColumnWidth::measure(&board.row_list);
	let mut previous_group: Option<(String, Option<String>)> = None;
	for (row, id) in board.row_list.iter().zip(&id_list) {
		let group = (row.goal.clone(), row.goal_name.clone());
		if previous_group.as_ref() != Some(&group) {
			let _ = writeln!(output, "{}", header(&row.goal, row.goal_name.as_deref()));
			previous_group = Some(group);
		}
		let status = Row::present(row.status.as_deref());
		let task = Row::present(row.task.as_deref());
		let wait_cell = format!("wait {}", Row::present(row.wait.as_deref()));
		let updated = Row::present(row.updated.as_deref());
		let question_cell = format!("q{}", row.question_count);
		let next = Row::present(row.next.as_deref());
		let id_width = width.id;
		let status_width = width.status;
		let task_width = width.task;
		let wait_width = width.wait;
		let question_width = width.question;
		let _ = writeln!(
			output,
			"  {id:<id_width$}  {status:<status_width$}  {task:<task_width$}  {wait_cell:<wait_width$}  {updated:<10}  {question_cell:<question_width$}  {next}"
		);
		if let Some(usage) = &row.usage {
			let _ = writeln!(output, "    {usage}");
		}
		for session in &row.sessions {
			output.push_str(&session_line(session));
		}
		if row.stalled {
			output.push_str("    stalled\n");
		}
	}
	if board.proposal_count > 0 {
		if !board.row_list.is_empty() {
			output.push('\n');
		}
		let _ = writeln!(output, "proposal: {} open", board.proposal_count);
	}
	for session in &board.waiting_list {
		let _ = writeln!(
			output,
			"waiting {} {}",
			session.id,
			session.record.cwd.display()
		);
	}
	output
}

struct ColumnWidth {
	id: usize,
	status: usize,
	task: usize,
	wait: usize,
	question: usize,
}

impl ColumnWidth {
	fn measure(row_list: &[Row]) -> Self {
		let mut width = Self {
			id: 0,
			status: 0,
			task: 0,
			wait: 0,
			question: 0,
		};
		for row in row_list {
			width.id = width.id.max(row.id().chars().count());
			width.status = width
				.status
				.max(Row::present(row.status.as_deref()).chars().count());
			width.task = width
				.task
				.max(Row::present(row.task.as_deref()).chars().count());
			width.wait = width.wait.max(
				format!("wait {}", Row::present(row.wait.as_deref()))
					.chars()
					.count(),
			);
			width.question = width
				.question
				.max(format!("q{}", row.question_count).chars().count());
		}
		width
	}
}

fn session_line(session: &SessionEntry) -> String {
	let prefix: String = session.id.chars().take(SESSION_PREFIX_LENGTH).collect();
	let status = match session.record.status {
		SessionStatus::Working => "working",
		SessionStatus::Waiting => "waiting",
	};
	format!("    session {prefix} {status}\n")
}

fn header(goal: &str, goal_name: Option<&str>) -> String {
	if goal == "none" {
		return String::from("none");
	}
	goal_name.map_or_else(
		|| format!("{goal} (unknown goal)"),
		|name| format!("{goal} {name}"),
	)
}
