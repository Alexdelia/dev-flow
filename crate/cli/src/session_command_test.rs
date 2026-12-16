use std::fs;
use std::path::Path;

use app::Exit;
use clap::Parser as _;
use session::{SessionRecord, SessionStatus};

use crate::command::{Cli, Command, SessionCommand};
use crate::dispatch::reported;
use crate::session_command;
use crate::test_support::{NOW_SECOND, Sandbox};

fn parsed(event: &str) -> SessionCommand {
	match Cli::try_parse_from(["dev-flow", "session", "hook", event])
		.expect("parse")
		.command
	{
		Command::Session(command) => command,
		other => panic!("not a session command: {other:?}"),
	}
}

fn run_hook(sandbox: &Sandbox, event: &str, input: &str) -> (Exit, String, String) {
	*sandbox.input.borrow_mut() = input.to_owned();
	let mut captured = ui::test_support::captured::captured(None);
	let command = parsed(event);
	let mut session = sandbox.session(&mut captured.stdio, Some(Path::new("/work")));
	session_command::dispatch(&command, &session);
	let exit = reported(Ok::<(), crate::dispatch::CliError>(()), &mut session);
	(
		exit,
		captured.out.text().expect("out"),
		captured.err.text().expect("err"),
	)
}

fn input(session_id: &str, cwd: &Path) -> String {
	format!(
		r#"{{"session_id":"{session_id}","cwd":"{}","hook_event_name":"Stop"}}"#,
		cwd.display()
	)
}

fn stored(sandbox: &Sandbox, session_id: &str) -> Option<SessionRecord> {
	session::read(&session::directory(&sandbox.runtime_dir), session_id).expect("read")
}

#[test]
fn session_start_writes_activity_and_status() {
	let sandbox = Sandbox::new();
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("dev/feature-x"));
	let cwd = Path::new("/work/feature");
	let (exit, stdout, stderr) = run_hook(&sandbox, "session-start", &input("s1", cwd));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(stdout, "");
	assert_eq!(stderr, "");
	assert_eq!(
		stored(&sandbox, "s1"),
		Some(SessionRecord {
			cwd: cwd.to_path_buf(),
			status: SessionStatus::Working,
			time: NOW_SECOND,
			activity: Some(String::from("dev/feature-x")),
		})
	);
	assert_eq!(*sandbox.desktop.current_call.borrow(), 1);
}

#[test]
fn later_events_preserve_activity_and_skip_desktop() {
	let sandbox = Sandbox::new();
	*sandbox.desktop.activity.borrow_mut() = Some(String::from("dev/feature-x"));
	let cwd = Path::new("/work/feature");
	let _ = run_hook(&sandbox, "session-start", &input("s1", cwd));
	let _ = run_hook(&sandbox, "user-prompt-submit", &input("s1", cwd));
	assert_eq!(
		stored(&sandbox, "s1").expect("record").status,
		SessionStatus::Working
	);
	let _ = run_hook(&sandbox, "stop", &input("s1", cwd));
	assert_eq!(
		stored(&sandbox, "s1"),
		Some(SessionRecord {
			cwd: cwd.to_path_buf(),
			status: SessionStatus::Waiting,
			time: NOW_SECOND,
			activity: Some(String::from("dev/feature-x")),
		})
	);
	assert_eq!(*sandbox.desktop.current_call.borrow(), 1);
}

#[test]
fn notification_waits_and_missing_record_has_null_activity() {
	let sandbox = Sandbox::new();
	let cwd = Path::new("/work/feature");
	let (exit, stdout, _stderr) = run_hook(&sandbox, "notification", &input("s1", cwd));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(stdout, "");
	assert_eq!(
		stored(&sandbox, "s1"),
		Some(SessionRecord {
			cwd: cwd.to_path_buf(),
			status: SessionStatus::Waiting,
			time: NOW_SECOND,
			activity: None,
		})
	);
	assert_eq!(*sandbox.desktop.current_call.borrow(), 0);
}

