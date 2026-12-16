use std::fs;
use std::path::Path;

use app::Exit;
use clap::Parser as _;
use clap::error::ErrorKind;
use ui::test_support::captured::Captured;

use crate::command::{Cli, Command, WorktreeCommand};
use crate::dispatch::reported;
use crate::test_support::{FakeGit, Fixture, Sandbox};
use crate::worktree_command;

const BARE: &str = r#"{"layout":"bare"}"#;

fn parsed(argument: &[&str]) -> WorktreeCommand {
	let full: Vec<&str> = ["dev-flow", "worktree"]
		.iter()
		.chain(argument.iter())
		.copied()
		.collect();
	match Cli::try_parse_from(full).expect("parse").command {
		Command::Worktree(command) => command,
		other => panic!("not a worktree command: {other:?}"),
	}
}

fn ran(sandbox: &Sandbox, argument: &[&str], cwd: &Path, captured: &mut Captured) -> Exit {
	let command = parsed(argument);
	let mut session = sandbox.session(&mut captured.stdio, Some(cwd));
	reported(worktree_command::run(&command, &mut session), &mut session)
}

fn set_input(sandbox: &Sandbox, text: &str) {
	*sandbox.input.borrow_mut() = text.to_owned();
}

fn out(captured: &Captured) -> String {
	captured.out.text().expect("out")
}

fn err(captured: &Captured) -> String {
	captured.err.text().expect("err")
}

fn dev(sandbox: &Sandbox) -> Fixture {
	sandbox.list("dev", BARE);
	sandbox.bare("dev", &["main", "feature/x"])
}

fn create_json(name: &str, cwd: &Path) -> String {
	format!(
		r#"{{"session_id":"s","cwd":"{}","hook_event_name":"WorktreeCreate","name":"{name}"}}"#,
		cwd.display()
	)
}

fn remove_json(path: &Path) -> String {
	format!(
		r#"{{"cwd":"{}","hook_event_name":"WorktreeRemove","worktree_path":"{}"}}"#,
		path.parent().expect("parent").display(),
		path.display()
	)
}

#[test]
fn add_hook_starts_from_the_cwd_branch() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("feature/x");
	set_input(&sandbox, &create_json("feature/auth", &cwd));
	let directory = fixture.worktree("feature/auth");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "--hook"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(
		sandbox.git.command_list(),
		[
			vec!["fetch", "--prune", "--quiet"],
			vec![
				"worktree",
				"add",
				"-b",
				"feature/auth",
				directory.to_str().expect("utf8"),
				"feature/x",
			],
		]
	);
}

#[test]
fn add_hook_outside_a_worktree_starts_from_the_default_branch() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	set_input(&sandbox, &create_json("feature/auth", &fixture.root));
	let directory = fixture.worktree("feature/auth");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "--hook"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(
		sandbox.git.command_list()[1],
		vec![
			"worktree",
			"add",
			"-b",
			"feature/auth",
			directory.to_str().expect("utf8"),
			"main",
		]
	);
}

#[test]
fn add_hook_existing_branch_at_path_returns_it_as_is() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare","seed":["target"]}"#);
	let fixture = sandbox.bare("dev", &["main", "feature/x"]);
	let cwd = fixture.worktree("main");
	let directory = fixture.worktree("feature/x");
	set_input(&sandbox, &create_json("feature/x", &cwd));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
	assert_eq!(
		*sandbox.seed_spawner.call.borrow(),
		[] as [(std::path::PathBuf, std::path::PathBuf); 0]
	);
	assert_eq!(*sandbox.direnv.call.borrow(), [] as [std::path::PathBuf; 0]);
}

#[test]
fn add_hook_seeds_in_the_foreground() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare","seed":["target"]}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	let source = fixture.worktree("main");
	fs::create_dir_all(source.join("target")).expect("target");
	fs::write(source.join("target/app"), "built").expect("app");
	*sandbox.git.create_worktree.borrow_mut() = true;
	sandbox.git.output.borrow_mut().extend([
		FakeGit::passed(""),
		FakeGit::passed(""),
		FakeGit::passed("target/\0"),
	]);
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &create_json("feature/auth", &cwd));
	let directory = fixture.worktree("feature/auth");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(
		fs::read_to_string(directory.join("target/app")).expect("seeded"),
		"built"
	);
	assert_eq!(
		*sandbox.seed_spawner.call.borrow(),
		[] as [(std::path::PathBuf, std::path::PathBuf); 0]
	);
}

