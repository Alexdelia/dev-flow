use std::path::PathBuf;

use app::Exit;

use crate::hook_input::{self, CreateInput, RemoveInput, StandardInput};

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
fn malformed_input_is_usage() {
	let error = hook_input::read::<CreateInput>(&Scripted("{"), "WorktreeCreate")
		.expect_err("malformed json");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("WorktreeCreate"));
}
