use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
	Working,
	Waiting,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct SessionRecord {
	pub cwd: PathBuf,
	pub status: SessionStatus,
	pub time: i64,
	#[serde(default)]
	pub activity: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEvent {
	Start {
		cwd: PathBuf,
		time: i64,
		activity: Option<String>,
	},
	Prompt {
		cwd: PathBuf,
		time: i64,
	},
	Waiting {
		cwd: PathBuf,
		time: i64,
	},
	Cwd {
		cwd: PathBuf,
		time: i64,
	},
	End,
}

#[must_use]
pub fn apply(existing: Option<&SessionRecord>, event: &SessionEvent) -> Option<SessionRecord> {
	match event {
		SessionEvent::End => None,
		SessionEvent::Start {
			cwd,
			time,
			activity,
		} => Some(SessionRecord {
			cwd: cwd.clone(),
			status: SessionStatus::Working,
			time: *time,
			activity: activity.clone(),
		}),
		SessionEvent::Prompt { cwd, time } => Some(SessionRecord {
			cwd: cwd.clone(),
			status: SessionStatus::Working,
			time: *time,
			activity: existing.and_then(|record| record.activity.clone()),
		}),
		SessionEvent::Waiting { cwd, time } => Some(SessionRecord {
			cwd: cwd.clone(),
			status: SessionStatus::Waiting,
			time: *time,
			activity: existing.and_then(|record| record.activity.clone()),
		}),
		SessionEvent::Cwd { cwd, time } => Some(SessionRecord {
			cwd: cwd.clone(),
			status: existing.map_or(SessionStatus::Working, |record| record.status),
			time: *time,
			activity: existing.and_then(|record| record.activity.clone()),
		}),
	}
}
