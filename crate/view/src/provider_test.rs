use std::collections::BTreeMap;

use repo_list::SectionTone;

use crate::provider::{ProviderReply, RemoteField, parse_provider};

fn field_reply(text: &str) -> BTreeMap<String, Result<RemoteField, String>> {
	match parse_provider(text) {
		ProviderReply::Field(field_map) => field_map,
		ProviderReply::Failed(error) => panic!("expected fields, got {error}"),
	}
}

#[test]
fn version_one_parses_state_text_and_tone() {
	let field_map =
		field_reply(r#"{"version":1,"field":{"ci":{"state":"red","text":"red","tone":"bad"}}}"#);
	assert_eq!(
		field_map.get("ci"),
		Some(&Ok(RemoteField {
			state: String::from("red"),
			text: String::from("red"),
			tone: Some(SectionTone::Bad),
		}))
	);
}

#[test]
fn state_absent_uses_text_for_both() {
	let field_map = field_reply(r#"{"version":1,"field":{"pr":{"text":"2 open"}}}"#);
	assert_eq!(
		field_map.get("pr"),
		Some(&Ok(RemoteField {
			state: String::from("2 open"),
			text: String::from("2 open"),
			tone: None,
		}))
	);
}

#[test]
fn field_error_is_recorded_per_field() {
	let field_map =
		field_reply(r#"{"version":1,"field":{"ci":{"error":"timeout\nmore"},"pr":{"text":"ok"}}}"#);
	assert_eq!(field_map.get("ci"), Some(&Err(String::from("timeout"))));
	assert!(matches!(field_map.get("pr"), Some(Ok(_))));
}

#[test]
fn empty_null_or_non_string_error_does_not_fail_the_field() {
	let field_map = field_reply(
		r##"{"version":1,"field":{"ci":{"error":"","text":"ok"},"pr":{"error":null,"state":"open","text":"#1"},"qa":{"error":3,"text":"green"}}}"##,
	);
	assert_eq!(
		field_map.get("ci"),
		Some(&Ok(RemoteField {
			state: String::from("ok"),
			text: String::from("ok"),
			tone: None,
		}))
	);
	assert_eq!(
		field_map.get("pr"),
		Some(&Ok(RemoteField {
			state: String::from("open"),
			text: String::from("#1"),
			tone: None,
		}))
	);
	assert_eq!(
		field_map.get("qa"),
		Some(&Ok(RemoteField {
			state: String::from("green"),
			text: String::from("green"),
			tone: None,
		}))
	);
}

#[test]
fn field_error_uses_first_non_empty_line() {
	let field_map = field_reply(r#"{"version":1,"field":{"ci":{"error":"\n  boom  \nmore"}}}"#);
	assert_eq!(field_map.get("ci"), Some(&Err(String::from("boom"))));
}

#[test]
fn unknown_keys_are_ignored() {
	let field_map = field_reply(
		r#"{"version":1,"extra":true,"field":{"ci":{"state":"ok","text":"ok","more":1}}}"#,
	);
	assert!(matches!(field_map.get("ci"), Some(Ok(_))));
}

#[test]
fn unknown_version_fails() {
	assert!(matches!(
		parse_provider(r#"{"version":2,"field":{}}"#),
		ProviderReply::Failed(_)
	));
	assert!(matches!(
		parse_provider(r#"{"field":{}}"#),
		ProviderReply::Failed(_)
	));
}

#[test]
fn broken_json_fails() {
	assert!(matches!(parse_provider("{"), ProviderReply::Failed(_)));
	assert!(matches!(parse_provider("[]"), ProviderReply::Failed(_)));
}

#[test]
fn missing_field_object_fails() {
	assert!(matches!(
		parse_provider(r#"{"version":1}"#),
		ProviderReply::Failed(_)
	));
	assert!(matches!(
		parse_provider(r#"{"version":1,"field":{"ci":"asked"}}"#),
		ProviderReply::Failed(_)
	));
}

#[test]
fn invalid_tone_fails() {
	assert!(matches!(
		parse_provider(r#"{"version":1,"field":{"ci":{"text":"x","tone":"fancy"}}}"#),
		ProviderReply::Failed(_)
	));
}

#[test]
fn field_without_state_or_text_fails() {
	assert!(matches!(
		parse_provider(r#"{"version":1,"field":{"ci":{}}}"#),
		ProviderReply::Failed(_)
	));
}
