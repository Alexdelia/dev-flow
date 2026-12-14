use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};

use tempfile::TempDir;

use crate::background::{SeedMode, SeedSpawner, seed_in_mode};
use crate::observer::SILENT;
use crate::seed::SeedRequest;

#[derive(Debug, Default)]
struct RecordingSpawner {
	call: RefCell<Vec<(PathBuf, PathBuf)>>,
}

impl SeedSpawner for RecordingSpawner {
	fn spawn(&self, source: &Path, destination: &Path) -> std::io::Result<()> {
		self.call
			.borrow_mut()
			.push((source.to_path_buf(), destination.to_path_buf()));
		Ok(())
	}
}

struct ThreadSpawner {
	started: Sender<()>,
	release: RefCell<Option<Receiver<()>>>,
	handle: RefCell<Option<JoinHandle<()>>>,
}

impl SeedSpawner for ThreadSpawner {
	fn spawn(&self, _source: &Path, destination: &Path) -> std::io::Result<()> {
		let release = self
			.release
			.borrow_mut()
			.take()
			.ok_or_else(|| std::io::Error::other("released twice"))?;
		let started = self.started.clone();
		let destination = destination.to_path_buf();
		let handle = thread::spawn(move || {
			started.send(()).expect("started");
			release.recv().expect("release");
			fs::create_dir_all(destination.join("target")).expect("target");
			fs::write(destination.join("target/app"), "built").expect("app");
		});
		*self.handle.borrow_mut() = Some(handle);
		Ok(())
	}
}

fn pair() -> (TempDir, PathBuf, PathBuf) {
	let dir = TempDir::new().expect("temp dir");
	let source = dir.path().join("source");
	let destination = dir.path().join("destination");
	fs::create_dir_all(&source).expect("source");
	fs::create_dir_all(&destination).expect("destination");
	(dir, source, destination)
}

fn request<'a>(source: &'a Path, destination: &'a Path) -> SeedRequest<'a> {
	SeedRequest {
		source,
		destination,
		link_dir: None,
		entry: vec![PathBuf::from("target")],
		prune: &[],
		observer: &SILENT,
	}
}

#[test]
fn foreground_copies_before_returning() {
	let (_dir, source, destination) = pair();
	fs::create_dir_all(source.join("target")).expect("target");
	fs::write(source.join("target/app"), "built").expect("app");
	let spawner = RecordingSpawner::default();
	let report = seed_in_mode(
		&request(&source, &destination),
		SeedMode::Foreground,
		&spawner,
	);
	assert_eq!(report.copied, [PathBuf::from("target")]);
	assert!(destination.join("target/app").is_file());
	assert!(spawner.call.borrow().is_empty());
}

#[test]
fn background_delegates_and_returns_without_copying() {
	let (_dir, source, destination) = pair();
	fs::create_dir_all(source.join("target")).expect("target");
	fs::write(source.join("target/app"), "built").expect("app");
	let spawner = RecordingSpawner::default();
	let report = seed_in_mode(
		&request(&source, &destination),
		SeedMode::Background,
		&spawner,
	);
	assert_eq!(*spawner.call.borrow(), [(source, destination.clone())]);
	assert_eq!(report.copied, [] as [PathBuf; 0]);
	assert!(!destination.join("target").exists());
}

#[test]
fn background_returns_while_the_copy_is_still_running() {
	let (_dir, source, destination) = pair();
	fs::create_dir_all(source.join("target")).expect("target");
	fs::write(source.join("target/app"), "built").expect("app");
	let (started_sender, started) = channel();
	let (release_sender, release_receiver) = channel();
	let spawner = ThreadSpawner {
		started: started_sender,
		release: RefCell::new(Some(release_receiver)),
		handle: RefCell::new(None),
	};
	let report = seed_in_mode(
		&request(&source, &destination),
		SeedMode::Background,
		&spawner,
	);
	started.recv().expect("copy started");
	assert_eq!(report.copied, [] as [PathBuf; 0]);
	assert!(!destination.join("target/app").exists());
	release_sender.send(()).expect("release");
	spawner
		.handle
		.borrow_mut()
		.take()
		.expect("handle")
		.join()
		.expect("joined");
	assert!(destination.join("target/app").is_file());
}
