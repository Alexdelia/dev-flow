use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use clock::{Clock, SystemClock};

use crate::observer::{Observer, SeedOutcome};
use crate::seed_cargo::copy_cargo;
use crate::seed_plain::copy_plain;
use crate::seed_prune::entry_pruned;

const CARGO_TARGET: &str = "target";

pub struct SeedRequest<'a> {
	pub source: &'a Path,
	pub destination: &'a Path,
	pub link_dir: Option<&'a Path>,
	pub entry: Vec<PathBuf>,
	pub prune: &'a [String],
	pub observer: &'a dyn Observer,
}

#[derive(Debug, Default)]
pub struct SeedReport {
	pub copied: Vec<PathBuf>,
	pub skipped: Vec<PathBuf>,
	pub pruned: Vec<PathBuf>,
	pub failed: Vec<PathBuf>,
	pub cancelled: bool,
}

impl SeedReport {
	#[must_use]
	pub const fn any_failed(&self) -> bool {
		!self.failed.is_empty()
	}
}

#[must_use]
pub fn seed(request: &SeedRequest<'_>) -> SeedReport {
	seed_clocked(request, &SystemClock::start())
}

pub(crate) fn seed_clocked(request: &SeedRequest<'_>, clock: &dyn Clock) -> SeedReport {
	let mut report = SeedReport::default();
	if !request.source.is_dir() || request.source == request.destination {
		return report;
	}
	if !request.destination.is_dir() {
		gone(request, &mut report);
		return report;
	}
	for entry in &request.entry {
		if request.observer.cancelled() {
			report.cancelled = true;
			break;
		}
		if !request.destination.is_dir() {
			gone(request, &mut report);
			break;
		}
		if entry_pruned(entry, request.prune) {
			request.observer.finished(entry, SeedOutcome::Pruned);
			report.pruned.push(entry.clone());
			continue;
		}
		if !seedable(request, entry) {
			request.observer.finished(entry, SeedOutcome::Skipped);
			report.skipped.push(entry.clone());
			continue;
		}
		request.observer.started(entry);
		match copied(request, clock, entry) {
			Ok(()) => {
				request.observer.finished(entry, SeedOutcome::Copied);
				report.copied.push(entry.clone());
			}
			Err(error)
				if request.observer.cancelled()
					|| error.kind() == std::io::ErrorKind::Interrupted =>
			{
				report.cancelled = true;
				break;
			}
			Err(_) if !request.destination.is_dir() => {
				gone(request, &mut report);
				break;
			}
			Err(error) => {
				request.observer.warn(&error.to_string());
				request.observer.finished(entry, SeedOutcome::Failed);
				report.failed.push(entry.clone());
			}
		}
	}
	report
}

fn copied(request: &SeedRequest<'_>, clock: &dyn Clock, entry: &Path) -> std::io::Result<()> {
	let source = request.source.join(entry);
	let destination = request.destination.join(entry);
	if entry.file_name() == Some(OsStr::new(CARGO_TARGET)) {
		copy_cargo(
			request.observer,
			clock,
			request.destination,
			&source,
			&destination,
			request.prune,
		)
	} else {
		copy_plain(
			request.observer,
			request.destination,
			&source,
			&destination,
			request.prune,
		)
	}
}

fn gone(request: &SeedRequest<'_>, report: &mut SeedReport) {
	request.observer.warn(&format!(
		"{} is gone, seed stopped",
		request.destination.display()
	));
	report.failed.push(request.destination.to_path_buf());
}

fn seedable(request: &SeedRequest<'_>, entry: &Path) -> bool {
	let source_path = request.source.join(entry);
	if source_path.symlink_metadata().is_err() {
		return false;
	}
	if request.destination.join(entry).symlink_metadata().is_ok() {
		return false;
	}
	!points_into_link_dir(request.link_dir, &source_path)
}

fn points_into_link_dir(link_dir: Option<&Path>, path: &Path) -> bool {
	link_dir.is_some_and(|dir| fs::read_link(path).is_ok_and(|pointed| pointed.starts_with(dir)))
}

impl std::fmt::Debug for SeedRequest<'_> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("SeedRequest")
			.field("source", &self.source)
			.field("destination", &self.destination)
			.field("link_dir", &self.link_dir)
			.field("entry", &self.entry)
			.field("prune", &self.prune)
			.finish_non_exhaustive()
	}
}
