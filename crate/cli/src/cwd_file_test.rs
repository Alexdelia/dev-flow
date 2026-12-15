use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::cwd_file::record;

#[test]
fn records_the_directory() {
	let dir = TempDir::new().expect("temp dir");
	let file = dir.path().join("cwd");
	let target = dir.path().join("worktree");
	record(Some(&file), Some(&target)).expect("record");
	assert_eq!(
		fs::read_to_string(&file).expect("cwd file"),
		target.display().to_string()
	);
}

#[test]
fn an_empty_directory_empties_the_file() {
	let dir = TempDir::new().expect("temp dir");
	let file = dir.path().join("cwd");
	fs::write(&file, "/stale").expect("stale");
	record(Some(&file), None).expect("record");
	assert_eq!(fs::read_to_string(&file).expect("cwd file"), "");
}

#[test]
fn records_the_raw_path_bytes() {
	let dir = TempDir::new().expect("temp dir");
	let file = dir.path().join("cwd");
	let raw = b"/tmp/\xffdir";
	let target = PathBuf::from(OsString::from_vec(raw.to_vec()));
	record(Some(&file), Some(&target)).expect("record");
	assert_eq!(fs::read(&file).expect("cwd file"), raw);
}

#[test]
fn without_a_file_nothing_is_written() {
	let dir = TempDir::new().expect("temp dir");
	record(None, Some(&dir.path().join("worktree"))).expect("record");
	assert_eq!(fs::read_dir(dir.path()).expect("dir").count(), 0);
}
