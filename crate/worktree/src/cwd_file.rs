use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub(crate) fn write_cwd_file(path: &Path, directory: Option<&Path>) -> io::Result<()> {
	let body = directory.map_or(&[][..], |directory| directory.as_os_str().as_bytes());
	fs::write(path, body)
}
