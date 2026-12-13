use std::fs;

use app::Exit;
use clap::Parser as _;
use ui::test_support::captured::Captured;

use crate::command::{Cli, Command};
use crate::dispatch::reported;
use crate::repo_command::{self, RepoCommand};
use crate::test_support::{FakeGit, Sandbox};

fn parsed(argument: &[&str]) -> RepoCommand {
	let full: Vec<&str> = ["dev-flow", "repo"]
		.iter()
		.chain(argument.iter())
		.copied()
		.collect();
	match Cli::try_parse_from(full).expect("parse").command {
		Command::Repo(command) => command,
		other => panic!("not a repo command: {other:?}"),
	}
}

fn ran(sandbox: &Sandbox, argument: &[&str], captured: &mut Captured) -> Exit {
	let command = parsed(argument);
	let mut session = sandbox.session(&mut captured.stdio, Some(&sandbox.root));
	reported(repo_command::run(&command, &mut session), &mut session)
}

fn answering(sandbox: &Sandbox) {
	sandbox.git.output.borrow_mut().extend([
		FakeGit::passed(""),
		FakeGit::passed("sha1\n"),
		FakeGit::passed(""),
		FakeGit::passed(""),
	]);
}

fn repo_dir(sandbox: &Sandbox, name: &str) -> std::path::PathBuf {
	let directory = sandbox.root.join(name);
	fs::create_dir_all(&directory).expect("repo dir");
	directory
}

#[test]
fn add_clones_bare_and_names_the_main_worktree() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let directory = repo_dir(&sandbox, "notes-flow");
	answering(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "https://example.com/x/notes-flow.git"],
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	let main_dir = directory.join("main");
	assert_eq!(
		captured.out.text().expect("out"),
		format!("{}\n", main_dir.display())
	);
	assert!(
		captured
			.err
			.text()
			.expect("err")
			.contains("devFlow.repo.notes-flow")
	);
	let git_file = fs::read_to_string(directory.join(".git")).expect("git file");
	assert_eq!(git_file, "gitdir: ./.bare\n");
	assert_eq!(
		sandbox.git.command_list()[0],
		[
			"clone",
			"--bare",
			"https://example.com/x/notes-flow.git",
			directory.join(".bare").to_str().expect("utf8")
		]
	);
}

#[test]
fn add_takes_the_name_and_root_from_the_arguments() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let other_root = sandbox.dir.path().join("other");
	fs::create_dir_all(&other_root).expect("other root");
	let target = other_root.join("mine");
	fs::create_dir_all(&target).expect("repo dir");
	answering(&sandbox);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&[
			"add",
			"https://example.com/x/whatever.git",
			"mine",
			"--root",
			other_root.to_str().expect("utf8"),
		],
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok);
	assert!(target.join(".git").is_file());
	assert_eq!(
		captured.out.text().expect("out"),
		format!("{}\n", target.join("main").display())
	);
}

#[test]
fn add_without_one_root_is_usage() {
	let sandbox = Sandbox::new();
	sandbox.write_list(&format!(
		r#"{{"version":1,"root":[{{"path":"{}","state_root":null}},{{"path":"{}","state_root":null}}],"repo":{{}}}}"#,
		sandbox.root.display(),
		sandbox.dir.path().join("second").display()
	));
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "https://example.com/x/dev-flow.git"],
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(captured.err.text().expect("err").contains("pass --root"));
}

#[test]
fn add_of_an_existing_checkout_is_a_failure() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let directory = repo_dir(&sandbox, "dev-flow");
	fs::create_dir_all(directory.join(".bare")).expect("bare dir");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "https://example.com/x/dev-flow.git"],
		&mut captured,
	);
	assert_eq!(exit, Exit::Unavailable);
	assert!(captured.err.text().expect("err").contains("already exists"));
	assert_eq!(sandbox.git.command_list(), [] as [Vec<String>; 0]);
}

#[test]
fn a_url_without_a_name_needs_one() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", ""], &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(captured.err.text().expect("err").contains("pass NAME"));
}
