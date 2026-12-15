use std::cell::{Cell, RefCell};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock as _, ManualClock, SystemClock};
use lockfile::LockFile;
use tempfile::TempDir;

use crate::observer::{Observer, SeedOutcome};
use crate::seed::seed_clocked;
use crate::{SeedRequest, seed};

struct Fixture {
	dir: TempDir,
}

impl Fixture {
	fn new() -> Self {
		Self {
			dir: TempDir::new().expect("temp dir"),
		}
	}

	fn source(&self) -> PathBuf {
		let path = self.dir.path().join("source");
		fs::create_dir_all(&path).expect("source");
		path
	}

	fn destination(&self) -> PathBuf {
		let path = self.dir.path().join("destination");
		fs::create_dir_all(&path).expect("destination");
		path
	}

	fn link_dir(&self) -> PathBuf {
		let path = self.dir.path().join("link");
		fs::create_dir_all(&path).expect("link dir");
		path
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
	fn started(&self, entry: &Path) {
		self.0
			.borrow_mut()
			.push(format!("start:{}", entry.display()));
	}

	fn finished(&self, entry: &Path, outcome: SeedOutcome) {
		self.0
			.borrow_mut()
			.push(format!("finish:{}:{outcome:?}", entry.display()));
	}

	fn warn(&self, message: &str) {
		self.0.borrow_mut().push(format!("warn:{message}"));
	}
}

fn write(path: &Path, body: &str) {
	fs::create_dir_all(path.parent().expect("parent")).expect("dir");
	fs::write(path, body).expect("file");
}

#[test]
fn each_entry_is_copied_with_its_tree() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	write(&source.join(".direnv/cache"), "cache");
	let recording = Recording::default();
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target"), PathBuf::from(".direnv")],
		observer: &recording,
	};
	let report = seed(&request);
	assert_eq!(
		report.copied,
		[PathBuf::from("target"), PathBuf::from(".direnv")]
	);
	assert_eq!(
		fs::read_to_string(destination.join("target/debug/app")).expect("copied"),
		"binary"
	);
	assert!(destination.join(".direnv/cache").is_file());
}

#[test]
fn a_copied_file_shares_its_inode() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.copied, [PathBuf::from("target")]);
	assert_eq!(
		fs::metadata(source.join("target/debug/app"))
			.expect("source")
			.ino(),
		fs::metadata(destination.join("target/debug/app"))
			.expect("destination")
			.ino()
	);
}

#[test]
fn the_cargo_target_is_locked_and_left_free() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.copied, [PathBuf::from("target")]);
	for profile in ["debug", "release"] {
		let lock = destination.join("target").join(profile).join(".cargo-lock");
		assert!(lock.is_file(), "{}", lock.display());
		assert!(
			LockFile::try_exclusive(&lock).expect("lock").is_some(),
			"{} still held",
			lock.display()
		);
	}
}

#[test]
fn a_pruned_name_inside_the_tree_is_not_copied() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	write(&source.join("target/debug/incremental/state"), "state");
	let prune = vec![String::from("incremental")];
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &prune,
		entry: vec![PathBuf::from("target")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.copied, [PathBuf::from("target")]);
	assert!(!destination.join("target/debug/incremental").exists());
	assert!(destination.join("target/debug/app").is_file());
}

#[test]
fn a_pruned_entry_is_skipped_and_the_others_copy() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("test-shots/a"), "shot");
	write(&source.join("target/debug/app"), "binary");
	let prune = vec![String::from("test-shots")];
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &prune,
		entry: vec![PathBuf::from("test-shots"), PathBuf::from("target")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.pruned, [PathBuf::from("test-shots")]);
	assert_eq!(report.copied, [PathBuf::from("target")]);
	assert!(!destination.join("test-shots").exists());
	assert!(destination.join("target/debug/app").is_file());
}

