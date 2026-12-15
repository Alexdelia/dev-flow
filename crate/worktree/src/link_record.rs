use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const RECORD_FILE: &str = "dev-flow-link";
pub const LEGACY_RECORD_FILE: &str = "cureety-toolkit-link";
const GIT_FILE: &str = ".git";
const GITDIR_PREFIX: &str = "gitdir: ";
const TEMP_SUFFIX: &str = "tmp";

static TEMP_COUNT: AtomicU64 = AtomicU64::new(0);

#[must_use]
pub fn record_path(worktree: &Path) -> Option<PathBuf> {
	metadata_dir(worktree).map(|metadata| metadata.join(RECORD_FILE))
}

#[must_use]
pub fn legacy_record_path(worktree: &Path) -> Option<PathBuf> {
	metadata_dir(worktree).map(|metadata| metadata.join(LEGACY_RECORD_FILE))
}

fn metadata_dir(worktree: &Path) -> Option<PathBuf> {
	let git_file = fs::read_to_string(worktree.join(GIT_FILE)).ok()?;
	let gitdir = git_file.lines().next()?.strip_prefix(GITDIR_PREFIX)?;
	let metadata = worktree.join(gitdir);
	metadata.is_dir().then_some(metadata)
}

pub fn read_record(record: &Path) -> io::Result<Vec<PathBuf>> {
	match fs::read(record) {
		Ok(bytes) => Ok(bytes
			.split(|byte| *byte == b'\n')
			.filter(|line| !line.is_empty())
			.map(|line| PathBuf::from(OsStr::from_bytes(line)))
			.filter(|relative| {
				relative
					.components()
					.all(|part| matches!(part, Component::Normal(_)))
			})
			.collect()),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
		Err(error) => Err(error),
	}
}

pub fn read_recorded(worktree: &Path) -> io::Result<Vec<PathBuf>> {
	let Some(record) = record_path(worktree) else {
		return Ok(Vec::new());
	};
	let recorded = read_record(&record)?;
	if recorded.is_empty()
		&& let Some(legacy) = legacy_record_path(worktree)
	{
		return read_record(&legacy);
	}
	Ok(recorded)
}

pub fn write_record(record: &Path, relative_list: &[PathBuf]) -> io::Result<()> {
	if relative_list.is_empty() {
		return match fs::remove_file(record) {
			Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
			_ => Ok(()),
		};
	}
	let mut bytes = Vec::new();
	for relative in relative_list {
		bytes.extend_from_slice(relative.as_os_str().as_bytes());
		bytes.push(b'\n');
	}
	let temp = temp_path(record);
	let writing = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, record));
	if writing.is_err() {
		let _ = fs::remove_file(&temp);
	}
	writing
}

fn temp_path(record: &Path) -> PathBuf {
	record.with_file_name(format!(
		"{RECORD_FILE}.{}-{}.{TEMP_SUFFIX}",
		std::process::id(),
		TEMP_COUNT.fetch_add(1, Ordering::Relaxed)
	))
}
