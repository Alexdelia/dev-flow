use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::Clock;
use lockfile::LockFile;
use rustix::thread::{NanosleepRelativeResult, Timespec, nanosleep};

use crate::observer::Observer;
use crate::seed_copy::create_dir_below;

pub(crate) const LOCK_WAIT: Duration = Duration::from_mins(10);
const POLL: Duration = Duration::from_millis(100);
const LOCK_FILE: &str = ".cargo-lock";
const DEBUG: &str = "debug";
const RELEASE: &str = "release";

pub(crate) fn lock_pair(
	observer: &dyn Observer,
	root: &Path,
	target: &Path,
	clock: &dyn Clock,
	limit: Duration,
) -> io::Result<Option<[LockFile; 2]>> {
	let Some(debug) = lock_file(observer, root, target, DEBUG, clock, limit)? else {
		return Ok(None);
	};
	let Some(release) = lock_file(observer, root, target, RELEASE, clock, limit)? else {
		return Ok(None);
	};
	Ok(Some([debug, release]))
}

pub(crate) fn debug_lock(target: &Path) -> PathBuf {
	target.join(DEBUG).join(LOCK_FILE)
}

fn lock_file(
	observer: &dyn Observer,
	root: &Path,
	target: &Path,
	profile: &str,
	clock: &dyn Clock,
	limit: Duration,
) -> io::Result<Option<LockFile>> {
	let dir = target.join(profile);
	create_dir_below(root, &dir)?;
	let lock = dir.join(LOCK_FILE);
	let started = clock.elapsed();
	loop {
		if observer.cancelled() {
			return Err(io::Error::from(io::ErrorKind::Interrupted));
		}
		let taken = LockFile::try_exclusive(&lock).map_err(|error| {
			io::Error::new(
				error.kind(),
				format!("cannot create {}: {error}", lock.display()),
			)
		})?;
		if let Some(taken) = taken {
			return Ok(Some(taken));
		}
		if clock.elapsed().saturating_sub(started) >= limit {
			return Ok(None);
		}
		pause()?;
	}
}

fn pause() -> io::Result<()> {
	let request = Timespec::try_from(POLL)
		.map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error.to_string()))?;
	match nanosleep(&request) {
		NanosleepRelativeResult::Ok | NanosleepRelativeResult::Interrupted(_) => Ok(()),
		NanosleepRelativeResult::Err(errno) => Err(io::Error::from(errno)),
	}
}
