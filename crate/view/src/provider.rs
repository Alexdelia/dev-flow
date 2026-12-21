use std::collections::BTreeMap;

use repo_list::SectionTone;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RemoteField {
	pub(crate) state: String,
	pub(crate) text: String,
	pub(crate) tone: Option<SectionTone>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ProviderReply {
	Field(BTreeMap<String, Result<RemoteField, String>>),
	Failed(String),
}

enum ParsedField {
	Field(RemoteField),
	Error(String),
}

pub(crate) fn parse_provider(stdout: &str) -> ProviderReply {
	let Ok(Value::Object(root)) = serde_json::from_str::<Value>(stdout) else {
		return ProviderReply::Failed(String::from("provider output is not a json object"));
	};
	let Some(version) = root.get("version") else {
		return ProviderReply::Failed(String::from("provider output has no version"));
	};
	if version.as_u64() != Some(1) {
		return ProviderReply::Failed(format!("provider version {version}, expected 1"));
	}
	let Some(Value::Object(field_map)) = root.get("field") else {
		return ProviderReply::Failed(String::from("provider output has no field object"));
	};
	let mut field_list = BTreeMap::new();
	for (key, value) in field_map {
		let Value::Object(entry) = value else {
			return ProviderReply::Failed(format!("provider field {key} is not an object"));
		};
		let parsed = match parse_field(key, entry) {
			Ok(ParsedField::Field(field)) => Ok(field),
			Ok(ParsedField::Error(error)) => Err(error),
			Err(error) => return ProviderReply::Failed(error),
		};
		let _ = field_list.insert(key.clone(), parsed);
	}
	ProviderReply::Field(field_list)
}

fn parse_field(key: &str, entry: &serde_json::Map<String, Value>) -> Result<ParsedField, String> {
	if let Some(error) = entry.get("error") {
		let Some(error) = error.as_str() else {
			return Err(format!("provider field {key} error is not a string"));
		};
		return Ok(ParsedField::Error(first_line(error)));
	}
	let state = string_entry(entry, "state", key)?;
	let text = string_entry(entry, "text", key)?;
	let (state, text) = match (state, text) {
		(Some(state), Some(text)) => (state, text),
		(Some(state), None) => (state.clone(), state),
		(None, Some(text)) => (text.clone(), text),
		(None, None) => return Err(format!("provider field {key} has no state or text")),
	};
	let tone = tone_entry(entry, key)?;
	Ok(ParsedField::Field(RemoteField { state, text, tone }))
}

fn string_entry(
	entry: &serde_json::Map<String, Value>,
	name: &str,
	key: &str,
) -> Result<Option<String>, String> {
	let Some(value) = entry.get(name) else {
		return Ok(None);
	};
	value
		.as_str()
		.map(|text| Some(text.to_owned()))
		.ok_or_else(|| format!("provider field {key} {name} is not a string"))
}

fn tone_entry(
	entry: &serde_json::Map<String, Value>,
	key: &str,
) -> Result<Option<SectionTone>, String> {
	let Some(value) = entry.get("tone") else {
		return Ok(None);
	};
	let Some(word) = value.as_str() else {
		return Err(format!("provider field {key} tone is not a string"));
	};
	let tone = match word {
		"attention" => SectionTone::Attention,
		"active" => SectionTone::Active,
		"muted" => SectionTone::Muted,
		"good" => SectionTone::Good,
		"bad" => SectionTone::Bad,
		other => return Err(format!("provider field {key} has unknown tone {other}")),
	};
	Ok(Some(tone))
}

fn first_line(text: &str) -> String {
	text.lines().next().unwrap_or("").trim().to_owned()
}
