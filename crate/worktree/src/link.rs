use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::link_record::{read_recorded, record_path, write_record};
use crate::link_state::{LinkState, declared_file_list, link_state_list, points_into};

const STAGING_INFIX: &str = ".linking-";

static STAGING_COUNT: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
	Linked,
	Kept,
	Removed,
	Failed,
}

#[derive(Debug)]
pub struct LinkItem {
	pub relative: PathBuf,
	pub placement: Placement,
	pub error: Option<io::Error>,
}

#[derive(Debug)]
pub enum LinkRecordError {
	Read { record: PathBuf, error: io::Error },
	Write { record: PathBuf, error: io::Error },
}

#[derive(Debug)]
pub struct LinkReport {
	pub item: Vec<LinkItem>,
	pub record_error: Option<LinkRecordError>,
}

impl LinkReport {
	const fn empty() -> Self {
		Self {
			item: Vec::new(),
			record_error: None,
		}
	}

	#[must_use]
	pub fn failed(&self) -> bool {
		self.record_error.is_some()
			|| self
				.item
				.iter()
				.any(|item| item.placement == Placement::Failed)
	}

	#[must_use]
	pub fn recorded(&self) -> Vec<PathBuf> {
		self.item
			.iter()
			.filter(|item| item.placement != Placement::Removed)
			.map(|item| item.relative.clone())
			.collect()
	}
}

#[must_use]
pub fn link_into(link_dir: &Path, worktree: &Path) -> LinkReport {
	if !worktree.is_dir() {
		return LinkReport::empty();
	}
	let (recorded, read_error) = recorded(worktree);
	let declared = declared_file_list(link_dir, Path::new(""));
	let mut item = Vec::new();
	for relative in recorded
		.iter()
		.filter(|relative| !declared.contains(relative))
		.filter(|relative| points_into(link_dir, worktree, relative))
	{
		item.push(removed_item(link_dir, worktree, relative));
	}
	let state_list = link_state_list(link_dir, worktree, &[]);
	for state in &state_list {
		item.push(place(link_dir, worktree, state));
	}
	if state_list.is_empty() && item.is_empty() && recorded.is_empty() && read_error.is_none() {
		return LinkReport::empty();
	}
	let mut report = LinkReport {
		item,
		record_error: read_error,
	};
	if report.record_error.is_none()
		&& let Some(record) = record_path(worktree)
	{
		let kept = report.recorded();
		report.record_error = write_record(&record, &kept)
			.err()
			.map(|error| LinkRecordError::Write { record, error });
	}
	report
}

fn recorded(worktree: &Path) -> (Vec<PathBuf>, Option<LinkRecordError>) {
	match read_recorded(worktree) {
		Ok(recorded) => (recorded, None),
		Err(error) => {
			let record = record_path(worktree).unwrap_or_default();
			(Vec::new(), Some(LinkRecordError::Read { record, error }))
		}
	}
}

fn removed_item(link_dir: &Path, worktree: &Path, relative: &Path) -> LinkItem {
	let (placement, error) = match removed_link(link_dir, worktree, relative) {
		Ok(placement) => (placement, None),
		Err(error) => (Placement::Failed, Some(error)),
	};
	LinkItem {
		relative: relative.to_path_buf(),
		placement,
		error,
	}
}

fn place(link_dir: &Path, worktree: &Path, state: &LinkState) -> LinkItem {
	let relative = state.relative().to_path_buf();
	let target = worktree.join(&relative);
	let (placement, error) = match state {
		LinkState::Linked(_) => (Placement::Linked, None),
		LinkState::Blocked(_) => (Placement::Kept, None),
		LinkState::Missing(_) | LinkState::Wrong(_) => {
			match placed_link(&link_dir.join(state.relative()), &target) {
				Ok(placement) => (placement, None),
				Err(error) => (Placement::Failed, Some(error)),
			}
		}
		LinkState::Stale(_) => match removed_link(link_dir, worktree, state.relative()) {
			Ok(placement) => (placement, None),
			Err(error) => (Placement::Failed, Some(error)),
		},
	};
	LinkItem {
		relative,
		placement,
		error,
	}
}

fn removed_link(link_dir: &Path, worktree: &Path, relative: &Path) -> io::Result<Placement> {
	if !points_into(link_dir, worktree, relative) {
		return Ok(Placement::Removed);
	}
	match fs::remove_file(worktree.join(relative)) {
		Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
		_ => Ok(Placement::Removed),
	}
}

fn placed_link(source: &Path, target: &Path) -> io::Result<Placement> {
	let staging = staging(target);
	let placing = target
		.parent()
		.map_or(Ok(()), fs::create_dir_all)
		.and_then(|()| symlink(source, &staging))
		.and_then(|()| {
			if is_kept(target) {
				Ok(Placement::Kept)
			} else {
				fs::rename(&staging, target).map(|()| Placement::Linked)
			}
		});
	discard(&staging);
	placing
}

fn staging(target: &Path) -> PathBuf {
	let mut name = target.file_name().unwrap_or_default().to_os_string();
	name.push(format!(
		"{STAGING_INFIX}{}-{}",
		std::process::id(),
		STAGING_COUNT.fetch_add(1, Ordering::Relaxed)
	));
	target.with_file_name(name)
}

fn is_kept(target: &Path) -> bool {
	fs::symlink_metadata(target).is_ok_and(|metadata| !metadata.is_symlink())
}

fn discard(path: &Path) {
	let _ = fs::remove_file(path);
}
