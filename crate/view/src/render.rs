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
			output.push_str(&header(&row.goal, row.goal_name.as_deref()));
			output.push('\n');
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
		output.push_str(&format!(
			"  {id:<id_width$}  {status:<status_width$}  {task:<task_width$}  {wait_cell:<wait_width$}  {updated:<10}  {question_cell:<question_width$}  {next}\n"
		));
		if let Some(usage) = &row.usage {
			output.push_str(&format!("    {usage}\n"));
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
		output.push_str(&format!("proposal: {} open\n", board.proposal_count));
	}
	for session in &board.waiting_list {
		output.push_str(&format!(
			"waiting {} {}\n",
			session.id,
			session.record.cwd.display()
		));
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
			width.raise_id(row.id().chars().count());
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

	fn raise_id(&mut self, length: usize) {
		self.id = self.id.max(length);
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
	match goal_name {
		Some(name) => format!("{goal} {name}"),
		None => format!("{goal} (unknown goal)"),
	}
}
