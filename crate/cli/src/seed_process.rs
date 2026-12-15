use std::io;
use std::path::{Path, PathBuf};

use proc::{Launched, Program, SpawnError};
use worktree::SeedSpawner;

pub(crate) type Detach<'a> = &'a dyn Fn(&Program) -> Result<Launched, SpawnError>;

pub(crate) struct ProcessSeedSpawner<'a> {
	binary: Result<PathBuf, String>,
	detach: Detach<'a>,
}

impl<'a> ProcessSeedSpawner<'a> {
	pub(crate) const fn new(binary: Result<PathBuf, String>, detach: Detach<'a>) -> Self {
		Self { binary, detach }
	}
}

impl SeedSpawner for ProcessSeedSpawner<'_> {
	fn spawn(&self, source: &Path, destination: &Path) -> io::Result<()> {
		let binary = self
			.binary
			.as_ref()
			.map_err(|message| io::Error::other(message.clone()))?;
		let program = Program::new(binary, destination)
			.arg_list(["worktree", "seed"])
			.arg(source)
			.arg(destination);
		(self.detach)(&program)
			.map(drop)
			.map_err(|error| error.source)
	}
}
