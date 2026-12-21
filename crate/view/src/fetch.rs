use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use checkout::GitStep;
use repo_list::{RepoList, RootConfig};

use crate::board::Board;
use crate::fetch_apply::{apply_update, mark_missing_jobs_fresh};
use crate::flow;
use crate::git_fact;
use crate::job::{SlowJob, SlowUpdate, fetch_dependency, job_list};
use crate::row::Row;
use crate::slow_runner::SlowRunner;
use crate::status_command::{expand_command, first_line};

enum WorkJob {
	Fetch {
		repo: String,
		directory: Option<PathBuf>,
		timeout: Duration,
	},
	Git {
		row_index: usize,
		row: Box<Row>,
		needed: BTreeSet<String>,
		timeout: Duration,
	},
	Status {
		row_index: usize,
		argv: Vec<String>,
		directory: PathBuf,
		timeout_second: u64,
	},
}

pub fn fetch_slow(
	list: &RepoList,
	root: &RootConfig,
	board: &mut Board,
	slow: &dyn SlowRunner,
	on_update: &mut dyn FnMut(&Board),
) {
	let job_list_value = job_list(list, root, board);
	let git_key_set = git_fact::needed_key_set(root);
	let remote_key_set = flow::remote_key_set(root);
	mark_missing_jobs_fresh(board, &job_list_value, &git_key_set, &remote_key_set);
	let mut work_list = Vec::new();
	for job in &job_list_value {
		let Some(work_job) = build_work_job(job, list, board, &git_key_set) else {
			return;
		};
		work_list.push(Some(work_job));
	}
	let fetch_repo_index: BTreeMap<String, usize> = job_list_value
		.iter()
		.enumerate()
		.filter_map(|(index, job)| match job {
			SlowJob::Fetch { repo } => Some((repo.clone(), index)),
			_ => None,
		})
		.collect();
	let total = job_list_value.len();
	let max_parallel = root.fetch_parallel.max(1);
	let (sender, receiver) = mpsc::channel();
	let mut spawned = vec![false; total];
	let mut fetch_done = BTreeSet::new();
	let mut active = 0usize;
	let mut done_count = 0usize;
	thread::scope(|scope| {
		while done_count < total {
			for index in 0..total {
				if spawned.get(index).copied().unwrap_or(true) || active >= max_parallel {
					continue;
				}
				let ready = job_list_value
					.get(index)
					.is_some_and(|job| job_ready(job, board, &fetch_repo_index, &fetch_done));
				if !ready {
					continue;
				}
				let Some(work_job) = work_list.get_mut(index).and_then(Option::take) else {
					continue;
				};
				if let Some(flag) = spawned.get_mut(index) {
					*flag = true;
				}
				active += 1;
				let sender = sender.clone();
				let _ = scope.spawn(move || {
					let update = run_job(work_job, slow);
					let _ = sender.send((index, update));
				});
			}
			if done_count >= total {
				break;
			}
			let Ok((_index, update)) = receiver.recv() else {
				break;
			};
			active = active.saturating_sub(1);
			done_count += 1;
			let completed_fetch = match &update {
				SlowUpdate::Fetch { repo, .. } => Some(repo.clone()),
				_ => None,
			};
			apply_update(board, &update, &git_key_set, &remote_key_set);
			if let Some(repo) = completed_fetch {
				let _ = fetch_done.insert(repo);
			}
			on_update(board);
		}
	});
}

fn repo_timeout_second(list: &RepoList, repo: &str) -> u64 {
	list.repo(repo)
		.map_or(20, |config| config.status_timeout_second)
}

fn build_work_job(
	job: &SlowJob,
	list: &RepoList,
	board: &Board,
	git_key_set: &BTreeSet<String>,
) -> Option<WorkJob> {
	match job {
		SlowJob::Fetch { repo } => {
			let directory = board
				.row_list
				.iter()
				.find(|row| row.repo == *repo)
				.and_then(|row| row.directory.clone());
			Some(WorkJob::Fetch {
				repo: repo.clone(),
				directory,
				timeout: Duration::from_secs(repo_timeout_second(list, repo)),
			})
		}
		SlowJob::Git { row_index } => {
			let row = board.row_list.get(*row_index)?.clone();
			Some(WorkJob::Git {
				row_index: *row_index,
				timeout: Duration::from_secs(repo_timeout_second(list, &row.repo)),
				row: Box::new(row),
				needed: git_key_set.clone(),
			})
		}
		SlowJob::Status { row_index } => {
			let row = board.row_list.get(*row_index)?;
			let template = list
				.repo(&row.repo)
				.ok()
				.and_then(|config| config.status_command.clone())?;
			Some(WorkJob::Status {
				row_index: *row_index,
				argv: expand_command(&template, row),
				directory: row.directory.clone()?,
				timeout_second: repo_timeout_second(list, &row.repo),
			})
		}
	}
}

fn job_ready(
	job: &SlowJob,
	board: &Board,
	fetch_repo_index: &BTreeMap<String, usize>,
	fetch_done: &BTreeSet<String>,
) -> bool {
	match job {
		SlowJob::Fetch { .. } | SlowJob::Status { .. } => true,
		SlowJob::Git { .. } => fetch_dependency(job, board)
			.is_none_or(|repo| !fetch_repo_index.contains_key(repo) || fetch_done.contains(repo)),
	}
}

fn run_job(work_job: WorkJob, slow: &dyn SlowRunner) -> SlowUpdate {
	match work_job {
		WorkJob::Fetch {
			repo,
			directory,
			timeout,
		} => {
			let Some(directory) = directory else {
				return SlowUpdate::Fetch {
					repo,
					error: Some(String::from("no worktree directory")),
				};
			};
			let step = GitStep::bounded(
				&directory,
				"fetch",
				&["fetch", "--prune", "origin"],
				timeout,
			);
			let error = match slow.run(&step) {
				Ok(output) if output.passed => None,
				Ok(output) => Some(detail_line(&output.stderr, "git fetch failed")),
				Err(error) => Some(detail_line(&error.to_string(), "git fetch failed")),
			};
			SlowUpdate::Fetch { repo, error }
		}
		WorkJob::Git {
			row_index,
			row,
			needed,
			timeout,
		} => SlowUpdate::Git {
			row_index,
			facts: git_fact::row_facts(&row, slow, &needed, timeout),
		},
		WorkJob::Status {
			row_index,
			argv,
			directory,
			timeout_second,
		} => SlowUpdate::Status {
			row_index,
			result: slow.run_status(&argv, &directory, timeout_second),
		},
	}
}

fn detail_line(text: &str, fallback: &str) -> String {
	let line = first_line(text);
	if line.is_empty() {
		fallback.to_owned()
	} else {
		line
	}
}
