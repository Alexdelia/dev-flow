use std::fs;
use std::path::{Path, PathBuf};

use app::Exit;
use clap::{ColorChoice, Parser as _};
use session::{SessionRecord, SessionStatus};
use ui::test_support::asked_list::AskedList;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{ColorEnv, OutputOption, UiEnv};

use crate::command::{Cli, Command};
use crate::dispatch::reported;
use crate::test_support::{Fixture, NOW_SECOND, Sandbox};
use crate::view_command;

const BARE: &str = r#"{"layout":"bare"}"#;

fn state_root(sandbox: &Sandbox) -> PathBuf {
	sandbox.dir.path().join("state")
}

fn list_with_state(sandbox: &Sandbox, repo_json: &str) {
	let state = state_root(sandbox);
	sandbox.write_list(&format!(
		r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":"{}","default":true}}],"repo":{repo_json}}}"#,
		sandbox.root.display(),
		state.display()
	));
}

fn write_progress(sandbox: &Sandbox, repo: &str, slug: &str, frontmatter: &str) {
	write_progress_at(&state_root(sandbox), repo, slug, frontmatter);
}

fn write_progress_at(state: &Path, repo: &str, slug: &str, frontmatter: &str) {
	let folder = state.join("repo").join(repo).join("branch").join(slug);
	fs::create_dir_all(&folder).expect("branch folder");
	fs::write(
		folder.join("progress.md"),
		format!("---\n{frontmatter}\n---\n\n## Resume here\n"),
	)
	.expect("progress");
}

fn state_at(sandbox: &Sandbox, name: &str) -> PathBuf {
	let state = sandbox.dir.path().join(name);
	fs::create_dir_all(&state).expect("state root");
	state
}

fn root_dir(sandbox: &Sandbox, name: &str) -> PathBuf {
	let root = sandbox.dir.path().join(name);
	fs::create_dir_all(&root).expect("root dir");
	root
}

fn root_entry(name: &str, path: &Path, state: Option<&Path>, default: bool) -> String {
	let state_json = state.map_or_else(
		|| String::from("null"),
		|path| format!("\"{}\"", path.display()),
	);
	format!(
		r#"{{"name":"{name}","path":"{}","state_root":{state_json},"default":{default}}}"#,
		path.display()
	)
}

fn write_roots(sandbox: &Sandbox, root_entries: &str, repo_json: &str) {
	sandbox.write_list(&format!(
		r#"{{"version":1,"root":[{root_entries}],"repo":{repo_json}}}"#
	));
}

fn write_session(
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

fn plain_repo(sandbox: &Sandbox) -> PathBuf {
	let directory = sandbox.root.join("plain");
	let git_dir = directory.join(".git");
	fs::create_dir_all(&git_dir).expect("plain git");
	fs::write(git_dir.join("HEAD"), "ref: refs/heads/feature/plain\n").expect("head");
	directory
}

fn parsed(argument: &[&str]) -> crate::command::ViewArgs {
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

fn ran(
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

fn ran_with_option(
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

fn ran_with_answers(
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

fn two_root_fixture(sandbox: &Sandbox, p_default: bool) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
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

fn out(captured: &Captured) -> String {
	captured.out.text().expect("out")
}

fn err(captured: &Captured) -> String {
	captured.err.text().expect("err")
}

fn dev_with_feature(sandbox: &Sandbox) -> Fixture {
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

#[test]
fn list_prints_the_board_with_associated_session() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&fixture.worktree("feature/x"),
		Some("dev/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &[], None, Some(&fixture.worktree("feature/x")));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.starts_with("needs you 1\n"), "{text}");
	assert!(text.contains("dev/feature-x"));
	assert!(text.contains("    session 12345678 waiting\n"));
	assert!(!text.contains("    stalled\n"));
	assert_eq!(err(&captured), "");
}

#[test]
fn list_plain_output_prints_all_sections_without_ansi() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		Some("dev/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &[], None, Some(&cwd));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.starts_with("needs you 1\ndev/feature-x"), "{text}");
	assert!(!text.contains('\u{1b}'), "{text:?}");
	assert!(
		text.contains("\nin motion 0\nnone\n\nstalled 0\nnone\n\nno plan data 0\nnone\n"),
		"{text}"
	);
}

#[test]
fn list_no_color_output_has_no_ansi_on_a_terminal() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	let env = UiEnv {
		color: ColorEnv {
			no_color: true,
			..ColorEnv::default()
		},
		..UiEnv::default()
	};
	let (exit, captured) = ran_with_option(
		&sandbox,
		&[],
		None,
		Some(&cwd),
		OutputOption::default(),
		&env,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(!text.contains('\u{1b}'), "{text:?}");
	assert!(text.starts_with("needs you 0\nnone\n"), "{text}");
}

#[test]
fn list_color_always_output_uses_the_view_theme() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	let option = OutputOption {
		color: Some(ColorChoice::Always),
		..OutputOption::default()
	};
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, Some(&cwd), option, &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(
		text.contains("\u{1b}[33mneeds you \u{1b}[0m\u{1b}[2m0\u{1b}[0m"),
		"{text:?}"
	);
	assert!(
		text.contains("\u{1b}[38;2;130;170;255mbuild\u{1b}[0m"),
		"{text:?}"
	);
}

#[test]
fn list_markup_output_keeps_leaf_tags() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		Some("dev/feature-x"),
	);
	let option = OutputOption {
		markup: true,
		..OutputOption::default()
	};
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, Some(&cwd), option, &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("{section}needs you 1{/}"), "{text:?}");
	assert!(text.contains("{plan_id}dev/feature-x{/}"), "{text:?}");
	assert!(text.contains("{phase}build{/}"), "{text:?}");
	assert!(
		text.contains("{note}session 12345678 waiting{/}"),
		"{text:?}"
	);
}

#[test]
fn list_empty_board_prints_nothing() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let _fixture = sandbox.bare("dev", &["main"]);
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), "");
}

