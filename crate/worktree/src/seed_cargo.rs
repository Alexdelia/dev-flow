use std::io;
use std::path::Path;
use std::time::Duration;

use clock::Clock;
use lockfile::LockFile;

use crate::observer::Observer;
use crate::seed_copy::{copy_tree, discard};
use crate::seed_lock::{LOCK_WAIT, debug_lock, lock_pair};

pub(crate) fn copy_cargo(
	observer: &dyn Observer,
	clock: &dyn Clock,
	root: &Path,
	source: &Path,
	destination: &Path,
	prune: &[String],
) -> io::Result<()> {
	let copied = locked(observer, clock, root, source, destination)
		.and_then(|_held| copy_tree(observer, root, source, destination, prune));
	if copied.is_err() {
		discard(destination);
	}
	copied
}

fn locked(
	observer: &dyn Observer,
	clock: &dyn Clock,
	root: &Path,
	source: &Path,
	destination: &Path,
) -> io::Result<([LockFile; 2], [LockFile; 2])> {
	let Some(destination_pair) = lock_pair(observer, root, destination, clock, Duration::MAX)?
	else {
		return Err(still_locked(&debug_lock(destination)));
	};
	let Some(source_pair) = lock_pair(observer, source, source, clock, LOCK_WAIT)? else {
		return Err(still_locked(&debug_lock(source)));
	};
	Ok((destination_pair, source_pair))
}

fn still_locked(lock: &Path) -> io::Error {
	io::Error::new(
		io::ErrorKind::WouldBlock,
		format!("{} is still locked, nothing copied", lock.display()),
	)
}
