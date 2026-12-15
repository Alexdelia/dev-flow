use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
use tempfile::TempDir;

use crate::observer::Observer;
use crate::seed_copy::{discard, keep_time};
use crate::seed_plain::moved;

struct Fixture {
	dir: TempDir,
}

impl Fixture {
	fn new() -> Self {
		Self {
			dir: TempDir::new().expect("temp dir"),
		}
	}

	fn path(&self, name: &str) -> PathBuf {
		self.dir.path().join(name)
	}
}

#[derive(Debug, Default)]
struct Recording(RefCell<Vec<String>>);

impl Recording {
	fn message(&self) -> Vec<String> {
		self.0.borrow().clone()
	}
}

impl Observer for Recording {
	fn warn(&self, message: &str) {
		self.0.borrow_mut().push(format!("warn:{message}"));
	}
}

fn set_mtime(path: &Path, second: i64) {
	let time = Timespec {
		tv_sec: second,
		tv_nsec: 0,
	};
	let times = Timestamps {
		last_access: time,
		last_modification: time,
	};
	utimensat(CWD, path, &times, AtFlags::empty()).expect("mtime");
}

#[test]
fn keep_time_copies_the_modification_time() {
	let fixture = Fixture::new();
	let source = fixture.path("source");
	let destination = fixture.path("destination");
	fs::write(&source, "body").expect("source");
	set_mtime(&source, 1_000_000_000);
	let _copied = fs::copy(&source, &destination).expect("copy");
	assert_ne!(
		fs::metadata(&destination).expect("copied").mtime(),
		1_000_000_000
	);
	keep_time(&source, &destination).expect("keep time");
	assert_eq!(
		fs::metadata(&destination).expect("kept").mtime(),
		1_000_000_000
	);
}

#[test]
fn a_staged_entry_is_moved_into_place() {
	let fixture = Fixture::new();
	let staging = fixture.path("target.seeding");
	let destination = fixture.path("target");
	fs::create_dir_all(&staging).expect("staging");
	fs::write(staging.join("app"), "copied").expect("app");
	let recording = Recording::default();
	moved(&recording, &staging, &destination).expect("move");
	assert_eq!(
		fs::read_to_string(destination.join("app")).expect("moved"),
		"copied"
	);
	assert!(!staging.exists());
	assert_eq!(recording.message(), [] as [String; 0]);
}

#[test]
fn an_existing_destination_is_kept_and_warned() {
	let fixture = Fixture::new();
	let staging = fixture.path("target.seeding");
	let destination = fixture.path("target");
	fs::create_dir_all(&staging).expect("staging");
	fs::write(staging.join("app"), "copied").expect("app");
	fs::create_dir_all(&destination).expect("destination");
	fs::write(destination.join("app"), "theirs").expect("theirs");
	let recording = Recording::default();
	moved(&recording, &staging, &destination).expect("move");
	assert_eq!(
		fs::read_to_string(destination.join("app")).expect("kept"),
		"theirs"
	);
	assert!(!staging.exists());
	assert!(
		recording.message()[0].contains("appeared while seeding, kept it"),
		"{:?}",
		recording.message()
	);
}

#[test]
fn discard_removes_a_file_or_a_tree() {
	let fixture = Fixture::new();
	let file = fixture.path("file");
	let tree = fixture.path("tree/nested");
	fs::write(&file, "body").expect("file");
	fs::create_dir_all(&tree).expect("tree");
	discard(&file);
	discard(&fixture.path("tree"));
	assert!(!file.exists());
	assert!(!fixture.path("tree").exists());
	discard(&fixture.path("absent"));
	assert!(fs::symlink_metadata(&file).is_err());
}
