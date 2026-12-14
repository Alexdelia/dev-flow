use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};

use crate::observer::Observer;
use crate::seed_prune::is_pruned;

pub(crate) fn discard(path: &Path) {
	let _ = fs::remove_dir_all(path).or_else(|_| fs::remove_file(path));
}

pub(crate) fn create_dir_below(root: &Path, dir: &Path) -> io::Result<()> {
	if !root.is_dir() {
		return Err(named(
			&io::Error::from(io::ErrorKind::NotFound),
			root,
			"cannot create",
		));
	}
	let relative = dir.strip_prefix(root).map_err(|_| {
		named(
			&io::Error::from(io::ErrorKind::InvalidInput),
			dir,
			"cannot create",
		)
	})?;
	relative
		.components()
		.try_fold(root.to_path_buf(), |parent, component| {
			child(&parent, component)
		})
		.map(drop)
}

pub(crate) fn copy_tree(
	observer: &dyn Observer,
	root: &Path,
	source: &Path,
	destination: &Path,
	prune: &[String],
) -> io::Result<()> {
	if observer.cancelled() {
		return Err(io::Error::from(io::ErrorKind::Interrupted));
	}
	if source.symlink_metadata()?.is_dir() {
		create_dir_below(root, destination)?;
		return copy_children(observer, root, source, destination, prune);
	}
	create_dir_below(root, destination.parent().unwrap_or(destination))?;
	link_or_copy(source, destination)
}

pub(crate) fn child_list(dir: &Path) -> io::Result<Vec<PathBuf>> {
	let mut list: Vec<PathBuf> = fs::read_dir(dir)?
		.map(|entry| entry.map(|entry| entry.path()))
		.collect::<io::Result<_>>()?;
	list.sort();
	Ok(list)
}

fn copy_children(
	observer: &dyn Observer,
	root: &Path,
	source: &Path,
	destination: &Path,
	prune: &[String],
) -> io::Result<()> {
	for child in child_list(source)? {
		let name = child.file_name().unwrap_or_default();
		if is_pruned(name, prune) {
			continue;
		}
		copy_tree(observer, root, &child, &destination.join(name), prune)?;
	}
	Ok(())
}

fn child(parent: &Path, component: Component<'_>) -> io::Result<PathBuf> {
	if !matches!(component, Component::Normal(_)) {
		return Err(named(
			&io::Error::from(io::ErrorKind::InvalidInput),
			parent,
			"cannot create",
		));
	}
	let child = parent.join(component);
	match fs::create_dir(&child) {
		Ok(()) => Ok(child),
		Err(_) if child.is_dir() => Ok(child),
		Err(error) => Err(named(&error, &child, "cannot create")),
	}
}

fn link_or_copy(source: &Path, destination: &Path) -> io::Result<()> {
	match fs::hard_link(source, destination) {
		Ok(()) => Ok(()),
		Err(_) => fs::copy(source, destination)
			.map(|_| ())
			.and_then(|()| keep_time(source, destination))
			.map_err(|error| named(&error, destination, "cannot copy")),
	}
}

pub(crate) fn keep_time(source: &Path, destination: &Path) -> io::Result<()> {
	let metadata = fs::metadata(source)?;
	let times = Timestamps {
		last_access: Timespec {
			tv_sec: metadata.atime(),
			tv_nsec: metadata.atime_nsec(),
		},
		last_modification: Timespec {
			tv_sec: metadata.mtime(),
			tv_nsec: metadata.mtime_nsec(),
		},
	};
	utimensat(CWD, destination, &times, AtFlags::empty()).map_err(io::Error::from)
}

fn named(error: &io::Error, path: &Path, doing: &str) -> io::Error {
	io::Error::new(error.kind(), format!("{doing} {}: {error}", path.display()))
}
