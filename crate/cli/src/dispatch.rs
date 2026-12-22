use std::env;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use app::{Context, Exit};
use checkout::{Git, GitOutput, GitStep};
use clock::{Clock as _, SystemClock};
use exec::{BareEnd, bare_run};
use proc::{Program, Runner};
use tokio::runtime::Runtime;
use ui::{Mode, OutputOption, Stdio};
use worktree::SeedSpawner;

use crate::command::{Cli, Command};
use crate::desktop::{Desktop, ProcessDesktop};
use crate::direnv::Direnv;
use crate::hook_input::{PROCESS, StandardInput};
use crate::process_slow::ProcessSlow;
use crate::seed_process::ProcessSeedSpawner;
use crate::{commit_command, mount, repo_command, session_command, view_command, worktree_command};

const DATA_HOME_DIR: &str = ".local/share";
const DATA_HOME_VARIABLE: &str = "XDG_DATA_HOME";
const RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";

pub(crate) struct Session<'a> {
	pub(crate) config_path: Option<PathBuf>,
	pub(crate) cwd: Option<PathBuf>,
	pub(crate) data_home: Option<PathBuf>,
	pub(crate) runtime_dir: Option<PathBuf>,
	pub(crate) home: Option<PathBuf>,
	pub(crate) input: &'a dyn StandardInput,
	pub(crate) git: &'a dyn Git,
	pub(crate) variable: &'a dyn Fn(&str) -> Option<OsString>,
	pub(crate) slow: &'a dyn view::SlowRunner,
	pub(crate) direnv: &'a dyn Direnv,
	pub(crate) desktop: &'a dyn Desktop,
	pub(crate) mode: Mode,
	pub(crate) now_second: i64,
	pub(crate) seed_spawner: &'a dyn SeedSpawner,
	pub(crate) stdio: &'a mut Stdio,
}

impl Session<'_> {
	pub(crate) fn joined(&self, path: &Path) -> PathBuf {
		if path.is_absolute() {
			return path.to_path_buf();
		}
		self.cwd.clone().unwrap_or_default().join(path)
	}

	pub(crate) fn printed(&mut self, text: &str) -> Result<(), CliError> {
		self.stdio
			.machine()
			.out(&format!("{text}\n"))
			.map_err(|error| CliError::io(format!("cannot write: {error}")))
	}

	pub(crate) fn warned(&mut self, text: &str) -> Result<(), CliError> {
		self.stdio
			.machine()
			.err(&format!("{text}\n"))
			.map_err(|error| CliError::io(format!("cannot write: {error}")))
	}
}

#[derive(Debug)]
pub(crate) struct CliError {
	pub(crate) exit: Exit,
	pub(crate) message: String,
}

impl CliError {
	pub(crate) fn cant_create(message: impl Into<String>) -> Self {
		Self {
			exit: Exit::CantCreate,
			message: message.into(),
		}
	}

	pub(crate) fn failure(message: impl Into<String>) -> Self {
		Self {
			exit: Exit::Unavailable,
			message: message.into(),
		}
	}

	pub(crate) fn refused(message: impl Into<String>) -> Self {
		Self {
			exit: Exit::NoPermission,
			message: message.into(),
		}
	}

	pub(crate) fn io(message: impl Into<String>) -> Self {
		Self {
			exit: Exit::IoError,
			message: message.into(),
		}
	}

	pub(crate) const fn interrupted() -> Self {
		Self {
			exit: Exit::Code(130),
			message: String::new(),
		}
	}

	pub(crate) fn usage(message: impl Into<String>) -> Self {
		Self {
			exit: Exit::Usage,
			message: message.into(),
		}
	}
}

