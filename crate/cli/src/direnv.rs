use std::io;
use std::path::Path;

pub(crate) trait Direnv {
	fn allow(&self, directory: &Path) -> io::Result<()>;
}
