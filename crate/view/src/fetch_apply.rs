use std::collections::BTreeSet;
use std::io;

use crate::board::Board;
use crate::cell_state::CellState;
use crate::git_fact::GitFacts;
use crate::job::{SlowJob, SlowUpdate};
use crate::provider::{ProviderReply, parse_provider};
use crate::row::Row;
use crate::slow_runner::StatusOutput;
use crate::status_command::{detail_line, first_line};

pub(crate) fn reset_slow(
	board: &mut Board,
	git_key_set: &BTreeSet<String>,
	remote_key_set: &BTreeSet<String>,
) {
	for row in &mut board.row_list {
		row.detail_list.clear();
		row.remote_map.clear();
		row.fact_map
			.retain(|key, _| !key.starts_with("git.") && !key.starts_with("remote."));
		row.cell_state_map.clear();
		for key in git_key_set.iter().chain(remote_key_set) {
			let _ = row.cell_state_map.insert(key.clone(), CellState::Fetching);
		}
	}
}

pub(crate) fn mark_missing_jobs_fresh(
	board: &mut Board,
	job_list_value: &[SlowJob],
	git_key_set: &BTreeSet<String>,
	remote_key_set: &BTreeSet<String>,
) {
	let git_row_set: BTreeSet<usize> = job_list_value
		.iter()
		.filter_map(|job| match job {
			SlowJob::Git { row_index } => Some(*row_index),
			_ => None,
		})
		.collect();
	let status_row_set: BTreeSet<usize> = job_list_value
		.iter()
		.filter_map(|job| match job {
			SlowJob::Status { row_index } => Some(*row_index),
			_ => None,
		})
		.collect();
	for (row_index, row) in board.row_list.iter_mut().enumerate() {
		if !git_row_set.contains(&row_index) {
			for key in git_key_set {
				let _ = row.cell_state_map.insert(key.clone(), CellState::Fresh);
			}
		}
		if !status_row_set.contains(&row_index) {
			for key in remote_key_set {
				let _ = row.cell_state_map.insert(key.clone(), CellState::Fresh);
			}
		}
	}
}

pub(crate) fn apply_update(
	board: &mut Board,
	update: &SlowUpdate,
	git_key_set: &BTreeSet<String>,
	remote_key_set: &BTreeSet<String>,
) {
	match update {
		SlowUpdate::Fetch { repo, error } => {
			if let Some(line) = error {
				let detail = format!("fetch failed: {line}");
				for row in &mut board.row_list {
					if row.repo == *repo {
						row.detail_list.push(detail.clone());
					}
				}
			}
		}
		SlowUpdate::Git { row_index, facts } => {
			if let Some(row) = board.row_list.get_mut(*row_index) {
				apply_git(row, facts, git_key_set);
			}
		}
		SlowUpdate::Status { row_index, result } => {
			if let Some(row) = board.row_list.get_mut(*row_index) {
				apply_status(row, result, remote_key_set);
			}
		}
	}
}

fn apply_git(row: &mut Row, facts: &GitFacts, git_key_set: &BTreeSet<String>) {
	for key in git_key_set {
		let state = if facts.failed_key_set.contains(key) {
			CellState::Failed
		} else {
			CellState::Fresh
		};
		let _ = row.cell_state_map.insert(key.clone(), state);
	}
	for (key, value) in &facts.value_map {
		let _ = row.fact_map.insert(key.clone(), value.clone());
	}
	for key in &facts.failed_key_set {
		let _ = row.fact_map.remove(key);
	}
}

fn apply_status(
	row: &mut Row,
	result: &io::Result<StatusOutput>,
	remote_key_set: &BTreeSet<String>,
) {
	match result {
		Ok(output) => match parse_provider(&output.stdout) {
			ProviderReply::Failed(parse_line) => {
				let stderr_line = first_line(&output.stderr);
				let detail = if stderr_line.is_empty() {
					parse_line
				} else {
					stderr_line
				};
				fail_remote(row, remote_key_set, &detail);
			}
			ProviderReply::Field(field_map) => {
				for key in remote_key_set {
					let _ = row.cell_state_map.insert(key.clone(), CellState::Fresh);
				}
				for (field_key, result) in field_map {
					let fact_key = format!("remote.{field_key}");
					match result {
						Ok(field) => {
							let _ = row.remote_map.insert(field_key.clone(), field.clone());
							let _ = row.fact_map.insert(fact_key.clone(), field.state);
							let _ = row.cell_state_map.insert(fact_key, CellState::Fresh);
						}
						Err(error) => {
							let _ = row.fact_map.remove(&fact_key);
							let _ = row.remote_map.remove(&field_key);
							let _ = row.cell_state_map.insert(fact_key, CellState::Failed);
							row.detail_list.push(format!("{field_key}: {error}"));
						}
					}
				}
			}
		},
		Err(error) => {
			let line = detail_line(&error.to_string(), "provider failed");
			fail_remote(row, remote_key_set, &line);
		}
	}
}

fn fail_remote(row: &mut Row, remote_key_set: &BTreeSet<String>, detail: &str) {
	for key in remote_key_set {
		let _ = row.cell_state_map.insert(key.clone(), CellState::Failed);
	}
	row.detail_list.push(detail.to_owned());
}
