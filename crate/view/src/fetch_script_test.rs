use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use checkout::{Git, GitOutput, GitStep};
use repo_list::RepoList;

use crate::board::Board;
use crate::fetch::fetch_slow;
use crate::slow_runner::{SlowRunner, StatusOutput};
use crate::test_support::Workspace;

pub(crate) struct ScriptState {
	git_output_list: VecDeque<io::Result<GitOutput>>,
	status_result_list: VecDeque<io::Result<StatusOutput>>,
	pub(crate) call_order: Vec<String>,
	pub(crate) git_call_list: Vec<(Vec<String>, PathBuf, Option<Duration>)>,
	pub(crate) status_call_list: Vec<(Vec<String>, PathBuf, u64)>,
}

pub(crate) struct ScriptSlow {
	state: Mutex<ScriptState>,
}

impl ScriptSlow {
	pub(crate) fn new(
		git_output_list: Vec<io::Result<GitOutput>>,
		status_result_list: Vec<io::Result<StatusOutput>>,
	) -> Self {
		Self {
			state: Mutex::new(ScriptState {
				git_output_list: git_output_list.into(),
				status_result_list: status_result_list.into(),
				call_order: Vec::new(),
				git_call_list: Vec::new(),
				status_call_list: Vec::new(),
			}),
		}
	}

	pub(crate) fn call_order(&self) -> Vec<String> {
		self.state.lock().expect("lock").call_order.clone()
	}

	pub(crate) fn git_call_list(&self) -> Vec<(Vec<String>, PathBuf, Option<Duration>)> {
		self.state.lock().expect("lock").git_call_list.clone()
	}

	pub(crate) fn status_call_list(&self) -> Vec<(Vec<String>, PathBuf, u64)> {
		self.state.lock().expect("lock").status_call_list.clone()
	}
}

impl Git for ScriptSlow {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		let mut state = self.state.lock().expect("lock");
		state
			.call_order
			.push(format!("git {}", step.argument.join(" ")));
		state
			.git_call_list
			.push((step.argument.clone(), step.directory.clone(), step.timeout));
		state
			.git_output_list
			.pop_front()
			.unwrap_or_else(|| Ok(GitOutput::default()))
	}
}

impl SlowRunner for ScriptSlow {
	fn run_status(
		&self,
		argv: &[String],
		cwd: &Path,
		timeout_second: u64,
	) -> io::Result<StatusOutput> {
		let mut state = self.state.lock().expect("lock");
		state.call_order.push(format!("status {}", argv.join(" ")));
		state
			.status_call_list
			.push((argv.to_vec(), cwd.to_path_buf(), timeout_second));
		state
			.status_result_list
			.pop_front()
			.unwrap_or_else(|| Ok(StatusOutput::default()))
	}
}

pub(crate) fn git_passed(stdout: &str) -> io::Result<GitOutput> {
	Ok(GitOutput {
		passed: true,
		stdout: stdout.to_owned(),
		stderr: String::new(),
	})
}

pub(crate) fn git_failed(stderr: &str) -> io::Result<GitOutput> {
	Ok(GitOutput {
		passed: false,
		stdout: String::new(),
		stderr: stderr.to_owned(),
	})
}

pub(crate) fn status_ok(stdout: &str, stderr: &str) -> io::Result<StatusOutput> {
	Ok(StatusOutput {
		stdout: stdout.to_owned(),
		stderr: stderr.to_owned(),
	})
}

pub(crate) fn list_with(workspace: &Workspace, column_list: &[&str], repo_json: &str) -> RepoList {
	let columns: Vec<String> = column_list.iter().map(|key| format!("\"{key}\"")).collect();
	let text = format!(
		r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":null,"fetch_parallel":2,"column":[{}]}}],"repo":{repo_json}}}"#,
		workspace.p_root.display(),
		columns.join(",")
	);
	RepoList::parse(&text).expect("list")
}

pub(crate) fn first_frame(list: &RepoList) -> Board {
	Board::load(list, &list.root[0], &[]).expect("board")
}

pub(crate) fn run_fetch(list: &RepoList, board: &mut Board, slow: &dyn SlowRunner) {
	fetch_slow(list, &list.root[0], board, slow, &mut |_board| {});
}
