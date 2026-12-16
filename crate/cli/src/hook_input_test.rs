use std::path::PathBuf;

use app::Exit;

use crate::hook_input::{
	self, CreateInput, GuardInput, RemoveInput, SessionHookInput, StandardInput,
};

struct Scripted(&'static str);

impl StandardInput for Scripted {
	fn read(&self) -> std::io::Result<String> {
		Ok(self.0.to_owned())
	}
}

#[test]
fn create_input_reads_name_and_cwd() {
	let input: CreateInput = hook_input::read(
		&Scripted(
			r#"{"session_id":"s","cwd":"/home/alex/p/nixconf/main","hook_event_name":"WorktreeCreate","name":"feature/auth"}"#,
		),
		"WorktreeCreate",
	)
	.expect("create input");
	assert_eq!(input.name, "feature/auth");
	assert_eq!(input.cwd, PathBuf::from("/home/alex/p/nixconf/main"));
}

#[test]
fn remove_input_reads_worktree_path() {
	let input: RemoveInput = hook_input::read(
		&Scripted(
			r#"{"cwd":"/home/alex/p/nixconf/main","hook_event_name":"WorktreeRemove","worktree_path":"/home/alex/p/nixconf/feature-auth"}"#,
		),
		"WorktreeRemove",
	)
	.expect("remove input");
	assert_eq!(
		input.worktree_path,
		PathBuf::from("/home/alex/p/nixconf/feature-auth")
	);
}

#[test]
fn guard_input_reads_the_pretooluse_shape() {
	let input: GuardInput = hook_input::read(
		&Scripted(
			r#"{"session_id":"s","cwd":"/home/alex/p/nixconf/main","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git worktree add x"},"extra":1}"#,
		),
		"PreToolUse",
	)
	.expect("guard input");
	assert_eq!(input.cwd, Some(PathBuf::from("/home/alex/p/nixconf/main")));
	assert_eq!(
		input.tool_input.command.as_deref(),
		Some("git worktree add x")
	);
}

#[test]
fn guard_input_without_cwd_or_command_parses() {
	let input: GuardInput =
		hook_input::read(&Scripted(r#"{"tool_input":{}}"#), "PreToolUse").expect("guard input");
	assert_eq!(input.cwd, None);
	assert_eq!(input.tool_input.command, None);
}

#[test]
fn session_hook_input_reads_new_cwd_and_defaults_it() {
	let input: SessionHookInput = hook_input::read(
		&Scripted(r#"{"session_id":"s","cwd":"/work/a","new_cwd":"/work/b"}"#),
		"SessionStart",
	)
	.expect("session input");
	assert_eq!(input.session_id, "s");
	assert_eq!(input.cwd, PathBuf::from("/work/a"));
	assert_eq!(input.new_cwd, Some(PathBuf::from("/work/b")));
	let fallback: SessionHookInput =
		hook_input::read(&Scripted(r#"{"session_id":"s","cwd":"/work/a"}"#), "Stop")
			.expect("session input");
	assert_eq!(fallback.new_cwd, None);
}

#[test]
fn malformed_input_is_usage() {
	let error = hook_input::read::<CreateInput>(&Scripted("{"), "WorktreeCreate")
		.expect_err("malformed json");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("WorktreeCreate"));
}
