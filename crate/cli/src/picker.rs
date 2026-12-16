use std::io;

use ui::resource::tool::git;
use ui::{AskError, Fragment, Mode, Stdio};

use crate::dispatch::CliError;

pub(crate) struct Absent;

impl worktree::Picker for Absent {
	fn pick(&self, _candidate: &[String]) -> io::Result<Option<String>> {
		Ok(None)
	}
}

pub(crate) const ABSENT: Absent = Absent;

pub(crate) trait Picker {
	fn pick(
		&self,
		stdio: &mut Stdio,
		mode: Mode,
		candidate: &[String],
	) -> Result<Option<String>, CliError>;
}

pub(crate) struct TerminalPicker;

impl Picker for TerminalPicker {
	fn pick(
		&self,
		stdio: &mut Stdio,
		mode: Mode,
		candidate: &[String],
	) -> Result<Option<String>, CliError> {
		if candidate.is_empty() {
			return Ok(None);
		}
		let item_list: Vec<Fragment> = candidate.iter().map(|branch| git::branch(branch)).collect();
		ui::pick(stdio, mode, &item_list, &|| false)
			.map_err(ask_error)
			.map(|picked| picked.and_then(|index| candidate.get(index).cloned()))
	}
}

pub(crate) fn pick_index(
	stdio: &mut Stdio,
	mode: Mode,
	candidate: &[String],
) -> Result<Option<usize>, CliError> {
	if candidate.is_empty() {
		return Ok(None);
	}
	let item_list: Vec<Fragment> = candidate.iter().map(|label| git::branch(label)).collect();
	ui::pick(stdio, mode, &item_list, &|| false).map_err(pick_error)
}

fn pick_error(error: AskError) -> CliError {
	match error {
		AskError::Interrupted => CliError::interrupted(),
		AskError::NoTerminal => CliError::usage("no terminal for the picker"),
		AskError::Io(error) => CliError::io(format!("the picker stopped: {error}")),
	}
}

fn ask_error(error: AskError) -> CliError {
	match error {
		AskError::Interrupted => CliError::interrupted(),
		AskError::NoTerminal => CliError::usage("no terminal for the picker, pass the branch"),
		AskError::Io(error) => CliError::io(format!("the picker stopped: {error}")),
	}
}
