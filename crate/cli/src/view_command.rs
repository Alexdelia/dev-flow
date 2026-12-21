use std::cell::Cell;
use std::io;

use ui::{Ansi, LiveBoard, Markup, Plain, Serializer, StyledLine};
use view::{Action, Board, SessionEntry};

use crate::command::ViewArgs;
use crate::dispatch::{CliError, Session};
use crate::picker;
use crate::repo_selection;
use crate::view_open;

const SESSION_PREFIX_LENGTH: usize = 8;
const EMPTY_PICK_MESSAGE: &str = "nothing waiting or stalled";

pub(crate) fn run(args: &ViewArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	let list = repo_selection::loaded(session)?;
	let offered_root_list = view::roots(&list);
	let Some(root) = choose_root(&offered_root_list, args.root.as_deref(), session)? else {
		return Ok(());
	};
	let entry_list = session_entry_list(session);
	let mut board = Board::load(&list, root, &entry_list)
		.map_err(|error| CliError::io(format!("cannot build the view: {error}")))?;
	let size = session.stdio.terminal().size;
	let first_frame = view::render(&board, session.now_second);
	let live_candidate = session.mode.live
		&& !session.mode.markup
		&& size.is_none_or(|known| first_frame.len() <= usize::from(known.rows));
	let mut live = LiveBoard::new();
	if live_candidate {
		live.draw(session.stdio, session.mode, &first_frame, size)
			.map_err(|error| live_error(&error))?;
	}
	let overflow = Cell::new(false);
	let mut write_error = None;
	{
		let mode = session.mode;
		let now_second = session.now_second;
		let slow = session.slow;
		let stdio = &mut *session.stdio;
		view::fetch_slow(&list, root, &mut board, slow, &mut |board| {
			if !live_candidate || overflow.get() || write_error.is_some() {
				return;
			}
			let frame = view::render(board, now_second);
			if size.is_some_and(|known| frame.len() > usize::from(known.rows)) {
				overflow.set(true);
				return;
			}
			if let Err(error) = live.draw(stdio, mode, &frame, size) {
				write_error = Some(error);
			}
		});
	}
	if let Some(error) = write_error {
		return Err(live_error(&error));
	}
	if live_candidate {
		if overflow.get() {
			live.erase(session.stdio)
				.map_err(|error| live_error(&error))?;
			print_board(session, &board)?;
		} else {
			let final_frame = view::render(&board, session.now_second);
			live.draw(session.stdio, session.mode, &final_frame, size)
				.map_err(|error| live_error(&error))?;
			live.finish(session.stdio)
				.map_err(|error| live_error(&error))?;
		}
	} else {
		print_board(session, &board)?;
	}
	if !args.pick {
		return Ok(());
	}
	let action_list = board.actions();
	if action_list.is_empty() {
		return session.printed(EMPTY_PICK_MESSAGE);
	}
	let label_list: Vec<String> = action_list
		.iter()
		.map(|action| action_label(action, session.now_second))
		.collect();
	let Some(index) = picker::pick_index(session.stdio, session.mode, &label_list)? else {
		return Ok(());
	};
	let Some(action) = action_list.get(index).cloned() else {
		return Ok(());
	};
	execute(action, session, &list)
}

fn choose_root<'a>(
	root_list: &[&'a repo_list::RootConfig],
	argument: Option<&str>,
	session: &mut Session<'_>,
) -> Result<Option<&'a repo_list::RootConfig>, CliError> {
	if let Some(name) = argument {
		return view::root_named(root_list, name).map(Some).ok_or_else(|| {
			CliError::usage(format!("unknown root {name}; {}", root_help(root_list)))
		});
	}
	if let Some(cwd) = session.cwd.as_deref()
		&& let Some(root) = view::root_for_cwd(root_list, cwd)
	{
		return Ok(Some(root));
	}
	if session.stdio.can_ask() {
		if root_list.len() == 1 {
			return Ok(root_list.first().copied());
		}
		let name_list: Vec<String> = root_list.iter().map(|root| root.name.clone()).collect();
		return Ok(picker::pick_index(session.stdio, session.mode, &name_list)?
			.and_then(|index| root_list.get(index).copied()));
	}
	view::default_root(root_list)
		.map(Some)
		.ok_or_else(|| CliError::usage(root_help(root_list)))
}

fn root_help(root_list: &[&repo_list::RootConfig]) -> String {
	let names = if root_list.is_empty() {
		String::from("none")
	} else {
		root_list
			.iter()
			.map(|root| root.name.as_str())
			.collect::<Vec<_>>()
			.join(", ")
	};
	format!("available roots: {names}; run dev-flow view <root>")
}

fn session_entry_list(session: &Session<'_>) -> Vec<SessionEntry> {
	let Some(runtime_dir) = session.runtime_dir.as_deref() else {
		return Vec::new();
	};
	let directory = session::directory(runtime_dir);
	session::read_all(&directory)
		.unwrap_or_default()
		.into_iter()
		.map(|(id, record)| SessionEntry { id, record })
		.collect()
}

fn live_error(error: &io::Error) -> CliError {
	CliError::io(format!("cannot write: {error}"))
}

fn print_board(session: &mut Session<'_>, board: &Board) -> Result<(), CliError> {
	let line_list = view::render(board, session.now_second);
	if line_list.is_empty() {
		return Ok(());
	}
	let mode = session.mode;
	let text = if mode.markup {
		join_lines(&Markup::new(mode.theme), &line_list)
	} else if mode.color.stdout {
		join_lines(&Ansi::new(mode.theme, mode.glyph, true), &line_list)
	} else {
		join_lines(&Plain::new(mode.theme), &line_list)
	};
	session.printed(&text)
}

fn join_lines(serializer: &dyn Serializer, line_list: &[StyledLine]) -> String {
	line_list
		.iter()
		.map(|line| serializer.line(line))
		.collect::<Vec<_>>()
		.join("\n")
}

fn execute(
	action: Action,
	session: &mut Session<'_>,
	list: &repo_list::RepoList,
) -> Result<(), CliError> {
	match action {
		Action::Jump { session: entry, .. } => jump(&entry, session),
		Action::Open { row } => view_open::open(&row, session, list),
	}
}

fn jump(entry: &SessionEntry, session: &Session<'_>) -> Result<(), CliError> {
	let Some(activity) = entry.record.activity.as_deref() else {
		return Err(CliError::usage(format!(
			"session {} has no recorded activity to activate",
			entry.id
		)));
	};
	session
		.desktop
		.activate_activity(activity)
		.map_err(|error| CliError::failure(format!("cannot activate activity {activity}: {error}")))
}

pub(crate) fn action_label(action: &Action, now_second: i64) -> String {
	match action {
		Action::Jump { session, branch } => {
			let prefix: String = session.id.chars().take(SESSION_PREFIX_LENGTH).collect();
			let place = branch
				.clone()
				.unwrap_or_else(|| session.record.cwd.display().to_string());
			let activity = session.record.activity.as_deref().unwrap_or("no activity");
			let age = format_age(now_second - session.record.time);
			format!("waiting {prefix} {place} {activity} {age}")
		}
		Action::Open { row } => format!("open {}/{}", row.repo, row.branch),
	}
}

fn format_age(elapsed_seconds: i64) -> String {
	let seconds = elapsed_seconds.max(0);
	if seconds < 60 {
		return format!("{seconds}s");
	}
	if seconds < 3_600 {
		return format!("{}m", seconds / 60);
	}
	if seconds < 86_400 {
		return format!("{}h", seconds / 3_600);
	}
	format!("{}d", seconds / 86_400)
}
