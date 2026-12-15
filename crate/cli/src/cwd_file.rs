use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub(crate) fn record(cwd_file: Option<&Path>, directory: Option<&Path>) -> io::Result<()> {
	cwd_file.map_or(Ok(()), |file| {
		let body = directory.map_or_else(Vec::new, |directory| {
			directory.as_os_str().as_bytes().to_vec()
		});
		fs::write(file, body)
	})
}
