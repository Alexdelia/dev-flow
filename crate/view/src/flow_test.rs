use std::collections::BTreeMap;

use repo_list::{SectionConfig, SectionTone as ConfigTone, WhenValue};

use crate::flow::{default_column_list, default_section_list, resolve_section, section_match};
use crate::leaf::section::SectionTone;

fn facts(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
	entries
		.iter()
		.map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
		.collect()
}

fn section(name: &str, tone: ConfigTone, when: Vec<BTreeMap<String, WhenValue>>) -> SectionConfig {
	SectionConfig {
		name: name.to_owned(),
		tone,
		when,
		hint: None,
	}
}

fn one(entries: &[(&str, &str)]) -> BTreeMap<String, WhenValue> {
	entries
		.iter()
		.map(|(key, value)| ((*key).to_owned(), WhenValue::One((*value).to_owned())))
		.collect()
}

#[test]
fn default_columns_match_the_existing_board() {
	assert_eq!(
		default_column_list(),
		["status", "task", "updated", "question", "goal", "next"]
	);
}

#[test]
fn default_sections_match_the_existing_four_sections() {
	let list = default_section_list();
	let names: Vec<&str> = list.iter().map(|section| section.name.as_str()).collect();
	assert_eq!(names, ["needs you", "in motion", "stalled", "no plan data"]);
	let tones: Vec<ConfigTone> = list.iter().map(|section| section.tone).collect();
	assert_eq!(
		tones,
		[
			ConfigTone::Attention,
			ConfigTone::Active,
			ConfigTone::Muted,
			ConfigTone::Muted,
		]
	);
	assert_eq!(
		list[0].when,
		[
			one(&[("plan", "present"), ("wait", "user")]),
			one(&[("plan", "present"), ("session", "waiting")]),
		]
	);
	assert_eq!(
		list[1].when,
		[one(&[("plan", "present"), ("session", "working")])]
	);
	assert_eq!(list[2].when, [one(&[("plan", "present")])]);
	assert_eq!(list[3].when, Vec::<BTreeMap<String, WhenValue>>::new());
	assert!(list.iter().all(|section| section.hint.is_none()));
}

#[test]
fn section_match_any_object_all_keys_and_list_any() {
	let section = section(
		"work",
		ConfigTone::Active,
		vec![
			one(&[("plan", "present"), ("wait", "user")]),
			BTreeMap::from([(
				String::from("status"),
				WhenValue::Many(vec![String::from("build"), String::from("review")]),
			)]),
		],
	);
	assert!(section_match(
		&section,
		&facts(&[("plan", "present"), ("wait", "user")])
	));
	assert!(!section_match(
		&section,
		&facts(&[("plan", "present"), ("wait", "agent")])
	));
	assert!(section_match(&section, &facts(&[("status", "review")])));
	assert!(!section_match(&section, &facts(&[("status", "plan")])));
	assert!(!section_match(&section, &facts(&[("plan", "present")])));
}

#[test]
fn empty_when_matches_every_row_including_empty_facts() {
	let section = section("all", ConfigTone::Muted, Vec::new());
	assert!(section_match(&section, &facts(&[])));
	assert!(section_match(&section, &facts(&[("plan", "missing")])));
}

#[test]
fn count_conditions_support_zero_and_greater_than_zero() {
	let dirty_section = section("dirty", ConfigTone::Bad, vec![one(&[("git.dirty", ">0")])]);
	assert!(section_match(&dirty_section, &facts(&[("git.dirty", "2")])));
	assert!(!section_match(
		&dirty_section,
		&facts(&[("git.dirty", "0")])
	));
	let clean_section = section("clean", ConfigTone::Good, vec![one(&[("git.dirty", "0")])]);
	assert!(section_match(&clean_section, &facts(&[("git.dirty", "0")])));
	assert!(!section_match(
		&clean_section,
		&facts(&[("git.dirty", "1")])
	));
	assert!(!section_match(
		&dirty_section,
		&facts(&[("git.dirty", "-")])
	));
}

#[test]
fn resolve_section_takes_the_first_match_else_muted_other() {
	let list = [
		section(
			"first",
			ConfigTone::Attention,
			vec![one(&[("wait", "user")])],
		),
		section("second", ConfigTone::Good, vec![one(&[("wait", "user")])]),
	];
	let resolved = resolve_section(&list, &facts(&[("wait", "user")]));
	assert_eq!(resolved.name, "first");
	assert_eq!(resolved.tone, SectionTone::Attention);
	assert_eq!(resolved.index, Some(0));
	let other = resolve_section(&list, &facts(&[("wait", "agent")]));
	assert_eq!(other.name, "other");
	assert_eq!(other.tone, SectionTone::Muted);
	assert_eq!(other.index, None);
}
