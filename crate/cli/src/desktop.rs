use std::io;
use std::path::Path;

use clock::SystemClock;
use exec::{BareEnd, bare_run};
use proc::{Program, Runner};
use tokio::runtime::Runtime;

pub(crate) trait Desktop {
	fn current_activity(&self) -> io::Result<Option<String>>;

	fn rename_activity(&self, old: &str, new: &str) -> io::Result<()>;

	fn activate_activity(&self, name: &str) -> io::Result<()>;

	fn open_activity(
		&self,
		name: &str,
		directory: &Path,
		claude_argument_list: &[String],
	) -> io::Result<()>;
}

pub(crate) struct ProcessDesktop<'a> {
	clock: SystemClock,
	runner: &'a dyn Runner,
	runtime: &'a Runtime,
}

impl<'a> ProcessDesktop<'a> {
	pub(crate) const fn new(
		clock: SystemClock,
		runner: &'a dyn Runner,
		runtime: &'a Runtime,
	) -> Self {
		Self {
			clock,
			runner,
			runtime,
		}
	}

	fn run_program(&self, program: &Program) -> io::Result<BareEnd> {
		self.runtime
			.block_on(bare_run(self.runner, program, &self.clock))
			.map_err(|error| error.source)
	}

	fn checked(&self, operation: &str, program: &Program) -> io::Result<BareEnd> {
		let ended = self.run_program(program)?;
		if ended.passed() {
			return Ok(ended);
		}
		let detail = if ended.stderr_tail.is_empty() {
			String::new()
		} else {
			format!(": {}", ended.stderr_tail.join("\n"))
		};
		Err(io::Error::other(format!(
			"dev-flow-desktop {operation} failed{detail}"
		)))
	}
}

impl Desktop for ProcessDesktop<'_> {
	fn current_activity(&self) -> io::Result<Option<String>> {
		let program = Program::new("dev-flow-desktop", Path::new("/"))
			.arg("current")
			.capture_stdout()
			.capture_stderr_apart();
		let ended = match self.run_program(&program) {
			Ok(ended) => ended,
			Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
			Err(error) => return Err(error),
		};
		if !ended.passed() {
			let detail = if ended.stderr_tail.is_empty() {
				String::new()
			} else {
				format!(": {}", ended.stderr_tail.join("\n"))
			};
			return Err(io::Error::other(format!(
				"dev-flow-desktop current failed{detail}"
			)));
		}
		let trimmed = ended.stdout.trim();
		Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
	}

	fn rename_activity(&self, old: &str, new: &str) -> io::Result<()> {
		let program = Program::new("dev-flow-desktop", Path::new("/"))
			.arg("rename")
			.arg(old)
			.arg(new)
			.capture_stderr_apart();
		self.checked("rename", &program).map(drop)
	}

	fn activate_activity(&self, name: &str) -> io::Result<()> {
		let program = Program::new("dev-flow-desktop", Path::new("/"))
			.arg("activate")
			.arg(name)
			.capture_stderr_apart();
		self.checked("activate", &program).map(drop)
	}

	fn open_activity(
		&self,
		name: &str,
		directory: &Path,
		claude_argument_list: &[String],
	) -> io::Result<()> {
		let program = Program::new("dev-flow-desktop", directory)
			.arg("open")
			.arg(name)
			.arg(directory)
			.arg("--")
			.arg_list(claude_argument_list.iter().map(String::as_str))
			.capture_stderr_apart();
		self.checked("open", &program).map(drop)
	}
}
