use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

use checkout::{Git, GitOutput, GitStep};
use repo_list::Layout;

use crate::board::Board;
use crate::cell_state::CellState;
use crate::fetch::fetch_slow;
use crate::fetch_script_test::{
	ScriptSlow, first_frame, git_failed, git_passed, list_with, run_fetch, status_ok,
};
use crate::row::Row;
use crate::slow_runner::{SlowRunner, StatusOutput};
use crate::test_support::Workspace;

fn row_with_directory(directory: Option<&str>) -> Row {
	Row {
		repo: String::from("dev"),
		folder: String::from("feature-x"),
		branch: String::from("feature/x"),
		goal: String::from("none"),
		goal_name: None,
		status: None,
		task: None,
		wait: None,
		updated: None,
		next: None,
		question_count: 0,
		usage: None,
		sessions: Vec::new(),
		stalled: true,
		directory: directory.map(PathBuf::from),
		state_folder: None,
		state_root: None,
		layout: Some(Layout::Bare),
		default_branch: String::from("main"),
		plan_present: false,
		fact_map: BTreeMap::new(),
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	}
}

#[test]
fn first_frame_has_all_slow_cells_fetching() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["status", "git.dirty", "remote.ci", "remote.pr"],
		r#"{"dev":{"layout":"bare","fetch":true,"status_command":["provider"]}}"#,
	);
	let board = first_frame(&list);
	assert_eq!(board.rows().len(), 1);
	let row = &board.rows()[0];
	for key in ["git.dirty", "remote.ci", "remote.pr"] {
		assert_eq!(
			row.cell_state_map.get(key),
			Some(&CellState::Fetching),
			"{key}"
		);
	}
	assert!(!row.fact_map.contains_key("git.dirty"));
	assert!(row.remote_map.is_empty());
	assert_eq!(row.detail_list, Vec::<String>::new());
}

#[test]
fn fetch_runs_once_before_repo_git_jobs() {
	let workspace = Workspace::new();
	let fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["git.dirty"],
		r#"{"dev":{"layout":"bare","fetch":true,"status_timeout_second":7}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		vec![Ok(git_passed("")), Ok(git_passed(" M a.rs\n?? b.rs\n"))],
		Vec::new(),
	);
	run_fetch(&list, &mut board, &slow);
	assert_eq!(
		slow.call_order(),
		["git fetch --prune origin", "git status --porcelain"]
	);
	let git_calls = slow.git_call_list();
	assert_eq!(git_calls.len(), 2);
	assert_eq!(git_calls[0].1, fixture.join("feature-x"));
	assert_eq!(git_calls[0].2, Some(Duration::from_secs(7)));
	assert_eq!(git_calls[1].1, fixture.join("feature-x"));
	assert_eq!(git_calls[1].2, Some(Duration::from_secs(7)));
	let row = &board.rows()[0];
	assert_eq!(row.fact_map.get("git.dirty").map(String::as_str), Some("2"));
	assert_eq!(row.cell_state_map.get("git.dirty"), Some(&CellState::Fresh));
}

#[test]
fn fetch_uses_first_row_with_a_directory() {
	let workspace = Workspace::new();
	let list = list_with(
		&workspace,
		&["git.dirty"],
		r#"{"dev":{"layout":"bare","fetch":true}}"#,
	);
	let mut board = Board {
		row_list: vec![
			row_with_directory(None),
			row_with_directory(Some("/work/feature-x")),
		],
		waiting_list: Vec::new(),
		action_list: Vec::new(),
		proposal_count: 0,
		section_list: Vec::new(),
		column_list: Vec::new(),
	};
	let slow = ScriptSlow::new(vec![Ok(git_passed("")), Ok(git_passed(""))], Vec::new());
	run_fetch(&list, &mut board, &slow);
	assert_eq!(
		slow.call_order(),
		["git fetch --prune origin", "git status --porcelain"]
	);
	assert_eq!(slow.git_call_list()[0].1, PathBuf::from("/work/feature-x"));
	assert_eq!(board.row_list[0].detail_list, Vec::<String>::new());
}

