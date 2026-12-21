use std::fs;
use std::path::{Path, PathBuf};

use app::Exit;
use clap::{ColorChoice, Parser as _};
use session::{SessionRecord, SessionStatus};
use ui::test_support::asked_list::AskedList;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{OutputOption, UiEnv};

use crate::command::{Cli, Command};
use crate::dispatch::reported;
use crate::test_support::{Fixture, NOW_SECOND, Sandbox};
use crate::view_command;

pub(crate) const BARE: &str = r#"{"layout":"bare"}"#;

pub(crate) fn state_root(sandbox: &Sandbox) -> PathBuf {
	sandbox.dir.path().join("state")
}

pub(crate) fn list_with_state(sandbox: &Sandbox, repo_json: &str) {
	let state = state_root(sandbox);
	sandbox.write_list(&format!(
		r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":"{}","default":true}}],"repo":{repo_json}}}"#,
		sandbox.root.display(),
		state.display()
	));
}

pub(crate) fn write_progress(sandbox: &Sandbox, repo: &str, slug: &str, frontmatter: &str) {
	write_progress_at(&state_root(sandbox), repo, slug, frontmatter);
}

pub(crate) fn write_progress_at(state: &Path, repo: &str, slug: &str, frontmatter: &str) {
	let folder = state.join("repo").join(repo).join("branch").join(slug);
	fs::create_dir_all(&folder).expect("branch folder");
	fs::write(
		folder.join("progress.md"),
		format!("---\n{frontmatter}\n---\n\n## Resume here\n"),
	)
	.expect("progress");
}

pub(crate) fn state_at(sandbox: &Sandbox, name: &str) -> PathBuf {
	let state = sandbox.dir.path().join(name);
	fs::create_dir_all(&state).expect("state root");
	state
}

pub(crate) fn root_dir(sandbox: &Sandbox, name: &str) -> PathBuf {
	let root = sandbox.dir.path().join(name);
	fs::create_dir_all(&root).expect("root dir");
	root
}

pub(crate) fn root_entry(name: &str, path: &Path, state: Option<&Path>, default: bool) -> String {
	let state_json = state.map_or_else(
		|| String::from("null"),
		|path| format!("\"{}\"", path.display()),
	);
	format!(
		r#"{{"name":"{name}","path":"{}","state_root":{state_json},"default":{default}}}"#,
		path.display()
	)
}

pub(crate) fn write_roots(sandbox: &Sandbox, root_entries: &str, repo_json: &str) {
	sandbox.write_list(&format!(
		r#"{{"version":1,"root":[{root_entries}],"repo":{repo_json}}}"#
	));
}

pub(crate) fn write_session(
	sandbox: &Sandbox,
	id: &str,
	status: SessionStatus,
	cwd: &Path,
	activity: Option<&str>,
) {
	let directory = session::directory(&sandbox.runtime_dir);
	session::write(
		&directory,
		id,
		&SessionRecord {
			cwd: cwd.to_path_buf(),
			status,
			time: NOW_SECOND - 125,
			activity: activity.map(str::to_owned),
		},
	)
	.expect("session");
}

pub(crate) fn plain_repo(sandbox: &Sandbox) -> PathBuf {
	let directory = sandbox.root.join("plain");
	let git_dir = directory.join(".git");
	fs::create_dir_all(&git_dir).expect("plain git");
	fs::write(git_dir.join("HEAD"), "ref: refs/heads/feature/plain\n").expect("head");
	directory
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
	let mut captured = captured(Some((20, 80)));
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

pub(crate) fn two_root_fixture(
	sandbox: &Sandbox,
	p_default: bool,
) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
	let p_path = root_dir(sandbox, "p");
	let dev_path = root_dir(sandbox, "dev");
	let p_state = state_at(sandbox, "p-state");
	let dev_state = state_at(sandbox, "dev-state");
	write_progress_at(
		&p_state,
		"p",
		"one",
		"goal: none\nrepo: p\nbranch: feature/p\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: p",
	);
	write_progress_at(
		&dev_state,
		"dev",
		"two",
		"goal: none\nrepo: dev\nbranch: feature/d\nstatus: build\nwait: none\nupdated: 2026-12-11\nnext: dev",
	);
	let roots = format!(
		"{},{}",
		root_entry("p", &p_path, Some(&p_state), p_default),
		root_entry("dev", &dev_path, Some(&dev_state), false)
	);
	write_roots(sandbox, &roots, "{}");
	(p_path, dev_path, p_state, dev_state)
}

pub(crate) fn out(captured: &Captured) -> String {
	captured.out.text().expect("out")
}

pub(crate) fn err(captured: &Captured) -> String {
	captured.err.text().expect("err")
}

pub(crate) fn dev_with_feature(sandbox: &Sandbox) -> Fixture {
	list_with_state(sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &["main", "feature/x"]);
	write_progress(
		sandbox,
		"dev",
		"feature-x",
		"goal: 3\nrepo: dev\nbranch: feature/x\nstatus: build\ntask: 1/2\nwait: agent\nupdated: 2026-12-10\nnext: link",
	);
	fixture
}
