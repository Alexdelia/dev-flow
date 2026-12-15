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
