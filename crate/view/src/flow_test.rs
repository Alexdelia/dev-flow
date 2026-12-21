use std::collections::BTreeMap;

use repo_list::{SectionConfig, SectionTone as ConfigTone, WhenValue};

use crate::cell_state::CellState;
use crate::flow::{
	ResolvedSection, default_column_list, default_section_list, resolve_section, section_match,
};
use crate::leaf::section::SectionTone;

fn section_match_fresh(section: &SectionConfig, facts: &BTreeMap<String, String>) -> bool {
	section_match(section, facts, &BTreeMap::new())
}

fn resolve_section_fresh(
	section_list: &[SectionConfig],
	facts: &BTreeMap<String, String>,
) -> ResolvedSection {
	resolve_section(section_list, facts, &BTreeMap::new())
}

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
	assert!(section_match_fresh(
		&section,
		&facts(&[("plan", "present"), ("wait", "user")])
	));
	assert!(!section_match_fresh(
		&section,
		&facts(&[("plan", "present"), ("wait", "agent")])
	));
	assert!(section_match_fresh(
		&section,
		&facts(&[("status", "review")])
	));
	assert!(!section_match_fresh(
		&section,
		&facts(&[("status", "plan")])
	));
	assert!(!section_match_fresh(
		&section,
		&facts(&[("plan", "present")])
	));
}

#[test]
fn empty_when_matches_every_row_including_empty_facts() {
	let section = section("all", ConfigTone::Muted, Vec::new());
	assert!(section_match_fresh(&section, &facts(&[])));
	assert!(section_match_fresh(
		&section,
		&facts(&[("plan", "missing")])
	));
}

#[test]
fn count_conditions_support_zero_and_greater_than_zero() {
	let dirty_section = section("dirty", ConfigTone::Bad, vec![one(&[("git.dirty", ">0")])]);
	assert!(section_match_fresh(
		&dirty_section,
		&facts(&[("git.dirty", "2")])
	));
	assert!(!section_match_fresh(
		&dirty_section,
		&facts(&[("git.dirty", "0")])
	));
	let clean_section = section("clean", ConfigTone::Good, vec![one(&[("git.dirty", "0")])]);
	assert!(section_match_fresh(
		&clean_section,
		&facts(&[("git.dirty", "0")])
	));
	assert!(!section_match_fresh(
		&clean_section,
		&facts(&[("git.dirty", "1")])
	));
	assert!(!section_match_fresh(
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
	let resolved = resolve_section_fresh(&list, &facts(&[("wait", "user")]));
	assert_eq!(resolved.name, "first");
	assert_eq!(resolved.tone, SectionTone::Attention);
	assert_eq!(resolved.index, Some(0));
	let other = resolve_section_fresh(&list, &facts(&[("wait", "agent")]));
	assert_eq!(other.name, "other");
	assert_eq!(other.tone, SectionTone::Muted);
	assert_eq!(other.index, None);
}

fn state_map(entries: &[(&str, CellState)]) -> BTreeMap<String, CellState> {
	entries
		.iter()
		.map(|(key, state)| ((*key).to_owned(), *state))
		.collect()
}

#[test]
fn fetching_and_failed_facts_match_no_section() {
	let section = section(
		"wait",
		ConfigTone::Attention,
		vec![one(&[("wait", "user")])],
	);
	let fact_map = facts(&[("wait", "user")]);
	assert!(section_match(
		&section,
		&fact_map,
		&state_map(&[("wait", CellState::Fresh)])
	));
	assert!(!section_match(
		&section,
		&fact_map,
		&state_map(&[("wait", CellState::Fetching)])
	));
	assert!(!section_match(
		&section,
		&fact_map,
		&state_map(&[("wait", CellState::Failed)])
	));
	assert!(
		!resolve_section(
			&[section.clone()],
			&fact_map,
			&state_map(&[("wait", CellState::Fetching)])
		)
		.index
		.is_some()
	);
}

#[test]
fn fresh_remote_state_matches_when() {
	let section = section("red", ConfigTone::Bad, vec![one(&[("remote.ci", "red")])]);
	let fact_map = facts(&[("remote.ci", "red")]);
	assert!(section_match(
		&section,
		&fact_map,
		&state_map(&[("remote.ci", CellState::Fresh)])
	));
	assert!(section_match(&section, &fact_map, &BTreeMap::new()));
}

#[test]
fn provider_state_failed_word_matches_like_any_state() {
	let section = section(
		"failed state",
		ConfigTone::Bad,
		vec![one(&[("remote.ci", "failed")])],
	);
	let fact_map = facts(&[("remote.ci", "failed")]);
	assert!(section_match(
		&section,
		&fact_map,
		&state_map(&[("remote.ci", CellState::Fresh)])
	));
}
