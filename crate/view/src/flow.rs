use std::collections::BTreeMap;

use repo_list::{RootConfig, SectionConfig, SectionTone, WhenValue};

pub(crate) fn section_list(root: &RootConfig) -> Vec<SectionConfig> {
	root.section.clone().unwrap_or_else(default_section_list)
}

pub(crate) fn column_list(root: &RootConfig) -> Vec<String> {
	root.column.clone().unwrap_or_else(default_column_list)
}

pub(crate) fn default_column_list() -> Vec<String> {
	["status", "task", "updated", "question", "goal", "next"]
		.iter()
		.map(|key| (*key).to_owned())
		.collect()
}

pub(crate) fn default_section_list() -> Vec<SectionConfig> {
	vec![
		SectionConfig {
			name: String::from("needs you"),
			tone: SectionTone::Attention,
			when: vec![
				pair(&[("plan", "present"), ("wait", "user")]),
				pair(&[("plan", "present"), ("session", "waiting")]),
			],
			hint: None,
		},
		SectionConfig {
			name: String::from("in motion"),
			tone: SectionTone::Active,
			when: vec![pair(&[("plan", "present"), ("session", "working")])],
			hint: None,
		},
		SectionConfig {
			name: String::from("stalled"),
			tone: SectionTone::Muted,
			when: vec![pair(&[("plan", "present")])],
			hint: None,
		},
		SectionConfig {
			name: String::from("no plan data"),
			tone: SectionTone::Muted,
			when: Vec::new(),
			hint: None,
		},
	]
}

fn pair(entries: &[(&str, &str)]) -> BTreeMap<String, WhenValue> {
	entries
		.iter()
		.map(|(key, value)| ((*key).to_owned(), WhenValue::One((*value).to_owned())))
		.collect()
}