#[test]
fn pick_with_nothing_actionable_prints_short_message() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let _fixture = sandbox.bare("dev", &["main"]);
	let (exit, captured) = ran(&sandbox, &["--pick"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "nothing waiting or stalled\n");
}

#[test]
fn pick_jumps_waiting_session_by_activating_activity() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		Some("dev/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&cwd));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(*sandbox.desktop.activate_call.borrow(), ["dev/feature-x"]);
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_waiting_session_without_activity_is_usage() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		None,
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&cwd));
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("1234567890abcdef"));
	assert!(err(&captured).contains("activity"));
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_opens_plain_repo_checkout_with_resume_plan() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"plain":{"layout":"plain"}}"#);
	let directory = plain_repo(&sandbox);
	write_progress(
		&sandbox,
		"plain",
		"feature",
		"goal: none\nrepo: plain\nbranch: feature/plain\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: work",
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let state_folder = state_root(&sandbox).join("repo/plain/branch/feature");
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "plain/feature");
	assert_eq!(open[0].1, directory);
	assert_eq!(
		open[0].2,
		[format!("/resume-plan {}", state_folder.display())]
	);
}

#[test]
fn pick_opens_existing_bare_worktree_with_local_resume() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let directory = fixture.worktree("feature/x");
	let encoded = directory
		.to_string_lossy()
		.chars()
		.map(|character| {
			if character.is_ascii_alphanumeric() {
				character
			} else {
				'-'
			}
		})
		.collect::<String>();
	let projects = sandbox.home.join(".claude/projects").join(encoded);
	fs::create_dir_all(&projects).expect("projects");
	fs::write(projects.join("resume-id.jsonl"), "{}\n").expect("transcript");
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-x");
	assert_eq!(open[0].1, directory);
	assert_eq!(open[0].2, ["--resume", "resume-id"]);
}

#[test]
fn pick_opens_worktree_only_row_with_plain_claude() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main", "feature/orphan"]);
	let directory = fixture.worktree("feature/orphan");
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-orphan");
	assert_eq!(open[0].1, directory);
	assert_eq!(open[0].2.len(), 0);
}