pub(crate) fn dispatch(
	cli: &Cli,
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	if let Command::Core(core) = &cli.command {
		return cli_core::dispatch(core, argument_list, option, &mount::MOUNT, context);
	}
	let clock = (context.clock)();
	let runtime = match (context.runtime)() {
		Ok(runtime) => runtime,
		Err(_error) => return Exit::IoError,
	};
	let git = ProcessGit {
		clock,
		runner: context.runner,
		runtime,
	};
	let mode = ui::mode(
		&option,
		context.stdio.terminal(),
		&context.env.ui,
		&view::THEME,
	);
	let binary = (context.binary)().map_err(|error| error.to_string());
	let seed_spawner = ProcessSeedSpawner::new(binary, context.detach);
	let desktop = ProcessDesktop::new(clock, context.runner, &git.runtime);
	let slow = ProcessSlow::new(clock, context.terminate);
	let variable = |name: &str| env::var_os(name);
	let mut session = Session {
		config_path: context
			.env
			.config_home
			.as_deref()
			.map(repo_list::path_in)
			.or_else(repo_list::default_path),
		cwd: context.env.cwd.as_ref().ok().cloned(),
		data_home: data_home(context.env.home.as_deref()),
		runtime_dir: runtime_dir(),
		home: context.env.home.clone(),
		input: &PROCESS,
		git: &git,
		variable: &variable,
		slow: &slow,
		direnv: &git,
		desktop: &desktop,
		mode,
		now_second: clock.now().as_second(),
		seed_spawner: &seed_spawner,
		stdio: context.stdio,
	};
	let result = match &cli.command {
		Command::Core(_) => Err(CliError::usage("core command outside its dispatch")),
		Command::Repo(command) => repo_command::run(command, &mut session),
		Command::Worktree(command) => worktree_command::run(command, &mut session),
		Command::Session(command) => {
			session_command::dispatch(command, &session);
			Ok(())
		}
		Command::View(command) => view_command::run(command, &mut session),
		Command::Commit(args) => commit_command::run(args, &session),
	};
	reported(result, &mut session)
}

pub(crate) fn reported(result: Result<(), CliError>, session: &mut Session<'_>) -> Exit {
	result.map_or_else(
		|error| {
			if error.message.is_empty() {
				return error.exit;
			}
			let written = session.stdio.machine().err(&format!("{}\n", error.message));
			written.map_or(Exit::IoError, |()| error.exit)
		},
		|()| Exit::Ok,
	)
}

fn runtime_dir() -> Option<PathBuf> {
	env::var_os(RUNTIME_DIR_VARIABLE)
		.filter(|value| !value.is_empty() && Path::new(value).is_absolute())
		.map(PathBuf::from)
}

fn data_home(home: Option<&Path>) -> Option<PathBuf> {
	env::var_os(DATA_HOME_VARIABLE)
		.filter(|value| !value.is_empty() && Path::new(value).is_absolute())
		.map(PathBuf::from)
		.or_else(|| home.map(|home| home.join(DATA_HOME_DIR)))
}

struct ProcessGit<'a> {
	clock: SystemClock,
	runner: &'a dyn Runner,
	runtime: Runtime,
}

impl ProcessGit<'_> {
	fn run_program(&self, program: &Program) -> io::Result<BareEnd> {
		self.runtime
			.block_on(bare_run(self.runner, program, &self.clock))
			.map_err(|error| error.source)
	}
}

impl Git for ProcessGit<'_> {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		let program = Program::new("git", &step.directory)
			.arg_list(step.argument.iter().map(String::as_str))
			.capture_stdout()
			.capture_stderr_apart();
		let ended = self.run_program(&program)?;
		Ok(GitOutput {
			passed: ended.passed(),
			stderr: ended.stderr_tail.join("\n"),
			stdout: ended.stdout,
		})
	}
}

impl Direnv for ProcessGit<'_> {
	fn allow(&self, directory: &Path) -> io::Result<()> {
		let program = Program::new("direnv", directory)
			.arg("allow")
			.arg(directory);
		let ended = self.run_program(&program)?;
		if ended.passed() {
			return Ok(());
		}
		let message = if ended.stderr_tail.is_empty() {
			String::from("direnv allow failed")
		} else {
			format!("direnv allow failed: {}", ended.stderr_tail.join("\n"))
		};
		Err(io::Error::other(message))
	}
}