#[test]
fn the_observer_sees_every_outcome() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	let prune = vec![String::from("test-shots")];
	let recording = Recording::default();
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &prune,
		entry: vec![
			PathBuf::from("missing"),
			PathBuf::from("test-shots"),
			PathBuf::from("target"),
		],
		observer: &recording,
	};
	let report = seed(&request);
	assert!(!report.any_failed());
	assert_eq!(
		recording.message(),
		[
			String::from("finish:missing:Skipped"),
			String::from("finish:test-shots:Pruned"),
			String::from("start:target"),
			String::from("finish:target:Copied"),
		]
	);
}

#[test]
fn an_existing_destination_entry_is_skipped() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "new");
	write(&destination.join("target/debug/app"), "mine");
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.skipped, [PathBuf::from("target")]);
	assert_eq!(
		fs::read_to_string(destination.join("target/debug/app")).expect("kept"),
		"mine"
	);
}

#[test]
fn a_missing_source_entry_is_skipped() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.skipped, [PathBuf::from("target")]);
	assert_eq!(report.copied, [] as [PathBuf; 0]);
}

#[test]
fn an_entry_linked_from_the_link_dir_is_skipped() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	let link_dir = fixture.link_dir();
	write(&link_dir.join("CLAUDE.md"), "declared");
	symlink(link_dir.join("CLAUDE.md"), source.join("CLAUDE.md")).expect("link");
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: Some(&link_dir),
		prune: &[],
		entry: vec![PathBuf::from("CLAUDE.md")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.skipped, [PathBuf::from("CLAUDE.md")]);
	assert!(!destination.join("CLAUDE.md").exists());
}

#[test]
fn same_source_and_destination_copies_nothing() {
	let fixture = Fixture::new();
	let source = fixture.source();
	write(&source.join("target/app"), "binary");
	let request = SeedRequest {
		source: &source,
		destination: &source,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &Recording::default(),
	};
	assert_eq!(seed(&request).copied, [] as [PathBuf; 0]);
}

#[test]
fn a_gone_destination_is_reported_and_warned() {
	let fixture = Fixture::new();
	let source = fixture.source();
	write(&source.join("target/app"), "binary");
	let gone = fixture.dir.path().join("gone");
	let recording = Recording::default();
	let request = SeedRequest {
		source: &source,
		destination: &gone,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &recording,
	};
	let report = seed(&request);
	assert!(report.any_failed());
	assert_eq!(report.copied, [] as [PathBuf; 0]);
	assert!(
		recording.message()[0].contains("is gone, seed stopped"),
		"{:?}",
		recording.message()
	);
}

#[derive(Debug, Default)]
struct CancelAfterFirst {
	call: Cell<usize>,
}

impl Observer for CancelAfterFirst {
	fn cancelled(&self) -> bool {
		let count = self.call.get();
		self.call.set(count + 1);
		count > 0
	}
}

#[test]
fn a_cancelled_seed_stops_between_entries() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	write(&source.join("other/file"), "file");
	let observer = CancelAfterFirst::default();
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target"), PathBuf::from("other")],
		observer: &observer,
	};
	let report = seed(&request);
	assert!(report.cancelled);
	assert_eq!(report.copied, [] as [PathBuf; 0]);
	assert!(!destination.join("target").exists());
	assert!(!destination.join("other").exists());
}

#[test]
fn a_file_entry_is_copied_and_keeps_its_mode() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	let script = source.join("script.sh");
	write(&script, "#!/bin/sh\n");
	fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("mode");
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("script.sh")],
		observer: &Recording::default(),
	};
	let report = seed(&request);
	assert_eq!(report.copied, [PathBuf::from("script.sh")]);
	assert_eq!(
		fs::metadata(destination.join("script.sh"))
			.expect("copied")
			.permissions()
			.mode()
			& 0o777,
		0o755
	);
}

