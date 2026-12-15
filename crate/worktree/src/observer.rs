use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedOutcome {
	Copied,
	Skipped,
	Pruned,
	Failed,
}

pub trait Observer {
	fn started(&self, _entry: &Path) {}

	fn finished(&self, _entry: &Path, _outcome: SeedOutcome) {}

	fn warn(&self, _message: &str) {}

	fn cancelled(&self) -> bool {
		false
	}
}

#[derive(Clone, Copy, Debug)]
pub struct Silent;

impl Observer for Silent {}

pub const SILENT: Silent = Silent;
