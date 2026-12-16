use std::fs;
use std::path::{Path, PathBuf};

use app::Exit;
use clap::Parser as _;
use ui::test_support::captured::Captured;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};

use crate::command::WorktreeCommand;
use crate::command::{Cli, Command};
use crate::dispatch::reported;
use crate::test_support::{Fixture, NOW_SECOND, Sandbox};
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

fn prompted(answer: ScriptedAnswer) -> Captured {
	let mut captured = ui::test_support::captured::captured(Some((10, 40)));
	captured.stdio = captured
		.stdio
		.with_prompter(Box::new(ScriptedPrompter::new(vec![answer])));
	captured
}

fn out(captured: &Captured) -> String {
	captured.out.text().expect("out")
}

fn err(captured: &Captured) -> String {
	captured.err.text().expect("err")
}

fn cwd_file(sandbox: &Sandbox) -> PathBuf {
	sandbox.dir.path().join("cwd")
}

fn dev(sandbox: &Sandbox) -> Fixture {
	sandbox.list("dev", BARE);
	sandbox.bare("dev", &["main", "feature/x"])
}

#[test]
fn path_prints_the_worktree_directory() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("feature/x");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["path", "feature/x"], &directory, &mut captured);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(err(&captured), "");
}

#[test]
fn path_on_an_unknown_branch_is_usage() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["path", "feature/y"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("no worktree for branch feature/y"));
}

#[test]
fn path_on_a_plain_repo_is_usage() {
	let sandbox = Sandbox::new();
	sandbox.list("notes", r#"{"layout":"plain"}"#);
	let directory = sandbox.root.join("notes");
	fs::create_dir_all(&directory).expect("repo dir");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["path", "main", "--repo", "notes"],
		&sandbox.root,
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("notes is a plain checkout"));
}

#[test]
fn a_missing_repo_list_is_usage() {
	let sandbox = Sandbox::new();
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["path", "main", "--repo", "dev"],
		&sandbox.root,
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("no repo list at"));
}

#[test]
fn a_missing_repo_entry_names_its_option() {
	let sandbox = Sandbox::new();
	let _fixture = dev(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["path", "main", "--repo", "absent"],
		&sandbox.root,
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("devFlow.repo.absent"));
}

#[test]
fn jump_writes_the_directory_to_the_cwd_file() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let file = cwd_file(&sandbox);
	let directory = fixture.worktree("feature/x");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&[
			"jump",
			"feature/x",
			"--cwd-file",
			file.to_str().expect("utf8"),
		],
		&directory,
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		fs::read_to_string(&file).expect("cwd file"),
		directory.display().to_string()
	);
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
}

#[test]
fn jump_picks_a_branch_and_writes_it() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let file = cwd_file(&sandbox);
	let directory = fixture.worktree("feature/x");
	let mut captured = prompted(ScriptedAnswer::Pick(Some(0)));
	let exit = ran(
		&sandbox,
		&["jump", "--cwd-file", file.to_str().expect("utf8")],
		&directory,
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		fs::read_to_string(&file).expect("cwd file"),
		directory.display().to_string()
	);
}

#[test]
fn a_cancelled_jump_leaves_an_empty_cwd_file() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let file = cwd_file(&sandbox);
	fs::write(&file, "/stale").expect("stale cwd file");
	let mut captured = prompted(ScriptedAnswer::Pick(None));
	let exit = ran(
		&sandbox,
		&["jump", "--cwd-file", file.to_str().expect("utf8")],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(fs::read_to_string(&file).expect("cwd file"), "");
}

#[test]
fn jump_without_a_terminal_is_usage() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["jump"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("pass the branch"));
}

#[test]
fn add_creates_the_worktree_and_prints_it() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	let directory = fixture.worktree("feature/new");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	let expected = vec![
		vec!["fetch", "--prune", "--quiet"],
		vec![
			"worktree",
			"add",
			"-b",
			"feature/new",
			directory.to_str().expect("utf8"),
			"main",
		],
	];
	assert_eq!(sandbox.git.command_list(), expected);
	assert_eq!(*sandbox.direnv.call.borrow(), [] as [PathBuf; 0]);
}

#[test]
fn add_runs_direnv_allow_when_the_worktree_has_a_flake() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	*sandbox.git.create_worktree.borrow_mut() = true;
	*sandbox.git.flake_nix.borrow_mut() = true;
	sandbox.git.output.borrow_mut().extend([
		crate::test_support::FakeGit::passed(""),
		crate::test_support::FakeGit::passed(""),
	]);
	let directory = fixture.worktree("feature/new");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(*sandbox.direnv.call.borrow(), [directory]);
}

#[test]
fn add_fails_when_direnv_allow_fails() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	*sandbox.git.create_worktree.borrow_mut() = true;
	*sandbox.git.flake_nix.borrow_mut() = true;
	*sandbox.direnv.fail.borrow_mut() = true;
	sandbox.git.output.borrow_mut().extend([
		crate::test_support::FakeGit::passed(""),
		crate::test_support::FakeGit::passed(""),
	]);
	let directory = fixture.worktree("feature/new");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("direnv allow"));
	assert_eq!(*sandbox.direnv.call.borrow(), [directory]);
}

