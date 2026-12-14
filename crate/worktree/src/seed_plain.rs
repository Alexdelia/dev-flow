use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;

use crate::observer::Observer;
use crate::seed_copy::{copy_tree, discard};

const STAGING_SUFFIX: &str = ".seeding";

pub(crate) fn copy_plain(
	observer: &dyn Observer,
	root: &Path,
	source: &Path,
	destination: &Path,
	prune: &[String],
) -> io::Result<()> {
	let staging = staging(destination);
	discard(&staging);
	let copied = copy_tree(observer, root, source, &staging, prune)
		.and_then(|()| moved(observer, &staging, destination));
	if copied.is_err() {
		discard(&staging);
	}
	copied
}

fn staging(destination: &Path) -> PathBuf {
	let mut name = OsString::from(destination);
	name.push(STAGING_SUFFIX);
	PathBuf::from(name)
}

pub(crate) fn moved(observer: &dyn Observer, staging: &Path, destination: &Path) -> io::Result<()> {
	match renameat_with(CWD, staging, CWD, destination, RenameFlags::NOREPLACE) {
		Ok(()) => Ok(()),
		Err(Errno::EXIST) => {
			discard(staging);
			observer.warn(&format!(
				"{} appeared while seeding, kept it",
				destination.display()
			));
			Ok(())
		}
		Err(errno) => Err(io::Error::from(errno)),
	}
}
