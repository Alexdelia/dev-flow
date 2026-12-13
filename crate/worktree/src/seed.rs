use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::seed_prune::entry_pruned;

#[derive(Debug, Clone)]
pub struct SeedRequest<'a> {
	pub source: &'a Path,
	pub destination: &'a Path,
	pub link_dir: Option<&'a Path>,
	pub entry: Vec<PathBuf>,
	pub prune: &'a [String],
}

#[derive(Debug, Default)]
pub struct SeedReport {
	pub copied: Vec<PathBuf>,
	pub skipped: Vec<PathBuf>,
	pub pruned: Vec<PathBuf>,
}

pub fn seed(request: &SeedRequest<'_>) -> io::Result<SeedReport> {
	let mut report = SeedReport::default();
	if !request.source.is_dir() || request.source == request.destination {
		return Ok(report);
	}
	if !request.destination.is_dir() {
		return Err(io::Error::new(
			io::ErrorKind::NotFound,
			format!("{} is gone, seed stopped", request.destination.display()),
		));
	}
	for entry in &request.entry {
		if entry_pruned(entry, request.prune) {
			report.pruned.push(entry.clone());
			continue;
		}
		if !seedable(request, entry) {
			report.skipped.push(entry.clone());
			continue;
		}
		if !request.destination.is_dir() {
			return Err(io::Error::new(
				io::ErrorKind::NotFound,
				format!("{} is gone, seed stopped", request.destination.display()),
			));
		}
		copy_tree(
			&request.source.join(entry),
			&request.destination.join(entry),
		)?;
		report.copied.push(entry.clone());
	}
	Ok(report)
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

fn copy_tree(source: &Path, destination: &Path) -> io::Result<()> {
	let metadata = source.symlink_metadata()?;
	if metadata.is_dir() {
		fs::create_dir_all(destination)?;
		for entry in fs::read_dir(source)? {
			let entry = entry?;
			copy_tree(&entry.path(), &destination.join(entry.file_name()))?;
		}
		return Ok(());
	}
	if let Some(parent) = destination.parent() {
		fs::create_dir_all(parent)?;
	}
	link_or_copy(source, destination)
}

fn link_or_copy(source: &Path, destination: &Path) -> io::Result<()> {
	match fs::hard_link(source, destination) {
		Ok(()) => Ok(()),
		Err(_) => fs::copy(source, destination).map(|_| ()),
	}
}