#[test]
fn add_hook_refuses_an_occupied_directory() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.root.join("feature-auth");
	fs::create_dir_all(&directory).expect("taken");
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &create_json("feature/auth", &cwd));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains(directory.to_str().expect("utf8")));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn add_hook_refuses_a_plain_repo() {
	let sandbox = Sandbox::new();
	sandbox.list("notes", r#"{"layout":"plain"}"#);
	let directory = sandbox.root.join("notes");
	fs::create_dir_all(&directory).expect("repo");
	set_input(
		&sandbox,
		&format!(r#"{{"name":"feature/x","cwd":"{}"}}"#, directory.display()),
	);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("notes is a plain checkout"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn add_hook_refuses_a_missing_repo_entry() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let directory = sandbox.root.join("absent");
	fs::create_dir_all(&directory).expect("repo dir");
	set_input(
		&sandbox,
		&format!(r#"{{"name":"feature/x","cwd":"{}"}}"#, directory.display()),
	);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("devFlow.repo.absent"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn add_hook_refuses_a_disabled_repo_with_its_route() {
	let sandbox = Sandbox::new();
	sandbox.list(
		"dev",
		r#"{"layout":"bare","hook":false,"hook_route":"other-tool worktree add"}"#,
	);
	let fixture = sandbox.bare("dev", &["main"]);
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &create_json("feature/auth", &cwd));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("dev disables session hooks"));
	assert!(err(&captured).contains("other-tool worktree add"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn delete_hook_refuses_a_dirty_worktree_without_removal() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("feature/x");
	sandbox
		.git
		.output
		.borrow_mut()
		.extend([FakeGit::passed(" M src/main.rs\n"), FakeGit::passed("0\n")]);
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("uncommitted changes"));
	assert_eq!(sandbox.git.command_list().len(), 2);
	assert!(
		sandbox
			.git
			.command_list()
			.iter()
			.all(|call| call[0] != "worktree")
	);
}

#[test]
fn delete_hook_refuses_unpushed_commits_without_removal() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("feature/x");
	sandbox
		.git
		.output
		.borrow_mut()
		.extend([FakeGit::passed(""), FakeGit::passed("2\n")]);
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("not on origin"));
	assert_eq!(sandbox.git.command_list().len(), 2);
	assert!(
		sandbox
			.git
			.command_list()
			.iter()
			.all(|call| call[0] != "worktree")
	);
}

#[test]
fn delete_hook_removes_a_clean_worktree() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("feature/x");
	sandbox.git.output.borrow_mut().extend([
		FakeGit::passed(""),
		FakeGit::passed("0\n"),
		FakeGit::passed(""),
		FakeGit::passed(""),
	]);
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");
	assert_eq!(
		sandbox.git.command_list(),
		[
			vec!["status", "--porcelain"],
			vec![
				"rev-list",
				"--count",
				"feature/x",
				"^main",
				"^origin/feature/x",
			],
			vec![
				"worktree",
				"remove",
				"--force",
				directory.to_str().expect("utf8"),
			],
			vec!["branch", "--delete", "--force", "feature/x"],
		]
	);
}

#[test]
fn delete_hook_refuses_the_default_branch() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("main");
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("main is the default branch"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn delete_hook_refuses_a_plain_repo() {
	let sandbox = Sandbox::new();
	sandbox.list("notes", r#"{"layout":"plain"}"#);
	let directory = sandbox.root.join("notes").join("feature-x");
	fs::create_dir_all(&directory).expect("repo dir");
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("notes is a plain checkout"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn delete_hook_refuses_a_missing_repo_entry() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let directory = sandbox.root.join("absent").join("feature-x");
	fs::create_dir_all(&directory).expect("repo dir");
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("devFlow.repo.absent"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn delete_hook_refuses_a_disabled_repo_with_its_route() {
	let sandbox = Sandbox::new();
	sandbox.list(
		"dev",
		r#"{"layout":"bare","hook":false,"hook_route":"other-tool worktree add"}"#,
	);
	let fixture = sandbox.bare("dev", &["main", "feature/x"]);
	let directory = fixture.worktree("feature/x");
	set_input(&sandbox, &remove_json(&directory));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["delete", "--hook"], &directory, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("dev disables session hooks"));
	assert!(err(&captured).contains("other-tool worktree add"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

fn guard_json(command: &str, cwd: Option<&Path>) -> String {
	let cwd_field = cwd.map_or_else(String::new, |cwd| format!(r#""cwd":"{}","#, cwd.display()));
	format!(
		r#"{{"session_id":"s",{cwd_field}"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{{"command":"{command}"}}}}"#
	)
}

fn guard_denied(captured: &Captured, route: &str) {
	let value: serde_json::Value = serde_json::from_str(&out(captured)).expect("valid json");
	let output = &value["hookSpecificOutput"];
	assert_eq!(output["hookEventName"], "PreToolUse");
	assert_eq!(output["permissionDecision"], "deny");
	let reason = output["permissionDecisionReason"]
		.as_str()
		.expect("reason string");
	assert_ne!(reason, "");
	assert!(reason.contains(route), "reason {reason} names {route}");
}

#[test]
fn guard_denies_git_worktree_add_and_remove() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("main");
	for (command, route) in [
		("git worktree add feature/x", "dev-flow worktree add"),
		(
			"git worktree remove /home/alex/p/dev/x",
			"dev-flow worktree delete",
		),
	] {
		set_input(&sandbox, &guard_json(command, Some(&cwd)));
		let mut captured = ui::test_support::captured::captured(None);
		let exit = ran(&sandbox, &["guard"], &cwd, &mut captured);
		assert_eq!(exit, Exit::Ok, "{}", err(&captured));
		guard_denied(&captured, route);
	}
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn guard_denies_chained_forms() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("main");
	for (command, route) in [
		(
			"cd repo && git worktree add feature/x",
			"dev-flow worktree add",
		),
		("echo hi; git worktree remove x", "dev-flow worktree delete"),
	] {
		set_input(&sandbox, &guard_json(command, Some(&cwd)));
		let mut captured = ui::test_support::captured::captured(None);
		let exit = ran(&sandbox, &["guard"], &cwd, &mut captured);
		assert_eq!(exit, Exit::Ok, "{}", err(&captured));
		guard_denied(&captured, route);
	}
}

#[test]
fn guard_allows_git_worktree_list_and_unrelated_commands() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("main");
	for command in ["git worktree list", "cargo test", "git status"] {
		set_input(&sandbox, &guard_json(command, Some(&cwd)));
		let mut captured = ui::test_support::captured::captured(None);
		let exit = ran(&sandbox, &["guard"], &cwd, &mut captured);
		assert_eq!(exit, Exit::Ok, "{}", err(&captured));
		assert_eq!(out(&captured), "");
		assert_eq!(err(&captured), "");
	}
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn guard_denies_with_the_disabled_repo_route() {
	let sandbox = Sandbox::new();
	sandbox.list(
		"dev",
		r#"{"layout":"bare","hook":false,"hook_route":"other-tool worktree add"}"#,
	);
	let fixture = sandbox.bare("dev", &["main"]);
	let cwd = fixture.worktree("main");
	set_input(
		&sandbox,
		&guard_json("git worktree add feature/x", Some(&cwd)),
	);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["guard"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	guard_denied(&captured, "other-tool worktree add");
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn guard_denies_with_the_default_route_without_a_cwd() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &guard_json("git worktree add feature/x", None));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["guard"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	guard_denied(&captured, "dev-flow worktree add");
}

#[test]
fn hook_flag_conflicts_with_explicit_arguments() {
	let error = Cli::try_parse_from([
		"dev-flow",
		"worktree",
		"delete",
		"feature/x",
		"--force",
		"--hook",
	])
	.expect_err("force conflicts");
	assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
	let error = Cli::try_parse_from(["dev-flow", "worktree", "add", "feature/x", "--hook"])
		.expect_err("branch conflicts");
	assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
}

#[test]
fn add_hook_renames_planless_activity_and_prints_path_only() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &create_json("feature/auth", &cwd));
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-121212"));
	let directory = fixture.worktree("feature/auth");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(err(&captured), "");
	assert_eq!(
		*sandbox.desktop.rename_call.borrow(),
		[(
			String::from("branch-121212"),
			String::from("dev/feature-auth")
		)]
	);
}

#[test]
fn add_hook_existing_branch_renames_before_returning_path() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &create_json("feature/x", &cwd));
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-343434"));
	let directory = fixture.worktree("feature/x");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(err(&captured), "");
	assert_eq!(
		*sandbox.desktop.rename_call.borrow(),
		[(String::from("branch-343434"), String::from("dev/feature-x"))]
	);
}

#[test]
fn add_hook_rename_failure_warns_on_stderr_but_prints_path() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let cwd = fixture.worktree("main");
	set_input(&sandbox, &create_json("feature/auth", &cwd));
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-121212"));
	*sandbox.desktop.rename_failure.borrow_mut() = true;
	let directory = fixture.worktree("feature/auth");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "--hook"], &cwd, &mut captured);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert!(err(&captured).contains("cannot rename activity branch-121212"));
}
