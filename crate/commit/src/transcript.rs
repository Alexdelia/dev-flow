use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::effort::Effort;
use crate::model_id::ModelId;

const SYNTHETIC_MODEL: &str = "<synthetic>";
const EFFORT_POINTER_LIST: [&str; 3] = [
	"/output_config/effort",
	"/params/output_config/effort",
	"/message/output_config/effort",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscriptDetail {
	pub model: Option<ModelId>,
	pub effort: Option<Effort>,
}

#[must_use]
pub fn transcript_detail(config_dir: &Path, session_id: &str) -> TranscriptDetail {
	let Some(text) =
		transcript_path(config_dir, session_id).and_then(|path| fs::read_to_string(path).ok())
	else {
		return TranscriptDetail::default();
	};
	let line_list: Vec<Value> = text
		.lines()
		.filter_map(|line| serde_json::from_str(line).ok())
		.collect();
	TranscriptDetail {
		model: line_list.iter().rev().find_map(assistant_model),
		effort: line_list.iter().rev().find_map(line_effort),
	}
}

fn transcript_path(config_dir: &Path, session_id: &str) -> Option<PathBuf> {
	let file_name = format!("{session_id}.jsonl");
	let mut project_list: Vec<PathBuf> = fs::read_dir(config_dir.join("projects"))
		.ok()?
		.filter_map(|entry| entry.ok().map(|entry| entry.path()))
		.collect();
	project_list.sort();
	project_list
		.into_iter()
		.map(|project| project.join(&file_name))
		.find(|path| path.is_file())
}

fn assistant_model(line: &Value) -> Option<ModelId> {
	if line.get("type").and_then(Value::as_str) != Some("assistant") {
		return None;
	}
	let model = line.pointer("/message/model").and_then(Value::as_str)?;
	if model == SYNTHETIC_MODEL {
		return None;
	}
	ModelId::parsed(model)
}

fn line_effort(line: &Value) -> Option<Effort> {
	EFFORT_POINTER_LIST
		.iter()
		.filter_map(|pointer| line.pointer(pointer).and_then(Value::as_str))
		.find_map(Effort::parsed)
}