#[test]
fn add_records_the_worktree_in_the_cwd_file() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	let file = cwd_file(&sandbox);
	let directory = fixture.worktree("feature/new");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&[
			"add",
			"feature/new",
			"--cwd-file",
			file.to_str().expect("utf8"),
		],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		fs::read_to_string(&file).expect("cwd file"),
		directory.display().to_string()
	);
}

#[test]
fn add_of_an_existing_branch_touches_no_git() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("feature/x");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/x"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn add_over_another_branch_directory_fails() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.root.join("feature-new");
	fs::create_dir_all(&directory).expect("taken dir");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains(directory.to_str().expect("utf8")));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_failed_add_names_the_git_step() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let mut sandbox = sandbox;
	sandbox.git =
		crate::test_support::FakeGit::answering(vec![crate::test_support::FakeGit::failed(
			"no remote",
		)]);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("git fetch failed: no remote"));
}

#[test]
fn delete_inside_the_worktree_moves_to_the_repo_root() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let file = cwd_file(&sandbox);
	let directory = fixture.worktree("feature/x");
	sandbox.git.output.borrow_mut().extend([
		crate::test_support::FakeGit::passed(""),
		crate::test_support::FakeGit::passed("0\n"),
	]);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&[
			"delete",
			"feature/x",
			"--cwd-file",
			file.to_str().expect("utf8"),
		],
		&directory,
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		fs::read_to_string(&file).expect("cwd file"),
		fixture.root.display().to_string()
	);
	let expected = vec![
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
	];
	assert_eq!(sandbox.git.command_list(), expected);
}

#[test]
fn delete_refuses_the_default_branch() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["delete", "main"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("main is the default branch"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn delete_refuses_a_dirty_worktree_without_force() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	sandbox
		.git
		.output
		.borrow_mut()
		.push_back(crate::test_support::FakeGit::passed(" M src/main.rs\n"));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["delete", "feature/x"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("uncommitted changes"));
	assert_eq!(sandbox.git.command_list().len(), 2);
}

#[test]
fn link_places_the_declared_files() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let link_dir = sandbox.link_dir("dev");
	fs::create_dir_all(&link_dir).expect("link dir");
	fs::write(link_dir.join("CLAUDE.md"), "rules").expect("declared file");
	let directory = fixture.worktree("main");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["link"], &directory, &mut captured);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), "CLAUDE.md linked\n");
	assert_eq!(
		fs::read_link(directory.join("CLAUDE.md")).expect("link"),
		link_dir.join("CLAUDE.md")
	);
}

#[test]
fn link_reports_an_unreadable_record_and_still_places_the_links() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let link_dir = sandbox.link_dir("dev");
	fs::create_dir_all(&link_dir).expect("link dir");
	fs::write(link_dir.join("CLAUDE.md"), "rules").expect("declared file");
	let directory = fixture.worktree("main");
	let record = worktree::record_path(&directory).expect("record path");
	fs::create_dir(&record).expect("dir in place of record");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["link"], &directory, &mut captured);
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("cannot read the link record"));
	assert_eq!(out(&captured), "CLAUDE.md linked\n");
	assert_eq!(
		fs::read_link(directory.join("CLAUDE.md")).expect("link"),
		link_dir.join("CLAUDE.md")
	);
}

#[test]
fn link_outside_a_worktree_is_usage() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["link"], &fixture.root, &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(err(&captured).contains("pass --all"));
}

#[test]
fn add_picks_a_recent_remote_branch_after_fetching() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	let remote = fixture.root.join(".bare/refs/remotes/origin/feature/new");
	fs::create_dir_all(remote.parent().expect("parent")).expect("remote dir");
	fs::write(remote, "0123456789abcdef0123456789abcdef01234567\n").expect("ref");
	let recent = NOW_SECOND - 10;
	let old = NOW_SECOND - worktree::RECENT_SECOND - 10;
	let listing =
		format!("{recent} origin/feature/new\n{old} origin/stale\n{recent} origin/main\n");
	sandbox.git.output.borrow_mut().extend([
		crate::test_support::FakeGit::passed(""),
		crate::test_support::FakeGit::passed(&listing),
		crate::test_support::FakeGit::passed(""),
		crate::test_support::FakeGit::passed(""),
	]);
	let directory = fixture.worktree("feature/new");
	let mut captured = prompted(ScriptedAnswer::Pick(Some(0)));
	let exit = ran(&sandbox, &["add"], &fixture.worktree("main"), &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	let directory_text = directory.to_str().expect("utf8");
	assert_eq!(
		sandbox.git.command_list(),
		[
			vec!["fetch", "--prune", "--quiet"],
			vec![
				"for-each-ref",
				"--sort=-committerdate",
				"--format=%(committerdate:unix) %(refname:short)",
				"refs/remotes/origin",
			],
			vec![
				"worktree",
				"add",
				"-B",
				"feature/new",
				directory_text,
				"origin/feature/new",
			],
			vec![
				"branch",
				"--set-upstream-to=origin/feature/new",
				"feature/new",
			],
		]
	);
}