#[test]
fn pick_adds_missing_bare_worktree_before_launching() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	write_progress(
		&sandbox,
		"dev",
		"feature-new",
		"goal: 3\nrepo: dev\nbranch: feature/new\nstatus: build\ntask: 0/2\nwait: agent\nupdated: 2026-12-10\nnext: start",
	);
	*sandbox.git.create_worktree.borrow_mut() = true;
	*sandbox.git.flake_nix.borrow_mut() = true;
	let directory = fixture.worktree("feature/new");
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&fixture.root));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let directory_text = directory.to_str().expect("utf8").to_owned();
	assert_eq!(
		sandbox.git.command_list(),
		[
			vec!["fetch", "--prune", "--quiet"],
			vec![
				"worktree",
				"add",
				"-b",
				"feature/new",
				&directory_text,
				"main"
			],
		]
	);
	assert_eq!(
		sandbox.direnv.call.borrow().as_slice(),
		std::slice::from_ref(&directory)
	);
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-new");
	assert_eq!(open[0].1, directory);
	let state_folder = state_root(&sandbox).join("repo/dev/branch/feature-new");
	assert_eq!(
		open[0].2,
		[format!("/resume-plan {}", state_folder.display())]
	);
}

#[test]
fn pick_add_failure_is_failure_and_launches_nothing() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	write_progress(
		&sandbox,
		"dev",
		"feature-new",
		"goal: 3\nrepo: dev\nbranch: feature/new\nstatus: build\ntask: 0/2\nwait: agent\nupdated: 2026-12-10\nnext: start",
	);
	sandbox
		.git
		.output
		.borrow_mut()
		.push_back(crate::test_support::FakeGit::failed("no remote"));
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&fixture.root));
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("cannot add worktree"));
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_default_branch_without_worktree_is_failure() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &[]);
	write_progress(
		&sandbox,
		"dev",
		"main-folder",
		"goal: 3\nrepo: dev\nbranch: main\nstatus: build\ntask: 0/2\nwait: agent\nupdated: 2026-12-10\nnext: start",
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&fixture.root));
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("no worktree for default branch main"));
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_desktop_failure_is_failure() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"plain":{"layout":"plain"}}"#);
	let directory = plain_repo(&sandbox);
	write_progress(
		&sandbox,
		"plain",
		"feature",
		"goal: none\nrepo: plain\nbranch: feature/plain\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: work",
	);
	*sandbox.desktop.operation_failure.borrow_mut() = Some(String::from("desktop down"));
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("cannot open plain/feature"));
	assert!(err(&captured).contains("desktop down"));
}

#[test]
fn action_labels_name_branch_and_cwd_with_activity_and_age() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		Some("dev/feature-x"),
	);
	let list = repo_list::load(&sandbox.config_path).expect("list");
	let entries: Vec<view::SessionEntry> =
		session::read_all(&session::directory(&sandbox.runtime_dir))
			.expect("sessions")
			.into_iter()
			.map(|(id, record)| view::SessionEntry { id, record })
			.collect();
	let root = view::roots(&list)[0];
	let board = view::Board::load(&list, root, &entries, &sandbox.git).expect("board");
	let label = view_command::action_label(&board.actions()[0], NOW_SECOND);
	assert!(label.contains("12345678"));
	assert!(label.contains("feature/x"));
	assert!(label.contains("dev/feature-x"));
	assert!(label.contains("2m"));
	let open_index = board
		.actions()
		.iter()
		.position(|action| matches!(action, view::Action::Open { .. }));
	assert!(open_index.is_none());
}

#[test]
fn root_argument_selects_its_board() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let (exit, captured) = ran(&sandbox, &["dev"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("dev/two"), "{text}");
	assert!(!text.contains("p/one"), "{text}");
	let (exit, captured) = ran(&sandbox, &["p"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("p/one"), "{text}");
	assert!(!text.contains("dev/two"), "{text}");
}

#[test]
fn missing_root_path_is_not_offered() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let gone_path = sandbox.dir.path().join("gone");
	let roots = root_entry("p", &p_path, None, true);
	write_roots(&sandbox, &roots, "{}");
	let (exit, captured) = ran(&sandbox, &["gone"], None, None);
	assert_eq!(exit, Exit::Usage);
	let text = err(&captured);
	assert!(text.contains("unknown root gone"), "{text}");
	assert!(
		text.contains("available roots: p; run dev-flow view <root>"),
		"{text}"
	);
	assert!(!gone_path.exists());
}

#[test]
fn cwd_root_wins_over_picker() {
	let sandbox = Sandbox::new();
	let (_p_path, dev_path, _p_state, _dev_state) = two_root_fixture(&sandbox, true);
	let inside = dev_path.join("nested");
	fs::create_dir_all(&inside).expect("inside");
	let (exit, captured, asked) = ran_with_answers(&sandbox, &[], Some(&inside), Vec::new());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("dev/two"), "{text}");
	assert!(!text.contains("p/one"), "{text}");
	assert_eq!(asked.plain_list(), Vec::<Vec<String>>::new());
}

