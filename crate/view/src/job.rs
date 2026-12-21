use std::io;

use repo_list::{Layout, RepoList, RootConfig};

use crate::board::Board;
use crate::git_fact::{self, GitFacts};
use crate::slow_runner::StatusOutput;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SlowJob {
	Fetch { repo: String },
	Git { row_index: usize },
	Status { row_index: usize },
}

#[derive(Debug)]
pub(crate) enum SlowUpdate {
	Fetch {
		repo: String,
		error: Option<String>,
	},
	Git {
		row_index: usize,
		facts: GitFacts,
	},
	Status {
		row_index: usize,
		result: io::Result<StatusOutput>,
	},
}

pub(crate) fn job_list(list: &RepoList, root: &RootConfig, board: &Board) -> Vec<SlowJob> {
	let needed = git_fact::needed_key_set(root);
	let row_repo_set: std::collections::BTreeSet<&str> =
		board.row_list.iter().map(|row| row.repo.as_str()).collect();
	let mut job_list = Vec::new();
	for (repo, config) in &list.repo {
		if config.fetch && row_repo_set.contains(repo.as_str()) {
			job_list.push(SlowJob::Fetch { repo: repo.clone() });
		}
	}
	for (row_index, row) in board.row_list.iter().enumerate() {
		let Some(_directory) = row.directory.as_deref() else {
			continue;
		};
		if row.layout == Some(Layout::Bare) && !needed.is_empty() {
			job_list.push(SlowJob::Git { row_index });
		}
		let has_status = list
			.repo(&row.repo)
			.is_ok_and(|config| config.status_command.is_some());
		if has_status {
			job_list.push(SlowJob::Status { row_index });
		}
	}
	job_list
}

pub(crate) fn fetch_dependency<'a>(job: &SlowJob, board: &'a Board) -> Option<&'a str> {
	let SlowJob::Git { row_index } = job else {
		return None;
	};
	board.row_list.get(*row_index).map(|row| row.repo.as_str())
}