#[test]
fn add_backgrounds_the_seed() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare","seed":["target"]}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	let source = fixture.worktree("main");
	fs::create_dir_all(source.join("target")).expect("target");
	fs::write(source.join("target/app"), "built").expect("app");
	*sandbox.git.create_worktree.borrow_mut() = true;
	sandbox.git.output.borrow_mut().extend([
		crate::test_support::FakeGit::passed(""),
		crate::test_support::FakeGit::passed(""),
	]);
	let directory = fixture.worktree("feature/new");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", "feature/new"], &source, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(
		*sandbox.seed_spawner.call.borrow(),
		[(source.clone(), directory.clone())]
	);
	assert!(!directory.join("target/app").exists());
}

#[test]
fn jump_without_a_cwd_file_prints_the_directory() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let directory = fixture.worktree("feature/x");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["jump", "feature/x"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
}

#[test]
fn path_jump_and_link_work_without_a_repo_entry() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("secret", &["main", "feature/x"]);
	let feature = fixture.worktree("feature/x");
	let main = fixture.worktree("main");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["path", "feature/x"], &main, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", feature.display()));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["jump", "feature/x"], &main, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), format!("{}\n", feature.display()));
	let link_dir = sandbox.link_dir("secret");
	fs::create_dir_all(&link_dir).expect("link dir");
	fs::write(link_dir.join("CLAUDE.md"), "rules").expect("declared");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["link"], &main, &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(
		fs::read_link(main.join("CLAUDE.md")).expect("link"),
		link_dir.join("CLAUDE.md")
	);
}

#[test]
fn seed_copies_the_declared_entries() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare","seed":["target"]}"#);
	let fixture = sandbox.bare("dev", &["main", "feature/x"]);
	let source = fixture.worktree("main");
	let destination = fixture.worktree("feature/x");
	fs::create_dir_all(source.join("target")).expect("target");
	fs::write(source.join("target/build.bin"), "built").expect("built");
	fs::create_dir_all(source.join("other")).expect("other");
	sandbox
		.git
		.output
		.borrow_mut()
		.push_back(crate::test_support::FakeGit::passed("target/\0other/\0"));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&[
			"seed",
			source.to_str().expect("utf8"),
			destination.to_str().expect("utf8"),
		],
		&source,
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		fs::read_to_string(destination.join("target/build.bin")).expect("seeded"),
		"built"
	);
	assert!(!destination.join("other").exists());
	assert_eq!(
		sandbox.git.command_list()[0],
		[
			"ls-files",
			"--others",
			"--ignored",
			"--exclude-standard",
			"--directory",
			"-z"
		]
	);
}

#[test]
fn add_renames_a_planless_activity() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-123456"));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(
		*sandbox.desktop.rename_call.borrow(),
		[(
			String::from("branch-123456"),
			String::from("dev/feature-new")
		)]
	);
	assert_eq!(*sandbox.desktop.current_call.borrow(), 1);
	assert_eq!(err(&captured), "");
}

#[test]
fn add_leaves_non_planless_activity_alone() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("dev/other"));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(sandbox.desktop.rename_call.borrow().is_empty());
}

#[test]
fn add_rename_failure_warns_but_still_succeeds() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-123456"));
	*sandbox.desktop.rename_failure.borrow_mut() = true;
	let directory = fixture.worktree("feature/new");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), format!("{}\n", directory.display()));
	assert!(err(&captured).contains("cannot rename activity branch-123456"));
	assert!(err(&captured).contains("rename failed"));
}

#[test]
fn add_activity_query_failure_is_non_fatal() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main"]);
	*sandbox.desktop.current_failure.borrow_mut() = true;
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert!(err(&captured).contains("cannot read the current activity"));
	assert!(sandbox.desktop.rename_call.borrow().is_empty());
}

#[test]
fn add_git_failure_does_not_query_or_rename_activity() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	let mut sandbox = sandbox;
	sandbox.git =
		crate::test_support::FakeGit::answering(vec![crate::test_support::FakeGit::failed(
			"no remote",
		)]);
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-123456"));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/new"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Unavailable);
	assert_eq!(*sandbox.desktop.current_call.borrow(), 0);
	assert!(sandbox.desktop.rename_call.borrow().is_empty());
}

#[test]
fn add_of_existing_branch_renames_planless_activity() {
	let sandbox = Sandbox::new();
	let fixture = dev(&sandbox);
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("branch-654321"));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "feature/x"],
		&fixture.worktree("main"),
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(
		*sandbox.desktop.rename_call.borrow(),
		[(String::from("branch-654321"), String::from("dev/feature-x"))]
	);
}
