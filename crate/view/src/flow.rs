use std::collections::{BTreeMap, BTreeSet};

use repo_list::{RootConfig, SectionConfig, SectionTone as ConfigTone, WhenValue};

use crate::cell_state::CellState;
use crate::leaf::section::SectionTone;

pub(crate) fn section_list(root: &RootConfig) -> Vec<SectionConfig> {
	root.section.clone().unwrap_or_else(default_section_list)
}

pub(crate) fn column_list(root: &RootConfig) -> Vec<String> {
	root.column.clone().unwrap_or_else(default_column_list)
}

pub(crate) fn remote_key_set(root: &RootConfig) -> BTreeSet<String> {
	let mut remote = BTreeSet::new();
	for column in column_list(root) {
		if column.starts_with("remote.") {
			let _ = remote.insert(column);
		}
	}
	for section in section_list(root) {
		for condition in section.when {
			for key in condition.keys() {
				if key.starts_with("remote.") {
					let _ = remote.insert(key.clone());
				}
			}
		}
	}
	remote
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
			tone: ConfigTone::Attention,
			when: vec![
				pair(&[("plan", "present"), ("wait", "user")]),
				pair(&[("plan", "present"), ("session", "waiting")]),
			],
			hint: None,
		},
		SectionConfig {
			name: String::from("in motion"),
			tone: ConfigTone::Active,
			when: vec![pair(&[("plan", "present"), ("session", "working")])],
			hint: None,
		},
		SectionConfig {
			name: String::from("stalled"),
			tone: ConfigTone::Muted,
			when: vec![pair(&[("plan", "present")])],
			hint: None,
		},
		SectionConfig {
			name: String::from("no plan data"),
			tone: ConfigTone::Muted,
			when: Vec::new(),
			hint: None,
		},
	]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedSection {
	pub(crate) name: String,
	pub(crate) tone: SectionTone,
	pub(crate) hint: Option<String>,
	pub(crate) index: Option<usize>,
}

pub(crate) fn resolve_section(
	section_list: &[SectionConfig],
	facts: &BTreeMap<String, String>,
	cell_state_map: &BTreeMap<String, CellState>,
) -> ResolvedSection {
	if let Some((index, section)) = section_list
		.iter()
		.enumerate()
		.find(|(_index, section)| section_match(section, facts, cell_state_map))
	{
		return ResolvedSection {
			name: section.name.clone(),
			tone: heading_tone(section.tone),
			hint: section.hint.clone(),
			index: Some(index),
		};
	}
	ResolvedSection {
		name: String::from("other"),
		tone: SectionTone::Muted,
		hint: None,
		index: None,
	}
}

pub(crate) fn section_match(
	section: &SectionConfig,
	facts: &BTreeMap<String, String>,
	cell_state_map: &BTreeMap<String, CellState>,
) -> bool {
	section.when.is_empty()
		|| section
			.when
			.iter()
			.any(|condition| condition_match(condition, facts, cell_state_map))
}

fn condition_match(
	condition: &BTreeMap<String, WhenValue>,
	facts: &BTreeMap<String, String>,
	cell_state_map: &BTreeMap<String, CellState>,
) -> bool {
	condition.iter().all(|(key, expected)| {
		cell_state_map
			.get(key)
			.copied()
			.unwrap_or_default()
			.is_matchable()
			&& facts
				.get(key)
				.is_some_and(|actual| when_value_matches(actual, expected))
	})
}

fn when_value_matches(actual: &str, expected: &WhenValue) -> bool {
	match expected {
		WhenValue::One(value) => expected_matches(actual, value),
		WhenValue::Many(value_list) => value_list
			.iter()
			.any(|value| expected_matches(actual, value)),
	}
}

fn expected_matches(actual: &str, expected: &str) -> bool {
	if let Some(threshold) = expected.strip_prefix('>') {
		let Some(threshold) = threshold.parse::<u64>().ok() else {
			return false;
		};
		let Ok(actual) = actual.parse::<u64>() else {
			return false;
		};
		return actual > threshold;
	}
	actual == expected
}

pub(crate) const fn heading_tone(tone: ConfigTone) -> SectionTone {
	match tone {
		ConfigTone::Attention => SectionTone::Attention,
		ConfigTone::Active => SectionTone::Active,
		ConfigTone::Muted => SectionTone::Muted,
		ConfigTone::Good => SectionTone::Good,
		ConfigTone::Bad => SectionTone::Bad,
	}
}

fn pair(entries: &[(&str, &str)]) -> BTreeMap<String, WhenValue> {
	entries
		.iter()
		.map(|(key, value)| ((*key).to_owned(), WhenValue::One((*value).to_owned())))
		.collect()
}