#[test]
fn fetch_failure_keeps_git_facts_and_adds_detail() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["git.dirty"],
		r#"{"dev":{"layout":"bare","fetch":true}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		vec![
			Ok(git_failed("network down\nsecond line")),
			Ok(git_passed(" M a.rs\n")),
		],
		Vec::new(),
	);
	run_fetch(&list, &mut board, &slow);
	assert_eq!(
		slow.call_order(),
		["git fetch --prune origin", "git status --porcelain"]
	);
	let row = &board.rows()[0];
	assert_eq!(row.fact_map.get("git.dirty").map(String::as_str), Some("1"));
	assert_eq!(row.cell_state_map.get("git.dirty"), Some(&CellState::Fresh));
	assert_eq!(row.detail_list, ["fetch failed: network down"]);
}

#[test]
fn fetch_false_makes_no_fetch_call() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(&workspace, &["git.dirty"], r#"{"dev":{"layout":"bare"}}"#);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(vec![Ok(git_passed(" M a.rs\n"))], Vec::new());
	run_fetch(&list, &mut board, &slow);
	assert_eq!(slow.call_order(), ["git status --porcelain"]);
	assert_eq!(
		board.rows()[0]
			.fact_map
			.get("git.dirty")
			.map(String::as_str),
		Some("1")
	);
}

#[test]
fn fetch_unit_reports_each_result_to_callback() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x", "feature/y"]);
	let list = list_with(
		&workspace,
		&["remote.ci"],
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		Vec::new(),
		vec![
			Ok(status_ok(
				r#"{"version":1,"field":{"ci":{"state":"ok","text":"green"}}}"#,
				"",
			)),
			Ok(status_ok(
				r#"{"version":1,"field":{"ci":{"state":"ok","text":"green"}}}"#,
				"",
			)),
		],
	);
	let mut fresh_count_list = Vec::new();
	fetch_slow(&list, &list.root[0], &mut board, &slow, &mut |seen| {
		let fresh_count = seen
			.rows()
			.iter()
			.filter(|row| row.cell_state_map.get("remote.ci") == Some(&CellState::Fresh))
			.count();
		fresh_count_list.push(fresh_count);
	});
	assert_eq!(fresh_count_list, [1, 2]);
	assert_eq!(slow.status_call_list().len(), 2);
}

struct ParallelState {
	active: usize,
	max_active: usize,
	call_count: usize,
}

struct ParallelSlow {
	state: Mutex<ParallelState>,
	barrier: Arc<Barrier>,
}

impl Git for ParallelSlow {
	fn run(&self, _step: &GitStep) -> io::Result<GitOutput> {
		Ok(GitOutput::default())
	}
}

impl SlowRunner for ParallelSlow {
	fn run_status(
		&self,
		_argv: &[String],
		_cwd: &Path,
		_timeout_second: u64,
	) -> io::Result<StatusOutput> {
		{
			let mut state = self.state.lock().expect("lock");
			state.active += 1;
			state.call_count += 1;
			state.max_active = state.max_active.max(state.active);
		}
		let _ = self.barrier.wait();
		{
			let mut state = self.state.lock().expect("lock");
			state.active -= 1;
		}
		Ok(StatusOutput {
			stdout: String::from(r#"{"version":1,"field":{}}"#),
			stderr: String::new(),
		})
	}
}

#[test]
fn max_fetch_parallel_jobs_run_at_once() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo(
		"dev",
		&["main", "feature/a", "feature/b", "feature/c", "feature/d"],
	);
	let list = list_with(
		&workspace,
		&["remote.ci"],
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ParallelSlow {
		state: Mutex::new(ParallelState {
			active: 0,
			max_active: 0,
			call_count: 0,
		}),
		barrier: Arc::new(Barrier::new(2)),
	};
	run_fetch(&list, &mut board, &slow);
	let state = slow.state.lock().expect("lock");
	assert_eq!(state.call_count, 4);
	assert_eq!(state.max_active, 2);
}
