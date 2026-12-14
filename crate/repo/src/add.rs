use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use checkout::{Git, GitError, GitStep, step};

use crate::git_file::{GIT_FILE, write_git_file};
use crate::object_format::{OBJECT_FORMAT, object_format};
use crate::refspec::set_fetch_refspec;

const BARE_DIR: &str = ".bare";
const MAIN_DIR: &str = "main";

pub struct AddRequest<'a> {
	pub git: &'a dyn Git,
	pub root: &'a Path,
	pub url: &'a str,
}

impl std::fmt::Debug for AddRequest<'_> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("AddRequest")
			.field("root", &self.root)
			.field("url", &self.url)
			.finish_non_exhaustive()
	}
}

#[derive(Debug)]
pub enum AddError {
	Exists(PathBuf),
	ObjectFormat(String),
	Git(GitError),
	Io(io::Error, PathBuf),
}

impl AddError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Exists(path) => format!("{} already exists", path.display()),
			Self::ObjectFormat(format) => {
				format!("repo uses the {format} object format, nix reads sha1 only; not adding it")
			}
			Self::Git(error) => error.reason(),
			Self::Io(error, path) => format!("{}: {error}", path.display()),
		}
	}
}

pub fn add(request: &AddRequest<'_>) -> Result<PathBuf, AddError> {
	let bare = request.root.join(BARE_DIR);
	if bare.exists() {
		return Err(AddError::Exists(bare));
	}
	let bare_text = bare.to_string_lossy();
	let _ = step(
		request.git,
		&GitStep::new(
			request.root,
			"clone --bare",
			&["clone", "--bare", request.url, &bare_text],
		),
	)
	.map_err(AddError::Git)?;
	let format = object_format(request.git, &bare).map_err(AddError::Git)?;
	if format != OBJECT_FORMAT {
		remove_bare(&bare)?;
		return Err(AddError::ObjectFormat(format));
	}
	write_git_file(request.root)
		.map_err(|error| AddError::Io(error, request.root.join(GIT_FILE)))?;
	set_fetch_refspec(request.git, &bare).map_err(AddError::Git)?;
	let _ = step(
		request.git,
		&GitStep::new(
			&bare,
			"worktree add",
			&["worktree", "add", &main_text(request.root)],
		),
	)
	.map_err(AddError::Git)?;
	Ok(request.root.join(MAIN_DIR))
}

fn remove_bare(bare: &Path) -> Result<(), AddError> {
	match fs::remove_dir_all(bare) {
		Ok(()) => Ok(()),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
		Err(error) => Err(AddError::Io(error, bare.to_path_buf())),
	}
}

fn main_text(root: &Path) -> String {
	root.join(MAIN_DIR).to_string_lossy().into_owned()
}
