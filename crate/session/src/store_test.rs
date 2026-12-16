use std::fs;
use std::io;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::record::{SessionRecord, SessionStatus};
use crate::store::{directory, read, read_all, remove, write};

fn record(status: SessionStatus, activity: Option<&str>) -> SessionRecord {
	SessionRecord {
		cwd: PathBuf::from("/work/branch"),
		status,
		time: 10,
		activity: activity.map(str::to_owned),
	}
}

#[test]
fn directory_is_claude_session_under_runtime() {
	assert_eq!(
		directory(std::path::Path::new("/run/user/1000")),
		PathBuf::from("/run/user/1000/claude-session")
	);
}

#[test]
fn write_and_read_roundtrip() {
	let temp = TempDir::new().expect("temp");
	let dir = directory(temp.path());
	let value = record(SessionStatus::Waiting, Some("act"));
	write(&dir, "abc", &value).expect("write");
	assert_eq!(read(&dir, "abc").expect("read"), Some(value.clone()));
	assert_eq!(
		read_all(&dir).expect("all"),
		vec![(String::from("abc"), value)]
	);
}

#[test]
fn read_missing_directory_and_record_is_empty() {
	let temp = TempDir::new().expect("temp");
	let dir = directory(temp.path());
	assert_eq!(read_all(&dir).expect("all"), Vec::new());
	assert_eq!(read(&dir, "missing").expect("read"), None);
}

#[test]
fn read_all_skips_invalid_files_and_non_json() {
	let temp = TempDir::new().expect("temp");
	let dir = directory(temp.path());
	write(&dir, "good", &record(SessionStatus::Working, None)).expect("write");
	fs::write(dir.join("broken.json"), "{").expect("broken");
	fs::write(dir.join("notes.txt"), "{}").expect("notes");
	assert_eq!(
		read_all(&dir).expect("all"),
		vec![(String::from("good"), record(SessionStatus::Working, None))]
	);
	assert_eq!(read(&dir, "broken").expect("broken"), None);
}

#[test]
fn write_overwrites_atomically() {
	let temp = TempDir::new().expect("temp");
	let dir = directory(temp.path());
	write(&dir, "abc", &record(SessionStatus::Working, None)).expect("first");
	write(
		&dir,
		"abc",
		&record(SessionStatus::Waiting, Some("branch-120000")),
	)
	.expect("second");
	assert_eq!(
		read(&dir, "abc").expect("read"),
		Some(record(SessionStatus::Waiting, Some("branch-120000")))
	);
	let entries = fs::read_dir(&dir).expect("entries").count();
	assert_eq!(entries, 1);
}

#[test]
fn remove_ignores_absent_and_rejects_bad_id() {
	let temp = TempDir::new().expect("temp");
	let dir = directory(temp.path());
	remove(&dir, "absent").expect("absent");
	write(&dir, "abc", &record(SessionStatus::Working, None)).expect("write");
	remove(&dir, "abc").expect("remove");
	assert_eq!(read(&dir, "abc").expect("read"), None);
	assert_eq!(
		write(&dir, "../escape", &record(SessionStatus::Working, None))
			.expect_err("bad id")
			.kind(),
		io::ErrorKind::InvalidInput
	);
	assert_eq!(
		remove(&dir, "a/b").expect_err("bad id").kind(),
		io::ErrorKind::InvalidInput
	);
}
