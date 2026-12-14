use std::fs;
use std::io;
use std::path::Path;

pub(crate) const GIT_FILE: &str = ".git";

pub(crate) fn write_git_file(root: &Path) -> io::Result<()> {
	fs::write(root.join(GIT_FILE), "gitdir: ./.bare\n")
}
