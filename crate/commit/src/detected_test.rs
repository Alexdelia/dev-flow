use std::ffi::OsString;
use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::agent::Agent;
use super::detected::{TrailerFlag, detected};
use super::effort::Effort;
use super::model_id::ModelId;

const SESSION: &str = "5e55";

fn write_transcript(config_dir: &Path, model: &str, effort: &str) {
	let folder = config_dir.join("projects").join("-home-p");
	fs::create_dir_all(&folder).unwrap();
	let line_list = [
		format!(r#"{{"type":"assistant","message":{{"model":"{model}"}}}}"#),
		format!(r#"{{"type":"api-request","params":{{"output_config":{{"effort":"{effort}"}}}}}}"#),
	];
	fs::write(
		folder.join(format!("{SESSION}.jsonl")),
		line_list.join("\n"),
	)
	.unwrap();
}

fn flag(model: Option<&str>, effort: Option<&str>) -> TrailerFlag {
	TrailerFlag {
		model: model.and_then(ModelId::parsed),
		effort: effort.and_then(Effort::parsed),
	}
}

fn found(
	agent: Agent,
	given: TrailerFlag,
	variable_list: &[(&str, &str)],
	home: &Path,
) -> TrailerFlag {
	detected(
		agent,
		given,
		&|name| {
			variable_list
				.iter()
				.find(|(variable, _)| *variable == name)
				.map(|(_, value)| OsString::from(value))
		},
		Some(home),
	)
}

#[test]
fn flag_wins_over_transcript_then_agent_model_then_claude_effort() {
	let home = TempDir::new().unwrap();
	write_transcript(&home.path().join(".claude"), "claude-opus-5-5", "high");
	let variable_list = [
		("CLAUDE_CODE_SESSION_ID", SESSION),
		("AGENT_MODEL", "env-model"),
		("CLAUDE_EFFORT", "low"),
	];
	assert_eq!(
		found(
			Agent::ClaudeCode,
			flag(Some("flag-model"), Some("max")),
			&variable_list,
			home.path()
		),
		flag(Some("flag-model"), Some("max"))
	);
}

#[test]
fn transcript_wins_over_agent_model_and_claude_effort() {
	let home = TempDir::new().unwrap();
	write_transcript(&home.path().join(".claude"), "claude-opus-5-5", "high");
	let variable_list = [
		("CLAUDE_CODE_SESSION_ID", SESSION),
		("AGENT_MODEL", "env-model"),
		("CLAUDE_EFFORT", "low"),
	];
	assert_eq!(
		found(
			Agent::ClaudeCode,
			TrailerFlag::default(),
			&variable_list,
			home.path()
		),
		flag(Some("claude-opus-5-5"), Some("high"))
	);
}

#[test]
fn claude_config_dir_wins_over_home() {
	let home = TempDir::new().unwrap();
	let config_dir = TempDir::new().unwrap();
	write_transcript(&home.path().join(".claude"), "home-model", "low");
	write_transcript(config_dir.path(), "config-model", "high");
	let config_text = config_dir.path().to_str().unwrap();
	let variable_list = [
		("CLAUDE_CODE_SESSION_ID", SESSION),
		("CLAUDE_CONFIG_DIR", config_text),
	];
	assert_eq!(
		found(
			Agent::ClaudeCode,
			TrailerFlag::default(),
			&variable_list,
			home.path()
		),
		flag(Some("config-model"), Some("high"))
	);
}

#[test]
fn agent_model_and_claude_effort_come_last() {
	let home = TempDir::new().unwrap();
	let variable_list = [
		("AGENT_MODEL", "deepseek-v4.1-flash"),
		("CLAUDE_EFFORT", "high"),
	];
	assert_eq!(
		found(
			Agent::Opencode,
			TrailerFlag::default(),
			&variable_list,
			home.path()
		),
		flag(Some("deepseek-v4.1-flash"), Some("high"))
	);
}

#[test]
fn opencode_never_reads_the_transcript() {
	let home = TempDir::new().unwrap();
	write_transcript(&home.path().join(".claude"), "claude-opus-5-5", "high");
	let variable_list = [("CLAUDE_CODE_SESSION_ID", SESSION)];
	assert_eq!(
		found(
			Agent::Opencode,
			TrailerFlag::default(),
			&variable_list,
			home.path()
		),
		TrailerFlag::default()
	);
}

#[test]
fn empty_and_invalid_variables_are_ignored() {
	let home = TempDir::new().unwrap();
	write_transcript(&home.path().join(".claude"), "claude-opus-5-5", "high");
	let variable_list = [
		("CLAUDE_CODE_SESSION_ID", ""),
		("CLAUDE_CONFIG_DIR", ""),
		("AGENT_MODEL", "DeepSeek V4.1 Flash 1214"),
		("CLAUDE_EFFORT", "High"),
	];
	assert_eq!(
		found(
			Agent::ClaudeCode,
			TrailerFlag::default(),
			&variable_list,
			home.path()
		),
		TrailerFlag::default()
	);
}
