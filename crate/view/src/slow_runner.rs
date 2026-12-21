use std::io;
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusOutput {
	pub stdout: String,
	pub stderr: String,
}

pub trait SlowRunner: checkout::Git + Send + Sync {
	fn run_status(
		&self,
		argv: &[String],
		cwd: &Path,
		timeout_second: u64,
	) -> io::Result<StatusOutput>;
}
