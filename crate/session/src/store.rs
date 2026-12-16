use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use crate::record::SessionRecord;

const DIRECTORY: &str = "claude-session";

#[must_use]
pub fn directory(runtime_dir: &Path) -> PathBuf {
	runtime_dir.join(DIRECTORY)
}

pub fn read(directory: &Path, session_id: &str) -> io::Result<Option<SessionRecord>> {
	let path = path_for(directory, session_id)?;
	match fs::read_to_string(path) {
		Ok(text) => Ok(serde_json::from_str(&text).ok()),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(error),
	}
}

pub fn read_all(directory: &Path) -> io::Result<Vec<(String, SessionRecord)>> {
	let entries = match fs::read_dir(directory) {
		Ok(entries) => entries,
		Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
		Err(error) => return Err(error),
	};
	let mut records = Vec::new();
	for entry in entries {
		let entry = entry?;
		let path = entry.path();
		if path.extension().and_then(OsStr::to_str) != Some("json") {
			continue;
		}
		let Some(session_id) = path.file_stem().and_then(OsStr::to_str).map(str::to_owned) else {
			continue;
		};
		let Ok(text) = fs::read_to_string(&path) else {
			continue;
		};
		let Ok(record) = serde_json::from_str(&text) else {
			continue;
		};
		records.push((session_id, record));
	}
	records.sort_by(|left, right| left.0.cmp(&right.0));
	Ok(records)
}

pub fn write(directory: &Path, session_id: &str, record: &SessionRecord) -> io::Result<()> {
	let path = path_for(directory, session_id)?;
	fs::create_dir_all(directory)?;
	let mut temporary = NamedTempFile::new_in(directory)?;
	serde_json::to_writer(temporary.as_file_mut(), record).map_err(io::Error::other)?;
	temporary
		.persist(&path)
		.map(drop)
		.map_err(|error| error.error)?;
	Ok(())
}

pub fn remove(directory: &Path, session_id: &str) -> io::Result<()> {
	let path = path_for(directory, session_id)?;
	match fs::remove_file(path) {
		Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
		_ => Ok(()),
	}
}

fn path_for(directory: &Path, session_id: &str) -> io::Result<PathBuf> {
	let valid = !session_id.is_empty()
		&& session_id != "."
		&& session_id != ".."
		&& !session_id.contains(['/', '\\', '\0']);
	if !valid {
		return Err(io::Error::new(
			io::ErrorKind::InvalidInput,
			"session id must be a file name",
		));
	}
	Ok(directory.join(format!("{session_id}.json")))
}
