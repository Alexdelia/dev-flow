use std::path::PathBuf;

use crate::record::{SessionEvent, SessionRecord, SessionStatus, apply};

fn record(status: SessionStatus, activity: Option<&str>) -> SessionRecord {
	SessionRecord {
		cwd: PathBuf::from("/work/old"),
		status,
		time: 10,
		activity: activity.map(str::to_owned),
	}
}

#[test]
fn start_overwrites_record_and_sets_activity() {
	let old = record(SessionStatus::Waiting, Some("old"));
	let event = SessionEvent::Start {
		cwd: PathBuf::from("/work/new"),
		time: 20,
		activity: Some(String::from("branch-120000")),
	};
	assert_eq!(
		apply(Some(&old), &event),
		Some(SessionRecord {
			cwd: PathBuf::from("/work/new"),
			status: SessionStatus::Working,
			time: 20,
			activity: Some(String::from("branch-120000")),
		})
	);
}

#[test]
fn prompt_sets_working_and_preserves_activity() {
	let old = record(SessionStatus::Waiting, Some("act"));
	let event = SessionEvent::Prompt {
		cwd: PathBuf::from("/work/branch"),
		time: 21,
	};
	assert_eq!(
		apply(Some(&old), &event),
		Some(SessionRecord {
			cwd: PathBuf::from("/work/branch"),
			status: SessionStatus::Working,
			time: 21,
			activity: Some(String::from("act")),
		})
	);
}

#[test]
fn waiting_sets_waiting_and_preserves_activity() {
	let old = record(SessionStatus::Working, Some("act"));
	let event = SessionEvent::Waiting {
		cwd: PathBuf::from("/work/branch"),
		time: 22,
	};
	assert_eq!(
		apply(Some(&old), &event),
		Some(SessionRecord {
			cwd: PathBuf::from("/work/branch"),
			status: SessionStatus::Waiting,
			time: 22,
			activity: Some(String::from("act")),
		})
	);
}

#[test]
fn cwd_updates_path_and_preserves_status_and_activity() {
	let old = record(SessionStatus::Waiting, Some("act"));
	let event = SessionEvent::Cwd {
		cwd: PathBuf::from("/work/other"),
		time: 23,
	};
	assert_eq!(
		apply(Some(&old), &event),
		Some(SessionRecord {
			cwd: PathBuf::from("/work/other"),
			status: SessionStatus::Waiting,
			time: 23,
			activity: Some(String::from("act")),
		})
	);
}

#[test]
fn missing_record_creates_with_null_activity() {
	let prompt = SessionEvent::Prompt {
		cwd: PathBuf::from("/work/new"),
		time: 24,
	};
	assert_eq!(
		apply(None, &prompt),
		Some(SessionRecord {
			cwd: PathBuf::from("/work/new"),
			status: SessionStatus::Working,
			time: 24,
			activity: None,
		})
	);
	let cwd = SessionEvent::Cwd {
		cwd: PathBuf::from("/work/new"),
		time: 25,
	};
	assert_eq!(
		apply(None, &cwd),
		Some(SessionRecord {
			cwd: PathBuf::from("/work/new"),
			status: SessionStatus::Working,
			time: 25,
			activity: None,
		})
	);
}

#[test]
fn end_removes_record() {
	assert_eq!(
		apply(
			Some(&record(SessionStatus::Working, None)),
			&SessionEvent::End
		),
		None
	);
	assert_eq!(apply(None, &SessionEvent::End), None);
}

#[test]
fn record_json_uses_lowercase_status_and_null_activity() {
	let value = serde_json::to_value(record(SessionStatus::Waiting, None)).expect("json");
	assert_eq!(value["status"], "waiting");
	assert_eq!(value["activity"], serde_json::Value::Null);
	assert_eq!(value["cwd"], "/work/old");
}
