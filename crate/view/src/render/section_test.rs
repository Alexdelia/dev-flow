use std::collections::BTreeMap;
use std::path::PathBuf;

use repo_list::{SectionConfig, SectionTone as ConfigTone, WhenValue};
use session::{SessionRecord, SessionStatus};

use super::section::group_rows;
use crate::board::SessionEntry;
use crate::flow::{default_section_list, resolve_section};
use crate::leaf::section::SectionTone;
use crate::row::Row;

fn row(state_folder: Option<&str>, wait: Option<&str>, status_list: &[SessionStatus]) -> Row {
	let sessions = status_list
		.iter()
		.enumerate()
		.map(|(index, status)| SessionEntry {
			id: format!("session-{index}"),
			record: SessionRecord {
				cwd: PathBuf::new(),
				status: *status,
				time: 0,
				activity: None,
			},
		})
		.collect();
	let mut row = Row {
		repo: String::from("dev"),
		folder: String::from("feature"),
		branch: String::from("feature"),
		goal: String::from("none"),
		goal_name: None,
		status: Some(String::from("build")),
		task: None,
		wait: wait.map(str::to_owned),
		updated: None,
		next: None,
		question_count: 0,
		usage: None,
		sessions,
		stalled: false,
		directory: None,
		state_folder: state_folder.map(PathBuf::from),
		state_root: None,
		layout: None,
		default_branch: String::from("main"),
		plan_present: state_folder.is_some(),
		fact_map: BTreeMap::new(),
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	};
	row.fact_map = crate::fact::fact_map(&row);
	row
}

fn section_name(row: &Row) -> String {
	resolve_section(&default_section_list(), &row.fact_map, &row.cell_state_map).name
}

#[test]
fn state_less_row_is_no_plan_data_before_any_session_or_user_wait() {
	let worktree = row(
		None,
		Some("user"),
		&[SessionStatus::Waiting, SessionStatus::Working],
	);
	assert_eq!(section_name(&worktree), "no plan data");
}

#[test]
fn motivational_priority_puts_user_and_waiting_before_working() {
	let user_wait = row(Some("/state"), Some("user"), &[SessionStatus::Working]);
	assert_eq!(section_name(&user_wait), "needs you");
	let waiting_session = row(Some("/state"), Some("agent"), &[SessionStatus::Waiting]);
	assert_eq!(section_name(&waiting_session), "needs you");
	let working = row(Some("/state"), Some("agent"), &[SessionStatus::Working]);
	assert_eq!(section_name(&working), "in motion");
	let stalled = row(Some("/state"), Some("agent"), &[]);
	assert_eq!(section_name(&stalled), "stalled");
}

#[test]
fn groups_keep_display_order_and_row_indices() {
	let row_list = vec![
		row(Some("/state"), Some("agent"), &[]),
		row(None, None, &[]),
		row(Some("/state"), Some("user"), &[]),
	];
	let group_list = group_rows(&row_list, &default_section_list());
	let summary: Vec<(&str, SectionTone, Vec<usize>)> = group_list
		.iter()
		.map(|group| {
			(
				group.name.as_str(),
				group.tone,
				group.row_index_list.clone(),
			)
		})
		.collect();
	assert_eq!(
		summary,
		[
			("needs you", SectionTone::Attention, vec![2]),
			("in motion", SectionTone::Active, vec![]),
			("stalled", SectionTone::Muted, vec![0]),
			("no plan data", SectionTone::Muted, vec![1]),
		]
	);
}

#[test]
fn implicit_other_is_added_only_when_rows_match_none() {
	let custom = vec![SectionConfig {
		name: String::from("user"),
		tone: ConfigTone::Attention,
		when: vec![BTreeMap::from([(
			String::from("wait"),
			WhenValue::One(String::from("user")),
		)])],
		hint: None,
	}];
	let unmatched = row(Some("/state"), Some("agent"), &[]);
	let matched = row(Some("/state"), Some("user"), &[]);
	let group_list = group_rows(&[unmatched, matched], &custom);
	assert_eq!(group_list.len(), 2);
	assert_eq!(group_list[0].name, "user");
	assert_eq!(group_list[0].row_index_list, [1]);
	assert_eq!(group_list[1].name, "other");
	assert_eq!(group_list[1].tone, SectionTone::Muted);
	assert_eq!(group_list[1].row_index_list, [0]);

	let matched_only = row(Some("/state"), Some("user"), &[]);
	let group_list = group_rows(&[matched_only], &custom);
	assert_eq!(group_list.len(), 1);
	assert_eq!(group_list[0].name, "user");
}
