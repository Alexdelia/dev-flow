use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::agent::Agent;
use crate::effort::Effort;
use crate::model_id::ModelId;
use crate::transcript::{TranscriptDetail, transcript_detail};

const SESSION_VARIABLE: &str = "CLAUDE_CODE_SESSION_ID";
const CONFIG_DIR_VARIABLE: &str = "CLAUDE_CONFIG_DIR";
const MODEL_VARIABLE: &str = "AGENT_MODEL";
const EFFORT_VARIABLE: &str = "CLAUDE_EFFORT";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrailerFlag {
	pub model: Option<ModelId>,
	pub effort: Option<Effort>,
}

#[must_use]
pub fn detected(
	agent: Agent,
	flag: TrailerFlag,
	lookup: &dyn Fn(&str) -> Option<OsString>,
	home: Option<&Path>,
) -> TrailerFlag {
	let text = |name: &str| {
		lookup(name)
			.and_then(|value| value.into_string().ok())
			.filter(|value| !value.is_empty())
	};
	let transcript =
		if agent == Agent::ClaudeCode && (flag.model.is_none() || flag.effort.is_none()) {
			claude_transcript(&text, home)
		} else {
			TranscriptDetail::default()
		};
	TrailerFlag {
		model: flag
			.model
			.or(transcript.model)
			.or_else(|| text(MODEL_VARIABLE).and_then(|value| ModelId::parsed(&value))),
		effort: flag
			.effort
			.or(transcript.effort)
			.or_else(|| text(EFFORT_VARIABLE).and_then(|value| Effort::parsed(&value))),
	}
}

fn claude_transcript(
	text: &dyn Fn(&str) -> Option<String>,
	home: Option<&Path>,
) -> TranscriptDetail {
	let Some(session_id) = text(SESSION_VARIABLE) else {
		return TranscriptDetail::default();
	};
	let config_dir = text(CONFIG_DIR_VARIABLE)
		.map(PathBuf::from)
		.or_else(|| home.map(|home| home.join(".claude")));
	config_dir.map_or_else(TranscriptDetail::default, |config_dir| {
		transcript_detail(&config_dir, &session_id)
	})
}
