use std::fs;
use std::path::PathBuf;

use crate::link_record::{
	LEGACY_RECORD_FILE, RECORD_FILE, read_record, read_recorded, record_path, write_record,
};
use crate::test_support::FakeWorktree;

#[test]
fn read_record_drops_paths_leaving_the_worktree() {
	let dir = tempfile::TempDir::new().expect("temp dir");
	let record = dir.path().join(RECORD_FILE);
	fs::write(
		&record,
		"ok.md\n../escape.md\n/etc/passwd\na/../b.md\nnested/ok.md\n",
	)
	.expect("record");
	assert_eq!(
		read_record(&record).expect("read"),
		[PathBuf::from("ok.md"), PathBuf::from("nested/ok.md")]
	);
}

#[test]
fn write_record_ignores_a_foreign_temp_file_and_leaves_none() {
	let dir = tempfile::TempDir::new().expect("temp dir");
	let record = dir.path().join(RECORD_FILE);
	fs::write(dir.path().join("dev-flow-link.tmp"), "foreign").expect("foreign");
	write_record(&record, &[PathBuf::from("a.md")]).expect("first write");
	write_record(&record, &[PathBuf::from("b.md")]).expect("second write");
	assert_eq!(read_record(&record).expect("read"), [PathBuf::from("b.md")]);
	assert_eq!(fs::read_dir(dir.path()).expect("dir").count(), 2);
}

#[test]
fn write_record_removes_its_temp_file_when_the_rename_fails() {
	let dir = tempfile::TempDir::new().expect("temp dir");
	let record = dir.path().join(RECORD_FILE);
	fs::create_dir(&record).expect("dir in place of record");
	assert!(write_record(&record, &[PathBuf::from("a.md")]).is_err());
	assert_eq!(fs::read_dir(dir.path()).expect("dir").count(), 1);
}

#[test]
fn empty_record_list_removes_the_file() {
	let dir = tempfile::TempDir::new().expect("temp dir");
	let record = dir.path().join(RECORD_FILE);
	write_record(&record, &[PathBuf::from("a.md")]).expect("write");
	write_record(&record, &[]).expect("remove");
	assert!(!record.exists());
}

#[test]
fn record_path_needs_a_git_file() {
	let fake = FakeWorktree::new();
	let worktree = fake.root().join("bare-dir");
	fs::create_dir_all(&worktree).expect("worktree");
	assert!(record_path(&worktree).is_none());
}

#[test]
fn legacy_record_is_read_when_the_new_one_is_absent() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let record = record_path(&worktree).expect("record path");
	let legacy = record.with_file_name(LEGACY_RECORD_FILE);
	fs::write(&legacy, "CLAUDE.md\n").expect("legacy record");
	assert_eq!(
		read_recorded(&worktree).expect("read"),
		[PathBuf::from("CLAUDE.md")]
	);
	fs::write(&record, "AGENTS.md\n").expect("new record");
	assert_eq!(
		read_recorded(&worktree).expect("read"),
		[PathBuf::from("AGENTS.md")]
	);
}
