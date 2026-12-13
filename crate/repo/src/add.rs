use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use checkout::{Git, GitError, GitStep, step};

const BARE_DIR: &str = ".bare";
const GIT_FILE: &str = ".git";
const MAIN_DIR: &str = "main";
const FETCH_REFSPEC: &str = "+refs/heads/*:refs/remotes/origin/*";
const OBJECT_FORMAT: &str = "sha1";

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
	let format = object_format(request, &bare).map_err(AddError::Git)?;
	if format != OBJECT_FORMAT {
		let _ = fs::remove_dir_all(&bare);
		return Err(AddError::ObjectFormat(format));
	}
	write_git_file(request.root)
		.map_err(|error| AddError::Io(error, request.root.join(GIT_FILE)))?;
	let _ = step(
		request.git,
		&GitStep::new(
			&bare,
			"config remote.origin.fetch",
			&["config", "remote.origin.fetch", FETCH_REFSPEC],
		),
	)
	.map_err(AddError::Git)?;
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

fn main_text(root: &Path) -> String {
	root.join(MAIN_DIR).to_string_lossy().into_owned()
}

fn object_format(request: &AddRequest<'_>, bare: &Path) -> Result<String, GitError> {
	step(
		request.git,
		&GitStep::new(
			bare,
			"rev-parse --show-object-format",
			&["rev-parse", "--show-object-format"],
		),
	)
	.map(|output| output.stdout.trim().to_owned())
}

fn write_git_file(root: &Path) -> io::Result<()> {
	fs::write(root.join(GIT_FILE), format!("gitdir: ./{BARE_DIR}\n"))
}
