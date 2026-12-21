use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::PathBuf;

use repo_list::Layout;

use crate::board::SessionEntry;
use crate::cell_state::CellState;
use crate::provider::RemoteField;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	pub repo: String,
	pub folder: String,
	pub branch: String,
	pub goal: String,
	pub goal_name: Option<String>,
	pub status: Option<String>,
	pub task: Option<String>,
	pub wait: Option<String>,
	pub updated: Option<String>,
	pub next: Option<String>,
	pub question_count: usize,
	pub usage: Option<String>,
	pub sessions: Vec<SessionEntry>,
	pub stalled: bool,
	pub directory: Option<PathBuf>,
	pub state_folder: Option<PathBuf>,
	pub state_root: Option<PathBuf>,
	pub layout: Option<Layout>,
	pub default_branch: String,
	pub plan_present: bool,
	pub(crate) fact_map: BTreeMap<String, String>,
	pub(crate) cell_state_map: BTreeMap<String, CellState>,
	pub(crate) remote_map: BTreeMap<String, RemoteField>,
	pub(crate) detail_list: Vec<String>,
}

impl Row {
	pub(crate) fn id(&self) -> String {
		format!("{}/{}", self.repo, self.folder)
	}

	pub(crate) fn present(value: Option<&str>) -> &str {
		value.unwrap_or("?")
	}

	pub(crate) fn compare_rows(left: &Self, right: &Self) -> Ordering {
		goal_order(&left.goal)
			.cmp(&goal_order(&right.goal))
			.then_with(|| left.goal.cmp(&right.goal))
			.then_with(|| left.goal_name.cmp(&right.goal_name))
			.then_with(|| wait_order(left.wait.as_deref()).cmp(&wait_order(right.wait.as_deref())))
			.then_with(|| {
				Self::present(right.updated.as_deref()).cmp(Self::present(left.updated.as_deref()))
			})
			.then_with(|| left.id().cmp(&right.id()))
	}
}

fn goal_order(goal: &str) -> u128 {
	if goal == "none" {
		return 1_000_000;
	}
	if !goal.is_empty() && goal.bytes().all(|byte| byte.is_ascii_digit()) {
		return goal.parse().unwrap_or(999_999);
	}
	999_999
}

fn wait_order(wait: Option<&str>) -> u8 {
	u8::from(wait != Some("user"))
}