#[test]
fn seed_drops_a_cargo_target_whose_copy_fails() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/locked/app"), "binary");
	let locked_dir = source.join("target/debug/locked");
	fs::set_permissions(&locked_dir, fs::Permissions::from_mode(0o000)).expect("mode");
	let recording = Recording::default();
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &recording,
	};
	let report = seed(&request);
	fs::set_permissions(&locked_dir, fs::Permissions::from_mode(0o700)).expect("restore");
	assert!(report.any_failed());
	assert_eq!(report.failed, [PathBuf::from("target")]);
	assert!(!destination.join("target").exists());
	assert!(
		recording
			.message()
			.iter()
			.any(|message| message.starts_with("warn:"))
	);
}

#[test]
fn seed_drops_a_cargo_target_whose_lock_cannot_be_created() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	let source_debug = source.join("target/debug");
	fs::set_permissions(&source_debug, fs::Permissions::from_mode(0o500)).expect("mode");
	let source_recording = Recording::default();
	let source_request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &source_recording,
	};
	let source_report = seed(&source_request);
	fs::set_permissions(&source_debug, fs::Permissions::from_mode(0o700)).expect("restore");
	assert!(source_report.any_failed());
	assert_eq!(source_report.failed, [PathBuf::from("target")]);
	assert!(!destination.join("target").exists());
	assert!(
		source_recording
			.message()
			.iter()
			.any(|message| message.contains("cannot create")),
		"{:?}",
		source_recording.message()
	);
	fs::set_permissions(&destination, fs::Permissions::from_mode(0o500)).expect("mode");
	let destination_recording = Recording::default();
	let destination_request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &destination_recording,
	};
	let destination_report = seed(&destination_request);
	fs::set_permissions(&destination, fs::Permissions::from_mode(0o700)).expect("restore");
	assert!(destination_report.any_failed());
	assert_eq!(destination_report.failed, [PathBuf::from("target")]);
	assert!(!destination.join("target").exists());
	assert!(
		destination_recording
			.message()
			.iter()
			.any(|message| message.contains("cannot create")),
		"{:?}",
		destination_recording.message()
	);
}

struct Ticking<'a> {
	clock: &'a ManualClock,
	message: RefCell<Vec<String>>,
}

impl Observer for Ticking<'_> {
	fn cancelled(&self) -> bool {
		self.clock.advance(Duration::from_secs(601));
		false
	}

	fn warn(&self, message: &str) {
		self.message.borrow_mut().push(message.to_owned());
	}
}

#[test]
fn seed_skips_a_locked_cargo_target() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	let lock = source.join("target/debug/.cargo-lock");
	let _held = LockFile::try_exclusive(&lock).expect("lock").expect("held");
	let clock = ManualClock::at(SystemClock::start().now());
	let observer = Ticking {
		clock: &clock,
		message: RefCell::new(Vec::new()),
	};
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &observer,
	};
	let report = seed_clocked(&request, &clock);
	assert!(!report.cancelled);
	assert!(report.any_failed());
	assert_eq!(report.failed, [PathBuf::from("target")]);
	assert!(!destination.join("target").exists());
	assert!(
		observer
			.message
			.borrow()
			.iter()
			.any(|message| message.contains("is still locked")),
		"{:?}",
		observer.message.borrow()
	);
}

struct CancelAt {
	call: Cell<usize>,
}

impl Observer for CancelAt {
	fn cancelled(&self) -> bool {
		let count = self.call.get();
		self.call.set(count + 1);
		count >= 3
	}
}

#[test]
fn seed_interrupted_while_waiting_for_the_source_lock_drops_the_destination() {
	let fixture = Fixture::new();
	let source = fixture.source();
	let destination = fixture.destination();
	write(&source.join("target/debug/app"), "binary");
	let lock = source.join("target/debug/.cargo-lock");
	let _held = LockFile::try_exclusive(&lock).expect("lock").expect("held");
	let observer = CancelAt { call: Cell::new(0) };
	let request = SeedRequest {
		source: &source,
		destination: &destination,
		link_dir: None,
		prune: &[],
		entry: vec![PathBuf::from("target")],
		observer: &observer,
	};
	let report = seed(&request);
	assert!(report.cancelled);
	assert!(!report.any_failed());
	assert!(!destination.join("target").exists());
}
