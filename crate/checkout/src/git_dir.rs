use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::worktree::Worktree;

const HEAD_PREFIX: &str = "ref: refs/heads/";
const BRANCH_REF_PREFIX: &str = "refs/heads/";
const REBASE_HEAD_NAME_LIST: [&str; 2] = ["rebase-merge/head-name", "rebase-apply/head-name"];
const BISECT_START: &str = "BISECT_START";
const LOCKED_FILE: &str = "locked";
const INITIALIZING_REASON: &str = "initializing";
const OBJECT_ID_LENGTH_LIST: [usize; 2] = [40, 64];

pub(crate) fn read_worktree_list(bare: &Path) -> io::Result<Vec<Worktree>> {
	let metadata_root = bare.join("worktrees");
	if !metadata_root.is_dir() {
		return Ok(Vec::new());
	}
	fs::read_dir(metadata_root)
		.and_then(|entry_list| {
			entry_list
				.map(|entry| entry.and_then(|entry| read_worktree(&entry.path())))
				.collect::<io::Result<Vec<Option<Worktree>>>>()
		})
		.map(|list| list.into_iter().flatten().collect())
}

pub(crate) fn read_complete_worktree_list(bare: &Path) -> io::Result<Vec<Worktree>> {
	let metadata_root = bare.join("worktrees");
	if !metadata_root.is_dir() {
		return Ok(Vec::new());
	}
	fs::read_dir(metadata_root).and_then(|entry_list| {
		entry_list
			.map(|entry| entry.and_then(|entry| complete_worktree(&entry.path())))
			.collect::<io::Result<Vec<Option<Worktree>>>>()
			.map(|list| list.into_iter().flatten().collect())
	})
}

fn complete_worktree(metadata: &Path) -> io::Result<Option<Worktree>> {
	read_worktree(metadata).and_then(|worktree| match worktree {
		Some(worktree) => Ok(Some(worktree)),
		None if is_initializing(metadata) => Ok(None),
		None => Err(io::Error::from(io::ErrorKind::InvalidData)),
	})
}

fn is_initializing(metadata: &Path) -> bool {
	fs::read_to_string(metadata.join(LOCKED_FILE))
		.is_ok_and(|reason| reason.trim_end() == INITIALIZING_REASON)
}

fn read_worktree(metadata: &Path) -> io::Result<Option<Worktree>> {
	read_if_present(&metadata.join("gitdir")).and_then(|gitdir| {
		read_if_present(&metadata.join("HEAD")).map(|head| {
			gitdir
				.zip(head)
				.map(|(gitdir, head)| build(metadata, &gitdir, head.trim_end()))
		})
	})
}

fn read_if_present(file: &Path) -> io::Result<Option<String>> {
	fs::read_to_string(file).map(Some).or_else(|error| {
		if error.kind() == io::ErrorKind::NotFound {
			Ok(None)
		} else {
			Err(error)
		}
	})
}

fn build(metadata: &Path, gitdir: &str, head: &str) -> Worktree {
	let git_file = normalized(&metadata.join(gitdir.strip_suffix('\n').unwrap_or(gitdir)));
	let (branch, operation_in_progress) = head.strip_prefix(HEAD_PREFIX).map_or_else(
		|| operation_branch(metadata).map_or((None, false), |branch| (Some(branch), true)),
		|branch| (Some(branch.to_owned()), false),
	);
	Worktree {
		name: metadata
			.file_name()
			.unwrap_or_default()
			.to_string_lossy()
			.into_owned(),
		path: git_file.parent().unwrap_or(&git_file).to_path_buf(),
		branch,
		operation_in_progress,
		index_modified: fs::metadata(metadata.join("index"))
			.and_then(|index| index.modified())
			.ok(),
	}
}

fn operation_branch(metadata: &Path) -> Option<String> {
	REBASE_HEAD_NAME_LIST
		.iter()
		.find_map(|file| first_line(&metadata.join(file)))
		.map_or_else(
			|| first_line(&metadata.join(BISECT_START)).filter(|name| !is_object_id(name)),
			|head_name| head_name.strip_prefix(BRANCH_REF_PREFIX).map(str::to_owned),
		)
}

fn first_line(file: &Path) -> Option<String> {
	fs::read_to_string(file)
		.ok()
		.and_then(|text| text.lines().next().map(str::to_owned))
}

fn is_object_id(name: &str) -> bool {
	OBJECT_ID_LENGTH_LIST.contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn normalized(path: &Path) -> PathBuf {
	path.components()
		.fold(PathBuf::new(), |mut result, component| {
			match component {
				Component::ParentDir => {
					let _ = result.pop();
				}
				other => result.push(other),
			}
			result
		})
}
