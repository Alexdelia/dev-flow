use super::agent::Agent;
use super::detected::TrailerFlag;
use super::effort::Effort;
use super::model_id::ModelId;
use super::trailer::trailer;

fn flag(model: Option<&str>, effort: Option<&str>) -> TrailerFlag {
	TrailerFlag {
		model: model.and_then(ModelId::parsed),
		effort: effort.and_then(Effort::parsed),
	}
}

#[test]
fn trailer_names_agent_model_and_effort() {
	assert_eq!(
		trailer(
			Agent::ClaudeCode,
			&flag(Some("claude-opus-5-5"), Some("high"))
		),
		"Assisted-by: claude-code:claude-opus-5-5@high <noreply@anthropic.com>"
	);
}

#[test]
fn trailer_without_effort_names_agent_and_model() {
	assert_eq!(
		trailer(Agent::Opencode, &flag(Some("deepseek-v4.1-flash"), None)),
		"Assisted-by: opencode:deepseek-v4.1-flash <noreply@opencode.ai>"
	);
}

#[test]
fn trailer_without_model_names_the_agent_and_drops_effort() {
	assert_eq!(
		trailer(Agent::ClaudeCode, &flag(None, Some("high"))),
		"Assisted-by: claude-code <noreply@anthropic.com>"
	);
	assert_eq!(
		trailer(Agent::Opencode, &TrailerFlag::default()),
		"Assisted-by: opencode <noreply@opencode.ai>"
	);
}
