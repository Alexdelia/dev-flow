use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn write_cwd_file(path: &Path, directory: Option<&Path>) -> io::Result<()> {
	let body = directory.map(|directory| directory.to_string_lossy().into_owned());
	fs::write(path, body.unwrap_or_default())
}
