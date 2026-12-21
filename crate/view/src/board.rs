use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::PathBuf;

use repo_list::{RepoList, RootConfig};
use session::SessionRecord;

use crate::any_root::row_key_set;
use crate::associate::{Resolved, action_list, resolve_cwd};
use crate::cell_state::CellState;
use crate::fact::fact_map;
use crate::flow;
use crate::frontmatter::goal_names;
use crate::git_fact;
use crate::row::Row;
use crate::scan::{apply_worktree_plan, folder_rows, worktree_rows};
use crate::usage::{proposal_count, summary_map};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEntry {
	pub id: String,
	pub record: SessionRecord,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
	Jump {
		session: SessionEntry,
		branch: Option<String>,
	},
	Open {
		row: Box<Row>,
	},
}

#[derive(Debug)]
pub struct Board {
	pub(crate) row_list: Vec<Row>,
	pub(crate) waiting_list: Vec<SessionEntry>,
	pub(crate) action_list: Vec<Action>,
	pub(crate) proposal_count: usize,
	pub(crate) section_list: Vec<repo_list::SectionConfig>,
	pub(crate) column_list: Vec<String>,
}

impl Board {
	pub fn load(
		list: &RepoList,
		root: &RootConfig,
		session_list: &[SessionEntry],
	) -> io::Result<Self> {
		let state_root_list: BTreeSet<PathBuf> = root.state_root.iter().cloned().collect();
		let usage_by_root: BTreeMap<PathBuf, BTreeMap<String, String>> = state_root_list
			.iter()
			.map(|root| (root.clone(), summary_map(root)))
			.collect();
		let names_by_root: BTreeMap<PathBuf, BTreeMap<String, String>> = state_root_list
			.iter()
			.map(|root| {
				let names = fs::read_to_string(root.join("goal.md"))
					.map_or_else(|_| BTreeMap::new(), |text| goal_names(&text));
				(root.clone(), names)
			})
			.collect();
		let mut worktree_row_map = worktree_rows(list, &usage_by_root);
		apply_worktree_plan(root, &mut worktree_row_map);
		let folder_row_list = folder_rows(
			list,
			root,
			&usage_by_root,
			&names_by_root,
			&mut worktree_row_map,
		);
		let mut row_list: Vec<Row> = worktree_row_map
			.into_values()
			.filter(|row| {
				row.state_folder.is_some()
					|| list
						.root_for_repo(&row.repo)
						.is_ok_and(|matched| matched.name == root.name)
			})
			.chain(folder_row_list)
			.collect();
		apply_goal_names(&mut row_list, root, &names_by_root);
		let (resolved_list, any_associated, associated) =
			associate_sessions(list, &mut row_list, session_list);
		let slow_key_set: BTreeSet<String> = git_fact::needed_key_set(root)
			.union(&flow::remote_key_set(root))
			.cloned()
			.collect();
		for row in &mut row_list {
			row.sessions.sort_by(|left, right| left.id.cmp(&right.id));
			row.stalled = row.sessions.is_empty();
			row.fact_map = fact_map(row);
			row.cell_state_map = slow_key_set
				.iter()
				.map(|key| (key.clone(), CellState::Fetching))
				.collect();
			row.remote_map.clear();
			row.detail_list.clear();
		}
		row_list.sort_by(Row::compare_rows);
		let other_associated: Vec<bool> = any_associated
			.iter()
			.zip(&associated)
			.map(|(any, shown)| *any && !*shown)
			.collect();
		let action_list = action_list(
			session_list,
			&resolved_list,
			&associated,
			&other_associated,
			&row_list,
		);
		let waiting_list: Vec<SessionEntry> = session_list
			.iter()
			.zip(&any_associated)
			.filter(|(entry, is_associated)| {
				entry.record.status == session::SessionStatus::Waiting && !**is_associated
			})
			.map(|(entry, _)| entry.clone())
			.collect();
		let proposal_count = root.state_root.as_deref().map_or(0, proposal_count);
		Ok(Self {
			row_list,
			waiting_list,
			action_list,
			proposal_count,
			section_list: flow::section_list(root),
			column_list: flow::column_list(root),
		})
	}

	#[must_use]
	pub fn rows(&self) -> &[Row] {
		&self.row_list
	}

	#[must_use]
	pub fn actions(&self) -> &[Action] {
		&self.action_list
	}
}

fn associate_sessions(
	list: &RepoList,
	row_list: &mut [Row],
	session_list: &[SessionEntry],
) -> (Vec<Option<Resolved>>, Vec<bool>, Vec<bool>) {
	let resolved_list: Vec<Option<Resolved>> = session_list
		.iter()
		.map(|entry| resolve_cwd(list, &entry.record.cwd))
		.collect();
	let any_root_keys = row_key_set(list);
	let mut any_associated = vec![false; session_list.len()];
	for (index, resolved) in resolved_list.iter().enumerate() {
		if let Some(resolved) = resolved {
			any_associated[index] =
				any_root_keys.contains(&(resolved.repo.clone(), resolved.branch.clone()));
		}
	}
	let mut associated = vec![false; session_list.len()];
	for (index, (entry, resolved)) in session_list.iter().zip(&resolved_list).enumerate() {
		let Some(resolved) = resolved else {
			continue;
		};
		for row in row_list.iter_mut() {
			if row.repo == resolved.repo && row.branch == resolved.branch {
				row.sessions.push(entry.clone());
				associated[index] = true;
			}
		}
	}
	(resolved_list, any_associated, associated)
}

fn apply_goal_names(
	row_list: &mut [Row],
	root: &RootConfig,
	names_by_root: &BTreeMap<PathBuf, BTreeMap<String, String>>,
) {
	let Some(state_root) = root.state_root.as_deref() else {
		return;
	};
	let Some(names) = names_by_root.get(state_root) else {
		return;
	};
	for row in row_list {
		row.goal_name = (row.goal != "none")
			.then(|| names.get(&row.goal).cloned())
			.flatten();
	}
}
