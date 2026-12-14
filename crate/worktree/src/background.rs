use std::io;
use std::path::Path;

use crate::seed::{SeedReport, SeedRequest, seed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMode {
	Background,
	Foreground,
}

pub trait SeedSpawner {
	fn spawn(&self, source: &Path, destination: &Path) -> io::Result<()>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NoSpawner;

impl SeedSpawner for NoSpawner {
	fn spawn(&self, _source: &Path, _destination: &Path) -> io::Result<()> {
		Err(io::Error::new(
			io::ErrorKind::Unsupported,
			"no background seed spawner",
		))
	}
}

#[must_use]
pub fn seed_in_mode(
	request: &SeedRequest<'_>,
	mode: SeedMode,
	spawner: &dyn SeedSpawner,
) -> SeedReport {
	match mode {
		SeedMode::Foreground => seed(request),
		SeedMode::Background => seeded_in_background(request, spawner),
	}
}

fn seeded_in_background(request: &SeedRequest<'_>, spawner: &dyn SeedSpawner) -> SeedReport {
	let mut report = SeedReport::default();
	if let Err(error) = spawner.spawn(request.source, request.destination) {
		request
			.observer
			.warn(&format!("cannot seed in the background: {error}"));
		report.failed.push(request.destination.to_path_buf());
	}
	report
}
