use std::ffi::OsString;

use super::agent::Agent;

fn agent(variable_list: &[(&str, &str)]) -> Option<Agent> {
	Agent::from_lookup(&|name| {
		variable_list
			.iter()
			.find(|(variable, _)| *variable == name)
			.map(|(_, value)| OsString::from(value))
	})
}

#[test]
fn agent_comes_from_the_innermost_tool_variable() {
	assert_eq!(agent(&[]), None);
	assert_eq!(agent(&[("CLAUDECODE", "1")]), Some(Agent::ClaudeCode));
	assert_eq!(agent(&[("OPENCODE", "1")]), Some(Agent::Opencode));
	assert_eq!(
		agent(&[("CLAUDECODE", "1"), ("OPENCODE", "1")]),
		Some(Agent::ClaudeCode)
	);
	assert_eq!(
		agent(&[("CLAUDECODE", ""), ("OPENCODE", "1")]),
		Some(Agent::Opencode)
	);
	assert_eq!(
		agent(&[("CLAUDECODE", "1"), ("OPENCODE", "")]),
		Some(Agent::ClaudeCode)
	);
	assert_eq!(agent(&[("CLAUDECODE", ""), ("OPENCODE", "")]), None);
}

#[test]
fn agent_names_binary_and_email() {
	assert_eq!(Agent::ClaudeCode.name(), "Claude Code");
	assert_eq!(Agent::Opencode.name(), "opencode");
	assert_eq!(Agent::ClaudeCode.binary(), "claude-code");
	assert_eq!(Agent::Opencode.binary(), "opencode");
	assert_eq!(Agent::ClaudeCode.email(), "noreply@anthropic.com");
	assert_eq!(Agent::Opencode.email(), "noreply@opencode.ai");
}
