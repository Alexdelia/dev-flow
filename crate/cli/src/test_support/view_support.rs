use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use app::Exit;
use checkout::{Git, GitOutput, GitStep};
use clap::{ColorChoice, Parser as _};
use ui::test_support::asked_list::AskedList;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{LiveChoice, OutputOption, UiEnv};
use view::{SlowRunner, StatusOutput};

use crate::command::{Cli, Command};
use crate::dispatch::reported;
use crate::test_support::Sandbox;
use crate::view_command;

#[derive(Debug, Default)]
struct FakeSlowState {
	git_script: VecDeque<io::Result<GitOutput>>,
	status_script: VecDeque<io::Result<StatusOutput>>,
	git_call_list: Vec<(Vec<String>, PathBuf, Option<Duration>)>,
	status_call_list: Vec<(Vec<String>, PathBuf, u64)>,
}

#[derive(Debug, Default)]
pub(crate) struct FakeSlow {
	state: Mutex<FakeSlowState>,
}

impl FakeSlow {
	fn state(&self) -> MutexGuard<'_, FakeSlowState> {
		self.state.lock().unwrap_or_else(PoisonError::into_inner)
	}

	pub(crate) fn push_git(&self, result: GitOutput) {
		self.state().git_script.push_back(Ok(result));
	}

	pub(crate) fn push_status(&self, result: StatusOutput) {
		self.state().status_script.push_back(Ok(result));
	}

	pub(crate) fn push_status_error(&self, error: io::Error) {
		self.state().status_script.push_back(Err(error));
	}

	pub(crate) fn git_call_list(&self) -> Vec<(Vec<String>, PathBuf, Option<Duration>)> {
		self.state().git_call_list.clone()
	}

	pub(crate) fn status_call_list(&self) -> Vec<(Vec<String>, PathBuf, u64)> {
		self.state().status_call_list.clone()
	}
}

impl Git for FakeSlow {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		let mut state = self.state();
		state
			.git_call_list
			.push((step.argument.clone(), step.directory.clone(), step.timeout));
		state.git_script.pop_front().unwrap_or_else(|| {
			Ok(GitOutput {
				passed: true,
				stdout: String::new(),
				stderr: String::new(),
			})
		})
	}
}

impl SlowRunner for FakeSlow {
	fn run_status(
		&self,
		argv: &[String],
		cwd: &Path,
		timeout_second: u64,
	) -> io::Result<StatusOutput> {
		let mut state = self.state();
		state
			.status_call_list
			.push((argv.to_vec(), cwd.to_path_buf(), timeout_second));
		state.status_script.pop_front().unwrap_or_else(|| {
			Ok(StatusOutput {
				stdout: String::from(r#"{"version":1,"field":{}}"#),
				stderr: String::new(),
			})
		})
	}
}

pub(crate) fn parsed(argument: &[&str]) -> crate::command::ViewArgs {
	let full: Vec<&str> = ["dev-flow", "view"]
		.iter()
		.chain(argument.iter())
		.copied()
		.collect();
	match Cli::try_parse_from(full).expect("parse").command {
		Command::View(args) => args,
		other => panic!("not a view command: {other:?}"),
	}
}

pub(crate) fn ran(
	sandbox: &Sandbox,
	argument: &[&str],
	pick: Option<usize>,
	cwd: Option<&Path>,
) -> (Exit, Captured) {
	ran_with_option(
		sandbox,
		argument,
		pick,
		cwd,
		OutputOption {
			color: Some(ColorChoice::Never),
			live: Some(LiveChoice::Never),
			..OutputOption::default()
		},
		&UiEnv::default(),
	)
}

pub(crate) fn ran_with_option(
	sandbox: &Sandbox,
	argument: &[&str],
	pick: Option<usize>,
	cwd: Option<&Path>,
	option: OutputOption,
	env: &UiEnv,
) -> (Exit, Captured) {
	ran_captured(
		sandbox,
		argument,
		pick,
		cwd,
		option,
		env,
		captured(Some((20, 80))),
	)
}

pub(crate) fn ran_piped(
	sandbox: &Sandbox,
	argument: &[&str],
	pick: Option<usize>,
	cwd: Option<&Path>,
) -> (Exit, Captured) {
	ran_captured(
		sandbox,
		argument,
		pick,
		cwd,
		OutputOption {
			color: Some(ColorChoice::Never),
			..OutputOption::default()
		},
		&UiEnv::default(),
		captured(None),
	)
}

fn ran_captured(
	sandbox: &Sandbox,
	argument: &[&str],
	pick: Option<usize>,
	cwd: Option<&Path>,
	option: OutputOption,
	env: &UiEnv,
	mut captured: Captured,
) -> (Exit, Captured) {
	if let Some(index) = pick {
		captured.stdio = captured
			.stdio
			.with_prompter(Box::new(ScriptedPrompter::new(vec![ScriptedAnswer::Pick(
				Some(index),
			)])));
	}
	let mode = ui::mode(&option, captured.stdio.terminal(), env, &view::THEME);
	let args = parsed(argument);
	let mut session = sandbox.session(&mut captured.stdio, cwd);
	session.mode = mode;
	let exit = reported(view_command::run(&args, &mut session), &mut session);
	(exit, captured)
}

pub(crate) fn ran_with_answers(
	sandbox: &Sandbox,
	argument: &[&str],
	cwd: Option<&Path>,
	answer_list: Vec<ScriptedAnswer>,
) -> (Exit, Captured, AskedList) {
	let mut captured = captured(Some((20, 80)));
	let prompter = ScriptedPrompter::new(answer_list);
	let asked = prompter.asked();
	captured.stdio = captured.stdio.with_prompter(Box::new(prompter));
	let option = OutputOption {
		color: Some(ColorChoice::Never),
		live: Some(LiveChoice::Never),
		..OutputOption::default()
	};
	let mode = ui::mode(
		&option,
		captured.stdio.terminal(),
		&UiEnv::default(),
		&view::THEME,
	);
	let args = parsed(argument);
	let mut session = sandbox.session(&mut captured.stdio, cwd);
	session.mode = mode;
	let exit = reported(view_command::run(&args, &mut session), &mut session);
	(exit, captured, asked)
}

pub(crate) fn out(captured: &Captured) -> String {
	captured.out.text().expect("out")
}

pub(crate) fn err(captured: &Captured) -> String {
	captured.err.text().expect("err")
}
