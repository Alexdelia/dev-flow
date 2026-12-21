use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};

use super::section::{group_rows, section_of};
use crate::board::SessionEntry;
use crate::leaf::section::Section;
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
	Row {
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
		fact_map: std::collections::BTreeMap::new(),
	}
}

#[test]
fn state_less_row_is_no_plan_data_before_any_session_or_user_wait() {
	let worktree = row(
		None,
		Some("user"),
		&[SessionStatus::Waiting, SessionStatus::Working],
	);
	assert_eq!(section_of(&worktree), Section::NoPlanData);
}

#[test]
fn motivational_priority_puts_user_and_waiting_before_working() {
	let user_wait = row(Some("/state"), Some("user"), &[SessionStatus::Working]);
	assert_eq!(section_of(&user_wait), Section::NeedsYou);
	let waiting_session = row(Some("/state"), Some("agent"), &[SessionStatus::Waiting]);
	assert_eq!(section_of(&waiting_session), Section::NeedsYou);
	let working = row(Some("/state"), Some("agent"), &[SessionStatus::Working]);
	assert_eq!(section_of(&working), Section::InMotion);
	let stalled = row(Some("/state"), Some("agent"), &[]);
	assert_eq!(section_of(&stalled), Section::Stalled);
}

#[test]
fn groups_keep_display_order_and_row_indices() {
	let row_list = vec![
		row(Some("/state"), Some("agent"), &[]),
		row(None, None, &[]),
		row(Some("/state"), Some("user"), &[]),
	];
	let group_list = group_rows(&row_list);
	assert_eq!(
		group_list,
		[
			(Section::NeedsYou, vec![2]),
			(Section::InMotion, vec![]),
			(Section::Stalled, vec![0]),
			(Section::NoPlanData, vec![1]),
		]
	);
}
