use super::model_id::{ModelId, model_id};

#[test]
fn model_id_is_1_to_64_printable_chars() {
	assert_eq!(ModelId::parsed(""), None);
	assert_eq!(
		ModelId::parsed("a").map(|id| id.as_str().to_owned()),
		Some("a".to_owned())
	);
	assert!(ModelId::parsed(&"a".repeat(64)).is_some());
	assert_eq!(ModelId::parsed(&"a".repeat(65)), None);
}

#[test]
fn model_id_refuses_space_and_non_ascii() {
	assert_eq!(ModelId::parsed("DeepSeek V4.1 Flash 1214"), None);
	assert_eq!(ModelId::parsed("opus\u{e9}"), None);
	assert_eq!(ModelId::parsed("opus\t5"), None);
}

#[test]
fn model_id_accepts_a_vertex_id() {
	assert_eq!(
		ModelId::parsed("claude-opus-5-5@20261101").map(|id| id.as_str().to_owned()),
		Some("claude-opus-5-5@20261101".to_owned())
	);
}

#[test]
fn model_id_value_parser_names_the_rule() {
	assert!(model_id("claude-opus-5-5").is_ok());
	assert_eq!(
		model_id("a b"),
		Err("model id is 1 to 64 printable ascii chars without space".to_owned())
	);
}
