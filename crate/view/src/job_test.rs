use std::collections::BTreeMap;
use std::path::PathBuf;

use repo_list::{Layout, RepoList};

use crate::board::Board;
use crate::job::{SlowJob, fetch_dependency, job_list};
use crate::row::Row;

fn row(repo: &str, layout: Layout, directory: Option<&str>) -> Row {
	Row {
		repo: repo.to_owned(),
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
		layout: Some(layout),
		default_branch: String::from("main"),
		plan_present: false,
		fact_map: BTreeMap::new(),
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	}
}

fn make_board(row_list: Vec<Row>) -> Board {
	Board {
		row_list,
		waiting_list: Vec::new(),
		action_list: Vec::new(),
		proposal_count: 0,
		section_list: Vec::new(),
		column_list: Vec::new(),
	}
}

fn list() -> RepoList {
	let text = r#"{"version":1,"root":[{"name":"p","path":"/tmp","state_root":null,"column":["git.dirty","remote.ci"]}],"repo":{"dev":{"layout":"bare","fetch":true,"status_command":["provider","{branch}"]},"plain":{"layout":"plain"}}}"#;
	RepoList::parse(text).expect("list")
}

#[test]
fn job_set_has_fetch_git_and_status_only_for_applicable_rows() {
	let list = list();
	let root = &list.root[0];
	let board = make_board(vec![
		row("dev", Layout::Bare, Some("/work/dev-x")),
		row("dev", Layout::Bare, None),
		row("plain", Layout::Plain, Some("/work/plain")),
	]);
	let jobs = job_list(&list, root, &board);
	assert_eq!(
		jobs,
		[
			SlowJob::Fetch {
				repo: String::from("dev")
			},
			SlowJob::Git { row_index: 0 },
			SlowJob::Status { row_index: 0 },
		]
	);
	assert_eq!(fetch_dependency(&jobs[1], &board), Some("dev"));
	assert_eq!(fetch_dependency(&jobs[0], &board), None);
	assert_eq!(fetch_dependency(&jobs[2], &board), None);
}

#[test]
fn fetch_false_makes_no_fetch_job_and_unused_facts_make_no_git_job() {
	let text = r#"{"version":1,"root":[{"name":"p","path":"/tmp","state_root":null}],"repo":{"dev":{"layout":"bare"}}}"#;
	let list = RepoList::parse(text).expect("list");
	let board = make_board(vec![row("dev", Layout::Bare, Some("/work/dev-x"))]);
	assert_eq!(job_list(&list, &list.root[0], &board), []);

	let text = r#"{"version":1,"root":[{"name":"p","path":"/tmp","state_root":null,"column":["git.dirty"]}],"repo":{"dev":{"layout":"bare"}}}"#;
	let list = RepoList::parse(text).expect("list");
	let board = make_board(vec![row("dev", Layout::Bare, Some("/work/dev-x"))]);
	assert_eq!(
		job_list(&list, &list.root[0], &board),
		[SlowJob::Git { row_index: 0 }]
	);
}
