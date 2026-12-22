use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::effort::Effort;
use super::model_id::ModelId;
use super::transcript::{TranscriptDetail, transcript_detail};

const SESSION: &str = "0f0e";
const ASSISTANT_OPUS: &str =
	r#"{"type":"assistant","message":{"model":"claude-opus-5-5","content":[]}}"#;
const REQUEST_HIGH: &str = r#"{"type":"api-request","params":{"model":"claude-opus-5-5","output_config":{"effort":"high"}}}"#;

fn write_transcript(config_dir: &Path, project: &str, line_list: &[&str]) {
	let folder = config_dir.join("projects").join(project);
	fs::create_dir_all(&folder).unwrap();
	fs::write(
		folder.join(format!("{SESSION}.jsonl")),
		line_list.join("\n"),
	)
	.unwrap();
}

fn detail(model: Option<&str>, effort: Option<&str>) -> TranscriptDetail {
	TranscriptDetail {
		model: model.and_then(ModelId::parsed),
		effort: effort.and_then(Effort::parsed),
	}
}

#[test]
fn transcript_gives_the_last_model_and_effort() {
	let config_dir = TempDir::new().unwrap();
	write_transcript(
		config_dir.path(),
		"-home-p",
		&[
			r#"{"type":"assistant","message":{"model":"claude-sonnet-5-5"}}"#,
			r#"{"type":"api-request-blob","message":{"output_config":{"effort":"low"}}}"#,
			ASSISTANT_OPUS,
			REQUEST_HIGH,
		],
	);
	assert_eq!(
		transcript_detail(config_dir.path(), SESSION),
		detail(Some("claude-opus-5-5"), Some("high"))
	);
}

#[test]
fn synthetic_model_after_a_real_one_is_skipped() {
	let config_dir = TempDir::new().unwrap();
	write_transcript(
		config_dir.path(),
		"-home-p",
		&[
			ASSISTANT_OPUS,
			r#"{"type":"assistant","message":{"model":"<synthetic>"}}"#,
			r#"{"type":"user","message":{"model":"claude-haiku-5-5"}}"#,
		],
	);
	assert_eq!(
		transcript_detail(config_dir.path(), SESSION),
		detail(Some("claude-opus-5-5"), None)
	);
}

#[test]
fn unparsable_and_invalid_lines_are_skipped() {
	let config_dir = TempDir::new().unwrap();
	write_transcript(
		config_dir.path(),
		"-home-p",
		&[
			REQUEST_HIGH,
			ASSISTANT_OPUS,
			"{not json",
			r#"{"type":"assistant","message":{"model":"bad model"}}"#,
			r#"{"output_config":{"effort":"High"}}"#,
		],
	);
	assert_eq!(
		transcript_detail(config_dir.path(), SESSION),
		detail(Some("claude-opus-5-5"), Some("high"))
	);
}

#[test]
fn missing_file_or_folder_gives_nothing() {
	let config_dir = TempDir::new().unwrap();
	assert_eq!(
		transcript_detail(config_dir.path(), SESSION),
		detail(None, None)
	);
	write_transcript(config_dir.path(), "-home-p", &[ASSISTANT_OPUS]);
	assert_eq!(
		transcript_detail(config_dir.path(), "other"),
		detail(None, None)
	);
}

#[test]
fn first_project_in_sorted_order_wins() {
	let config_dir = TempDir::new().unwrap();
	write_transcript(
		config_dir.path(),
		"-home-b",
		&[r#"{"type":"assistant","message":{"model":"model-b"}}"#],
	);
	write_transcript(
		config_dir.path(),
		"-home-a",
		&[r#"{"type":"assistant","message":{"model":"model-a"}}"#],
	);
	assert_eq!(
		transcript_detail(config_dir.path(), SESSION),
		detail(Some("model-a"), None)
	);
}
