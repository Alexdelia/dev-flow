use session::SessionEvent;

use crate::command::SessionCommand;
use crate::dispatch::{CliError, Session};
use crate::hook_input::{self, SessionHookInput};

#[derive(Clone, Copy, Debug)]
enum HookKind {
	Start,
	Prompt,
	Waiting,
	Cwd,
	End,
}

impl HookKind {
	fn parse(name: &str) -> Option<Self> {
		match name {
			"session-start" | "SessionStart" => Some(Self::Start),
			"user-prompt-submit" | "UserPromptSubmit" => Some(Self::Prompt),
			"stop" | "Stop" | "notification" | "Notification" => Some(Self::Waiting),
			"cwd-changed" | "CwdChanged" => Some(Self::Cwd),
			"session-end" | "SessionEnd" => Some(Self::End),
			_ => None,
		}
	}
}

pub(crate) fn dispatch(
	command: &SessionCommand,
	session: &mut Session<'_>,
) -> Result<(), CliError> {
	match command {
		SessionCommand::Hook(args) => run(&args.event, session),
	}
}

fn run(event_name: &str, session: &mut Session<'_>) -> Result<(), CliError> {
	let Some(kind) = HookKind::parse(event_name) else {
		return Ok(());
	};
	let input: SessionHookInput = match hook_input::read(session.input, event_name) {
		Ok(input) => input,
		Err(_) => return Ok(()),
	};
	let Some(runtime_dir) = session.runtime_dir.as_deref() else {
		return Ok(());
	};
	let directory = session::directory(runtime_dir);
	let existing = session::read(&directory, &input.session_id).ok().flatten();
	let event = match kind {
		HookKind::Start => SessionEvent::Start {
			cwd: input.cwd,
			time: session.now_second,
			activity: session.desktop.current_activity().ok().flatten(),
		},
		HookKind::Prompt => SessionEvent::Prompt {
			cwd: input.cwd,
			time: session.now_second,
		},
		HookKind::Waiting => SessionEvent::Waiting {
			cwd: input.cwd,
			time: session.now_second,
		},
		HookKind::Cwd => SessionEvent::Cwd {
			cwd: input.new_cwd.unwrap_or(input.cwd),
			time: session.now_second,
		},
		HookKind::End => SessionEvent::End,
	};
	match session::apply(existing.as_ref(), &event) {
		Some(record) => {
			let _ = session::write(&directory, &input.session_id, &record);
		}
		None => {
			let _ = session::remove(&directory, &input.session_id);
		}
	}
	Ok(())
}
