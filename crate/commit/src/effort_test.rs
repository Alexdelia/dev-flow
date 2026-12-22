use super::effort::{Effort, effort};

#[test]
fn effort_is_1_to_16_lowercase_letters() {
	assert_eq!(Effort::parsed(""), None);
	assert_eq!(
		Effort::parsed("a").map(|level| level.as_str().to_owned()),
		Some("a".to_owned())
	);
	assert!(Effort::parsed(&"a".repeat(16)).is_some());
	assert_eq!(Effort::parsed(&"a".repeat(17)), None);
}

#[test]
fn effort_refuses_anything_but_lowercase_letters() {
	assert_eq!(Effort::parsed("High"), None);
	assert_eq!(Effort::parsed("x-high"), None);
	assert_eq!(Effort::parsed("high "), None);
	assert_eq!(Effort::parsed("5"), None);
}

#[test]
fn effort_value_parser_names_the_rule() {
	assert!(effort("high").is_ok());
	assert_eq!(
		effort("High"),
		Err("effort is 1 to 16 chars of a-z".to_owned())
	);
}