#[test]
fn interactive_picker_picks_root() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let dev_path = root_dir(&sandbox, "dev");
	let gone_path = sandbox.dir.path().join("gone");
	let p_state = state_at(&sandbox, "p-state");
	let dev_state = state_at(&sandbox, "dev-state");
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
		"{},{},{}",
		root_entry("p", &p_path, Some(&p_state), true),
		root_entry("dev", &dev_path, Some(&dev_state), false),
		root_entry("gone", &gone_path, None, false)
	);
	write_roots(&sandbox, &roots, "{}");
	let (exit, captured, asked) =
		ran_with_answers(&sandbox, &[], None, vec![ScriptedAnswer::Pick(Some(1))]);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("dev/two"), "{text}");
	assert!(!text.contains("p/one"), "{text}");
	assert_eq!(
		asked.plain_list(),
		[vec![String::from("p"), String::from("dev")]]
	);

	let (exit, captured, asked) =
		ran_with_answers(&sandbox, &[], None, vec![ScriptedAnswer::Pick(None)]);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");
	assert_eq!(asked.plain_list().len(), 1);
}

#[test]
fn single_root_skips_picker() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let roots = root_entry("p", &p_path, None, false);
	write_roots(&sandbox, &roots, "{}");
	let (exit, captured, asked) = ran_with_answers(&sandbox, &[], None, Vec::new());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");
	assert_eq!(asked.plain_list(), Vec::<Vec<String>>::new());
}

#[test]
fn non_interactive_uses_default_root() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("p/one"), "{text}");
	assert!(!text.contains("dev/two"), "{text}");
}

#[test]
fn no_default_root_is_usage_error_naming_roots() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, false);
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Usage);
	assert!(
		err(&captured).contains("available roots: p, dev; run dev-flow view <root>"),
		"{}",
		err(&captured)
	);
}

#[test]
fn unknown_root_is_usage_error() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let (exit, captured) = ran(&sandbox, &["nope"], None, None);
	assert_eq!(exit, Exit::Usage);
	let text = err(&captured);
	assert!(text.contains("unknown root nope"), "{text}");
	assert!(
		text.contains("available roots: p, dev; run dev-flow view <root>"),
		"{text}"
	);
}

#[test]
fn waiting_session_of_another_root_is_hidden() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let dev_path = root_dir(&sandbox, "dev");
	let p_state = state_at(&sandbox, "p-state");
	let dev_state = state_at(&sandbox, "dev-state");
	let directory = dev_path.join("work");
	fs::create_dir_all(directory.join(".git")).expect("plain git");
	fs::write(directory.join(".git/HEAD"), "ref: refs/heads/feature/x\n").expect("head");
	write_progress_at(
		&dev_state,
		"work",
		"feature-x",
		"goal: none\nrepo: work\nbranch: feature/x\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: fix",
	);
	let roots = format!(
		"{},{}",
		root_entry("p", &p_path, Some(&p_state), true),
		root_entry("dev", &dev_path, Some(&dev_state), false)
	);
	write_roots(&sandbox, &roots, r#"{"work":{"layout":"plain"}}"#);
	write_session(
		&sandbox,
		"s-other",
		SessionStatus::Waiting,
		&directory,
		Some("work/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &["p"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");

	let (exit, captured) = ran(&sandbox, &["dev"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.starts_with("needs you 1\n"), "{text}");
	assert!(text.contains("work/feature-x"), "{text}");
	assert!(text.contains("session s-other waiting"), "{text}");
}

#[test]
fn footer_waiting_session_shows_on_every_board() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let elsewhere = sandbox.dir.path().join("elsewhere");
	fs::create_dir_all(&elsewhere).expect("elsewhere");
	write_session(
		&sandbox,
		"free-session",
		SessionStatus::Waiting,
		&elsewhere,
		None,
	);
	let expected = format!("waiting free-session {}", elsewhere.display());
	let (exit, captured) = ran(&sandbox, &["p"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(out(&captured).contains(&expected), "{}", out(&captured));
	let (exit, captured) = ran(&sandbox, &["dev"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(out(&captured).contains(&expected), "{}", out(&captured));
}
