use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::PathBuf;

use repo_list::RepoList;
use session::SessionRecord;

use crate::associate::{Resolved, action_list, resolve_cwd};
use crate::frontmatter::goal_names;
use crate::row::Row;
use crate::scan::{folder_rows, worktree_rows};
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
}

impl Board {
	pub fn load(list: &RepoList, session_list: &[SessionEntry]) -> io::Result<Self> {
		let state_root_list: BTreeSet<PathBuf> = list
			.root
			.iter()
			.filter_map(|root| root.state_root.clone())
			.collect();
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
		let folder_row_list = folder_rows(
			list,
			&state_root_list,
			&usage_by_root,
			&names_by_root,
			&mut worktree_row_map,
		);
		let mut row_list: Vec<Row> = worktree_row_map
			.into_values()
			.chain(folder_row_list)
			.collect();
		let resolved_list: Vec<Option<Resolved>> = session_list
			.iter()
			.map(|entry| resolve_cwd(list, &entry.record.cwd))
			.collect();
		let mut associated = vec![false; session_list.len()];
		for (index, (entry, resolved)) in session_list.iter().zip(&resolved_list).enumerate() {
			let Some(resolved) = resolved else {
				continue;
			};
			for row in &mut row_list {
				if row.repo == resolved.repo && row.branch == resolved.branch {
					row.sessions.push(entry.clone());
					associated[index] = true;
				}
			}
		}
		for row in &mut row_list {
			row.sessions.sort_by(|left, right| left.id.cmp(&right.id));
			row.stalled = row.sessions.is_empty();
		}
		row_list.sort_by(Row::compare_rows);
		let action_list = action_list(session_list, &resolved_list, &associated, &row_list);
		let waiting_list: Vec<SessionEntry> = session_list
			.iter()
			.zip(&associated)
			.filter(|(entry, is_associated)| {
				entry.record.status == session::SessionStatus::Waiting && !**is_associated
			})
			.map(|(entry, _)| entry.clone())
			.collect();
		let proposal_count = state_root_list
			.iter()
			.map(|root| proposal_count(root))
			.sum();
		Ok(Self {
			row_list,
			waiting_list,
			action_list,
			proposal_count,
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
