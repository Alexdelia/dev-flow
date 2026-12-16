use std::io;
use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::dispatch::CliError;

pub(crate) trait StandardInput {
	fn read(&self) -> io::Result<String>;
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ProcessInput;

impl StandardInput for ProcessInput {
	fn read(&self) -> io::Result<String> {
		io::read_to_string(io::stdin())
	}
}

pub(crate) const PROCESS: ProcessInput = ProcessInput;

#[derive(Debug, Deserialize)]
pub(crate) struct CreateInput {
	pub(crate) name: String,
	pub(crate) cwd: PathBuf,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RemoveInput {
	pub(crate) worktree_path: PathBuf,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SessionHookInput {
	pub(crate) session_id: String,
	pub(crate) cwd: PathBuf,
	#[serde(default)]
	pub(crate) new_cwd: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct GuardInput {
	#[serde(default)]
	pub(crate) cwd: Option<PathBuf>,
	pub(crate) tool_input: ToolInput,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ToolInput {
	#[serde(default)]
	pub(crate) command: Option<String>,
}

pub(crate) fn read<T: DeserializeOwned>(
	input: &dyn StandardInput,
	event: &str,
) -> Result<T, CliError> {
	let text = input
		.read()
		.map_err(|error| CliError::io(format!("cannot read the {event} input: {error}")))?;
	serde_json::from_str(&text)
		.map_err(|error| CliError::usage(format!("invalid {event} input: {error}")))
}
