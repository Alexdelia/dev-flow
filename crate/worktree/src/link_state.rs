use std::fs;
use std::path::{Path, PathBuf};

const LINK_DIR: &str = "dev-flow/worktree-link";

#[must_use]
pub fn default_link_dir(data_home: &Path, repo: &str) -> PathBuf {
	data_home.join(LINK_DIR).join(repo)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkState {
	Linked(PathBuf),
	Missing(PathBuf),
	Wrong(PathBuf),
	Blocked(PathBuf),
	Stale(PathBuf),
}

impl LinkState {
	#[must_use]
	pub fn relative(&self) -> &Path {
		match self {
			Self::Linked(relative)
			| Self::Missing(relative)
			| Self::Wrong(relative)
			| Self::Blocked(relative)
			| Self::Stale(relative) => relative,
		}
	}
}

#[must_use]
pub fn link_state_list(link_dir: &Path, worktree: &Path, recorded: &[PathBuf]) -> Vec<LinkState> {
	let declared = declared_file_list(link_dir, Path::new(""));
	recorded
		.iter()
		.filter(|relative| !declared.contains(relative))
		.filter(|relative| points_into(link_dir, worktree, relative))
		.cloned()
		.map(LinkState::Stale)
		.chain(
			declared
				.iter()
				.map(|relative| state(link_dir, worktree, relative.clone())),
		)
		.collect()
}

#[must_use]
pub fn points_into(link_dir: &Path, worktree: &Path, relative: &Path) -> bool {
	fs::read_link(worktree.join(relative)).is_ok_and(|pointed| pointed == link_dir.join(relative))
}

#[must_use]
pub fn declared_file_list(link_dir: &Path, relative: &Path) -> Vec<PathBuf> {
	let mut child_list: Vec<PathBuf> = fs::read_dir(link_dir.join(relative))
		.into_iter()
		.flatten()
		.flatten()
		.map(|entry| relative.join(entry.file_name()))
		.collect();
	child_list.sort();
	child_list
		.into_iter()
		.flat_map(|child| {
			let path = link_dir.join(&child);
			if is_real_dir(&path) {
				declared_file_list(link_dir, &child)
			} else if path.is_file() {
				vec![child]
			} else {
				Vec::new()
			}
		})
		.collect()
}

fn is_real_dir(path: &Path) -> bool {
	fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

fn state(link_dir: &Path, worktree: &Path, relative: PathBuf) -> LinkState {
	let target = worktree.join(&relative);
	match fs::symlink_metadata(&target) {
		Err(_) => LinkState::Missing(relative),
		Ok(metadata) if !metadata.is_symlink() => LinkState::Blocked(relative),
		Ok(_) if points_into(link_dir, worktree, &relative) => LinkState::Linked(relative),
		Ok(_) => LinkState::Wrong(relative),
	}
}
