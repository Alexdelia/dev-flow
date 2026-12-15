use std::io;
use std::path::{Path, PathBuf};

const HEAD_FILE: &str = "HEAD";
const CONFIG_FILE: &str = "config";
const OBJECTS_DIR: &str = "objects";
const DOT_BARE: &str = ".bare";

pub fn git_dir_of(root: &Path) -> io::Result<PathBuf> {
	let dot_bare = root.join(DOT_BARE);
	if is_git_dir(&dot_bare) {
		return Ok(dot_bare);
	}
	if is_git_dir(root) {
		return Ok(root.to_path_buf());
	}
	Err(io::Error::new(
		io::ErrorKind::NotFound,
		format!(
			"no bare git dir at {} or {}",
			dot_bare.display(),
			root.display()
		),
	))
}

fn is_git_dir(path: &Path) -> bool {
	path.join(HEAD_FILE).is_file()
		&& path.join(CONFIG_FILE).is_file()
		&& path.join(OBJECTS_DIR).is_dir()
}
