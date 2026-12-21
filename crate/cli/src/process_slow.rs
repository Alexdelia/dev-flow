use std::io;
use std::path::Path;
use std::time::Duration;

use checkout::{Git, GitOutput, GitStep};
use clock::SystemClock;
use proc::{Program, Real, UninheritedEnv};
use view::{SlowRunner, StatusOutput};

use crate::process_limit::bounded_run;

pub(crate) struct ProcessSlow<'a> {
	clock: SystemClock,
	terminate: &'a (dyn Fn(u32) -> io::Result<()> + Sync),
}

impl<'a> ProcessSlow<'a> {
	pub(crate) const fn new(
		clock: SystemClock,
		terminate: &'a (dyn Fn(u32) -> io::Result<()> + Sync),
	) -> Self {
		Self { clock, terminate }
	}

	fn run_program(
		&self,
		program: &Program,
		timeout: Duration,
	) -> io::Result<crate::process_limit::BoundedEnd> {
		bounded_run(
			&Real::new(UninheritedEnv::NONE),
			program,
			&self.clock,
			self.terminate,
			timeout,
		)
	}
}

impl Git for ProcessSlow<'_> {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		let timeout = step
			.timeout
			.ok_or_else(|| io::Error::other("slow git step needs a timeout"))?;
		let program = Program::new("git", &step.directory)
			.arg_list(step.argument.iter().map(String::as_str))
			.capture_stdout()
			.capture_stderr_apart();
		let ended = self.run_program(&program, timeout)?;
		if ended.timed_out {
			return Ok(GitOutput {
				passed: false,
				stdout: String::new(),
				stderr: format!("timed out after {}s", timeout.as_secs()),
			});
		}
		Ok(GitOutput {
			passed: ended.end.passed(),
			stdout: ended.end.stdout,
			stderr: ended.end.stderr_first.unwrap_or_default(),
		})
	}
}

impl SlowRunner for ProcessSlow<'_> {
	fn run_status(
		&self,
		argv: &[String],
		cwd: &Path,
		timeout_second: u64,
	) -> io::Result<StatusOutput> {
		let Some((program_name, argument)) = argv.split_first() else {
			return Err(io::Error::other("status command is empty"));
		};
		let program = Program::new(program_name, cwd)
			.arg_list(argument.iter().map(String::as_str))
			.capture_stdout()
			.capture_stderr_apart();
		let ended = self.run_program(&program, Duration::from_secs(timeout_second))?;
		if ended.timed_out {
			return Err(io::Error::other(format!(
				"timed out after {timeout_second}s"
			)));
		}
		Ok(StatusOutput {
			stdout: ended.end.stdout,
			stderr: ended.end.stderr_first.unwrap_or_default(),
		})
	}
}