#[test]
fn cwd_changed_prefers_new_cwd_and_preserves_status() {
	let sandbox = Sandbox::new();
	let old_cwd = Path::new("/work/old");
	let new_cwd = Path::new("/work/new");
	let _ = run_hook(&sandbox, "stop", &input("s1", old_cwd));
	let cwd_changed = format!(
		r#"{{"session_id":"s1","cwd":"{}","new_cwd":"{}","hook_event_name":"CwdChanged"}}"#,
		old_cwd.display(),
		new_cwd.display()
	);
	let _ = run_hook(&sandbox, "cwd-changed", &cwd_changed);
	assert_eq!(
		stored(&sandbox, "s1"),
		Some(SessionRecord {
			cwd: new_cwd.to_path_buf(),
			status: SessionStatus::Waiting,
			time: NOW_SECOND,
			activity: None,
		})
	);
}

#[test]
fn cwd_changed_falls_back_to_cwd() {
	let sandbox = Sandbox::new();
	let cwd = Path::new("/work/here");
	let _ = run_hook(&sandbox, "cwd-changed", &input("s1", cwd));
	assert_eq!(stored(&sandbox, "s1").expect("record").cwd, cwd);
}

#[test]
fn session_end_removes_and_absent_is_success() {
	let sandbox = Sandbox::new();
	let cwd = Path::new("/work/feature");
	let _ = run_hook(&sandbox, "session-start", &input("s1", cwd));
	let file = session::directory(&sandbox.runtime_dir).join("s1.json");
	assert!(file.is_file());
	let (exit, stdout, _stderr) = run_hook(&sandbox, "session-end", &input("s1", cwd));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(stdout, "");
	assert!(!file.exists());
	let (exit, _, _) = run_hook(&sandbox, "session-end", &input("s1", cwd));
	assert_eq!(exit, Exit::Ok);
}

#[test]
fn unknown_event_bad_input_missing_runtime_and_desktop_failure_are_ignored() {
	let sandbox = Sandbox::new();
	let cwd = Path::new("/work/feature");
	let (exit, stdout, _stderr) = run_hook(&sandbox, "mystery", "not json");
	assert_eq!(exit, Exit::Ok);
	assert_eq!(stdout, "");

	*sandbox.input.borrow_mut() = String::from("{");
	let mut captured = ui::test_support::captured::captured(None);
	let mut session = sandbox.session(&mut captured.stdio, Some(cwd));
	session_command::dispatch(&parsed("session-start"), &session);
	let exit = reported(Ok::<(), crate::dispatch::CliError>(()), &mut session);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(captured.out.text().expect("out"), "");

	*sandbox.desktop.current_failure.borrow_mut() = true;
	let (exit, stdout, _stderr) = run_hook(&sandbox, "session-start", &input("s2", cwd));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(stdout, "");
	assert_eq!(stored(&sandbox, "s2").expect("record").activity, None);

	let no_runtime = Sandbox::new();
	*no_runtime.input.borrow_mut() = input("s3", cwd);
	let mut captured = ui::test_support::captured::captured(None);
	let mut session = no_runtime.session(&mut captured.stdio, Some(cwd));
	session.runtime_dir = None;
	session_command::dispatch(&parsed("session-start"), &session);
	let exit = reported(Ok::<(), crate::dispatch::CliError>(()), &mut session);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(captured.out.text().expect("out"), "");
	let directory = session::directory(&no_runtime.runtime_dir);
	assert_eq!(fs::read_dir(directory).ok().map_or(0, Iterator::count), 0);
}

#[test]
fn claude_event_names_are_accepted() {
	let sandbox = Sandbox::new();
	let cwd = Path::new("/work/feature");
	let (exit, _, _) = run_hook(&sandbox, "SessionStart", &input("s1", cwd));
	assert_eq!(exit, Exit::Ok);
	assert!(stored(&sandbox, "s1").is_some());
}
