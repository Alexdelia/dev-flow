use std::fs;
use std::path::{Path, PathBuf};

use app::Exit;
use clap::Parser as _;
use ui::test_support::captured::Captured;

use crate::command::{Cli, Command, CommitArgs};
use crate::commit_command;
use crate::dispatch::reported;
use crate::test_support::{RealGit, Sandbox, real_git};

const SESSION: &str = "c0ffee";
const TRAILER: &str = "Assisted-by: claude-code:claude-opus-5-5@high <noreply@anthropic.com>";

fn parsed(argument: &[&str]) -> CommitArgs {
	let full: Vec<&str> = ["dev-flow", "commit"]
		.iter()
		.chain(argument.iter())
		.copied()
		.collect();
	match Cli::try_parse_from(full).expect("parse").command {
		Command::Commit(args) => args,
		other => panic!("not a commit command: {other:?}"),
	}
}

fn ran(sandbox: &Sandbox, cwd: &Path, argument: &[&str], captured: &mut Captured) -> Exit {
	let args = parsed(argument);
	let mut session = sandbox.session_with(&RealGit, &mut captured.stdio, Some(cwd));
	reported(commit_command::run(&args, &session), &mut session)
}

fn agent_sandbox() -> Sandbox {
	let sandbox =
		Sandbox::new().with_variable(&[("CLAUDECODE", "1"), ("CLAUDE_CODE_SESSION_ID", SESSION)]);
	let project = sandbox.home.join(".claude/projects/-p");
	fs::create_dir_all(&project).expect("project");
	fs::write(
		project.join(format!("{SESSION}.jsonl")),
		concat!(
			r#"{"type":"assistant","message":{"model":"claude-opus-5-5"}}"#,
			"\n",
			r#"{"type":"api-request","params":{"output_config":{"effort":"high"}}}"#,
		),
	)
	.expect("transcript");
	sandbox
}

fn staged_repo(sandbox: &Sandbox, name: &str) -> PathBuf {
	let repo = sandbox.dir.path().join(name);
	assert!(
		real_git(
			sandbox.dir.path(),
			&["init", "-q", repo.to_str().expect("utf8")]
		)
		.passed
	);
	fs::write(repo.join("file.txt"), name).expect("file");
	assert!(real_git(&repo, &["add", "file.txt"]).passed);
	repo
}

fn message(repo: &Path) -> String {
	real_git(repo, &["log", "-1", "--format=%B"]).stdout
}

fn refused(captured: &Captured, exit: Exit, reason: &str) {
	assert_eq!(exit, Exit::NoPermission);
	let err = captured.err.text().expect("err");
	assert!(err.starts_with("warning: "), "{err}");
	assert!(err.contains(reason), "{err}");
}

#[test]
fn commit_writes_the_subject_and_the_detected_trailer() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &repo, &["fix: a"], &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	assert_eq!(message(&repo), format!("fix: a\n\n{TRAILER}\n\n"));
}

#[test]
fn commit_folds_attribution_lines_typed_by_the_agent() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	let typed = "fix: a\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>";
	let exit = ran(&sandbox, &repo, &[typed], &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	assert_eq!(message(&repo), format!("fix: a\n\n{TRAILER}\n\n"));
}

#[test]
fn directory_option_commits_in_that_repo_only() {
	let sandbox = agent_sandbox();
	let cwd_repo = staged_repo(&sandbox, "a");
	let other = staged_repo(&sandbox, "b");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&cwd_repo,
		&["-C", other.to_str().expect("utf8"), "fix: b"],
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	assert_eq!(message(&other), format!("fix: b\n\n{TRAILER}\n\n"));
	assert!(!real_git(&cwd_repo, &["rev-parse", "--verify", "HEAD"]).passed);
	assert_eq!(
		real_git(&cwd_repo, &["diff", "--cached", "--name-only"]).stdout,
		"file.txt\n"
	);
}

#[test]
fn amend_replaces_the_subject_and_keeps_1_trailer() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	assert_eq!(ran(&sandbox, &repo, &["fix: a"], &mut captured), Exit::Ok);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &repo, &["--amend", "fix: c"], &mut captured);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	assert_eq!(message(&repo), format!("fix: c\n\n{TRAILER}\n\n"));
	assert_eq!(
		real_git(&repo, &["rev-list", "--count", "HEAD"]).stdout,
		"1\n"
	);
}

#[test]
fn flag_model_and_effort_win() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&repo,
		&["--model", "x", "--effort", "low", "fix: a"],
		&mut captured,
	);
	assert_eq!(exit, Exit::Ok, "{}", captured.err.text().expect("err"));
	assert_eq!(
		message(&repo),
		"fix: a\n\nAssisted-by: claude-code:x@low <noreply@anthropic.com>\n\n"
	);
}

#[test]
fn nothing_staged_is_refused() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	assert!(real_git(&repo, &["reset", "-q"]).passed);
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &repo, &["fix: a"], &mut captured);
	refused(&captured, exit, "nothing staged");
}

#[test]
fn no_agent_is_refused() {
	let sandbox = Sandbox::new();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &repo, &["fix: a"], &mut captured);
	refused(&captured, exit, "no agent");
	assert!(!real_git(&repo, &["rev-parse", "--verify", "HEAD"]).passed);
}

#[test]
fn model_without_agent_is_a_usage_error() {
	let sandbox = Sandbox::new();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &repo, &["--model", "x", "fix: a"], &mut captured);
	assert_eq!(exit, Exit::Usage);
}

#[test]
fn non_ascii_subject_is_refused() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(&sandbox, &repo, &["fix: a\u{e9}"], &mut captured);
	refused(&captured, exit, "printable ascii");
	assert!(!real_git(&repo, &["rev-parse", "--verify", "HEAD"]).passed);
}

#[test]
fn directory_outside_a_work_tree_is_refused() {
	let sandbox = agent_sandbox();
	let repo = staged_repo(&sandbox, "a");
	let outside = sandbox.dir.path().join("plain");
	fs::create_dir_all(&outside).expect("plain");
	let mut captured = ui::test_support::captured::captured(None);
	let exit = ran(
		&sandbox,
		&repo,
		&["-C", outside.to_str().expect("utf8"), "fix: a"],
		&mut captured,
	);
	refused(&captured, exit, "not a git work tree");
}
