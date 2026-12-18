use std::fs;
use std::path::Path;

use app::Exit;
use clap::Parser as _;
use ui::test_support::captured::Captured;

use crate::command::{Cli, Command};
use crate::dispatch::reported;
use crate::repo_command::{self, RepoCommand};
use crate::test_support::{RealGit, Sandbox, real_git};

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
	let mut session = sandbox.session_with(&RealGit, &mut captured.stdio, Some(&sandbox.root));
	reported(repo_command::run(&command, &mut session), &mut session)
}

fn source_url(dir: &Path) -> String {
	let source = dir.join("source.git");
	assert!(real_git(dir, &["init", "--bare", source.to_str().expect("utf8")]).passed);
	let work = dir.join("work");
	assert!(real_git(dir, &["init", work.to_str().expect("utf8")]).passed);
	fs::write(work.join("file.txt"), "hello").expect("file");
	assert!(real_git(&work, &["add", "file.txt"]).passed);
	assert!(real_git(&work, &["commit", "-m", "initial"]).passed);
	let url = format!("file://{}", source.display());
	assert!(real_git(&work, &["remote", "add", "origin", &url]).passed);
	assert!(real_git(&work, &["push", "origin", "main"]).passed);
	url
}

#[test]
fn add_clones_bare_and_names_the_main_worktree() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let url = source_url(sandbox.dir.path());
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", &url], &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	let directory = sandbox.root.join("source");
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
			.contains("devFlow.repo.source")
	);
	let git_file = fs::read_to_string(directory.join(".git")).expect("git file");
	assert_eq!(git_file, "gitdir: ./.bare\n");
	let bare = directory.join(".bare");
	let refspec = real_git(&bare, &["config", "--get", "remote.origin.fetch"]);
	assert_eq!(refspec.stdout.trim(), "+refs/heads/*:refs/remotes/origin/*");
	let listed = real_git(&bare, &["worktree", "list", "--porcelain"]).stdout;
	assert!(
		listed.contains(&format!("worktree {}", main_dir.display())),
		"{listed}"
	);
	assert!(listed.contains("branch refs/heads/main"), "{listed}");
	assert_eq!(
		fs::read_to_string(main_dir.join("file.txt")).expect("checkout"),
		"hello"
	);
}

#[test]
fn add_takes_the_name_and_root_from_the_arguments() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let url = source_url(sandbox.dir.path());
	let other_root = sandbox.dir.path().join("other");
	fs::create_dir_all(&other_root).expect("other root");
	let target = other_root.join("mine");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&[
			"add",
			&url,
			"mine",
			"--root",
			other_root.to_str().expect("utf8"),
		],
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	assert!(target.join(".git").is_file());
	assert_eq!(
		captured.out.text().expect("out"),
		format!("{}\n", target.join("main").display())
	);
}

#[test]
fn a_sha256_repo_is_refused_with_nothing_left() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let source = sandbox.dir.path().join("sha256.git");
	let init = real_git(
		sandbox.dir.path(),
		&[
			"init",
			"--bare",
			"--object-format=sha256",
			source.to_str().expect("utf8"),
		],
	);
	assert!(init.passed, "{}", init.stderr);
	let url = format!("file://{}", source.display());
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", &url], &mut captured);
	assert_eq!(exit, Exit::Unavailable);
	assert!(captured.err.text().expect("err").contains("sha256"));
	assert!(!sandbox.root.join("sha256").exists());
	assert_eq!(fs::read_dir(&sandbox.root).expect("root").count(), 0);
}

#[test]
fn add_of_an_existing_checkout_is_a_failure() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let directory = sandbox.root.join("source");
	let bare = directory.join(".bare");
	fs::create_dir_all(&bare).expect("bare dir");
	fs::write(bare.join("marker"), "kept").expect("marker");
	let url = source_url(sandbox.dir.path());
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", &url], &mut captured);
	assert_eq!(exit, Exit::Unavailable);
	assert!(captured.err.text().expect("err").contains("already exists"));
	assert_eq!(
		fs::read_to_string(bare.join("marker")).expect("marker"),
		"kept"
	);
	assert!(!directory.join(".git").exists());
}

#[test]
fn a_failed_clone_removes_the_created_directory() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "file:///nonexistent/repo.git"],
		&mut captured,
	);
	assert_eq!(exit, Exit::Unavailable);
	assert!(!sandbox.root.join("repo").exists());
}

#[test]
fn add_without_one_root_is_usage() {
	let sandbox = Sandbox::new();
	sandbox.write_list(&format!(
		r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":null}},{{"name":"other","path":"{}","state_root":null}}],"repo":{{}}}}"#,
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
fn a_url_without_a_name_needs_one() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &["add", ""], &mut captured);
	assert_eq!(exit, Exit::Usage);
	assert!(captured.err.text().expect("err").contains("pass NAME"));
}

#[test]
fn an_empty_name_is_usage() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&["add", "https://example.com/x/dev-flow.git", ""],
		&mut captured,
	);
	assert_eq!(exit, Exit::Usage);
	assert!(
		captured
			.err
			.text()
			.expect("err")
			.contains("cannot be empty")
	);
}
