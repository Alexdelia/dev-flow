use std::fs;

use repo_list::RepoList;
use session::SessionStatus;

use crate::test_support::{FakeSlow, Workspace, board_for, load_board, session, write_progress};

#[test]
fn owning_state_root_controls_usage_and_names() {
	let workspace = Workspace::new();
	write_progress(
		&workspace.state_one,
		"other",
		"slug",
		"---\ngoal: 9\nrepo: other\nstatus: build\nwait: none\nupdated: 2026-12-01\n---\n",
	);
	write_progress(
		&workspace.state_two,
		"other",
		"slug",
		"---\ngoal: 9\nrepo: other\nstatus: build\nwait: none\nupdated: 2026-12-01\n---\n",
	);
	for (state, plan, tokens) in [
		(&workspace.state_one, "other/slug", 1),
		(&workspace.state_two, "other/slug", 2),
	] {
		fs::create_dir_all(state.join("usage/other")).expect("usage dir");
		fs::write(
			state.join("usage/other/file.jsonl"),
			format!(
				"{{\"plan\":\"{plan}\",\"input_tokens\":{tokens},\"wall_ms\":0,\"cost_usd\":0}}\n"
			),
		)
		.expect("usage");
	}
	fs::write(
		workspace.state_one.join("goal.md"),
		"## Sub-goal\n\n9. first name\n",
	)
	.expect("goal one");
	fs::write(
		workspace.state_two.join("goal.md"),
		"## Sub-goal\n\n9. second name\n",
	)
	.expect("goal two");
	fs::create_dir_all(workspace.state_one.join("proposal")).expect("proposal one");
	fs::write(workspace.state_one.join("proposal/a.md"), "a").expect("a");
	fs::create_dir_all(workspace.state_two.join("proposal")).expect("proposal two");
	fs::write(workspace.state_two.join("proposal/b.md"), "b").expect("b");
	fs::write(workspace.state_two.join("proposal/c.md"), "c").expect("c");

	let board = board_for(&workspace, "p", &[]);
	assert_eq!(board.proposal_count, 1);
	assert_eq!(board.rows().len(), 1);
	let usage: Vec<String> = board
		.rows()
		.iter()
		.filter_map(|row| row.usage.clone())
		.collect();
	assert_eq!(usage, ["usage 1 tok  0.0 min"]);
	let names: Vec<Option<&str>> = board
		.rows()
		.iter()
		.map(|row| row.goal_name.as_deref())
		.collect();
	assert_eq!(names, [Some("first name")]);

	let other = board_for(&workspace, "unused", &[]);
	assert_eq!(other.proposal_count, 2);
	assert_eq!(other.rows().len(), 1);
	let usage: Vec<String> = other
		.rows()
		.iter()
		.filter_map(|row| row.usage.clone())
		.collect();
	assert_eq!(usage, ["usage 2 tok  0.0 min"]);
	let names: Vec<Option<&str>> = other
		.rows()
		.iter()
		.map(|row| row.goal_name.as_deref())
		.collect();
	assert_eq!(names, [Some("second name")]);
}

fn worktree_plan_list(workspace: &Workspace) -> RepoList {
	let text = format!(
		r#"{{"version":1,"root":[{{"name":"dev","path":"{}","state_root":null,"plan":{{"source":"worktree","progress_file":"{{folder}}-PROGRESS.md","question_file":"{{folder}}-QUESTION.md"}}}}],"repo":{{"work":{{"layout":"bare"}}}}}}"#,
		workspace.p_root.display()
	);
	RepoList::parse(&text).expect("list")
}

#[test]
fn worktree_plan_source_reads_progress_file() {
	let workspace = Workspace::new();
	let fixture = workspace.bare_repo("work", &["main", "feature/x"]);
	let worktree = fixture.join("feature-x");
	fs::write(
		worktree.join("feature-x-PROGRESS.md"),
		"---\nstatus: build\ntask: 1/2\nwait: user\nupdated: 2026-12-10\nnext: link\n---\n",
	)
	.expect("progress");
	fs::write(worktree.join("feature-x-QUESTION.md"), "answer:\n").expect("question");
	let list = worktree_plan_list(&workspace);
	let slow = FakeSlow::default();
	let board = load_board(&list, "dev", &[], &slow);
	assert_eq!(board.rows().len(), 1);
	let row = &board.rows()[0];
	assert_eq!(row.folder, "feature-x");
	assert_eq!(row.branch, "feature/x");
	assert_eq!(row.status.as_deref(), Some("build"));
	assert_eq!(row.task.as_deref(), Some("1/2"));
	assert_eq!(row.wait.as_deref(), Some("user"));
	assert_eq!(row.next.as_deref(), Some("link"));
	assert_eq!(row.goal, "none");
	assert_eq!(row.question_count, 1);
	assert!(row.plan_present);
	assert_eq!(
		row.fact_map.get("plan").map(String::as_str),
		Some("present")
	);
}

#[test]
fn missing_worktree_progress_is_no_plan_data() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("work", &["main", "feature/x"]);
	let list = worktree_plan_list(&workspace);
	let slow = FakeSlow::default();
	let board = load_board(&list, "dev", &[], &slow);
	assert_eq!(board.rows().len(), 1);
	let row = &board.rows()[0];
	assert!(!row.plan_present);
	assert_eq!(row.status, None);
	assert_eq!(row.question_count, 0);
	assert_eq!(
		row.fact_map.get("plan").map(String::as_str),
		Some("missing")
	);
}

#[test]
fn missing_question_file_has_zero_questions() {
	let workspace = Workspace::new();
	let fixture = workspace.bare_repo("work", &["main", "feature/x"]);
	let worktree = fixture.join("feature-x");
	fs::write(
		worktree.join("feature-x-PROGRESS.md"),
		"---\nstatus: build\n---\n",
	)
	.expect("progress");
	let list = worktree_plan_list(&workspace);
	let slow = FakeSlow::default();
	let board = load_board(&list, "dev", &[], &slow);
	assert_eq!(board.rows().len(), 1);
	let row = &board.rows()[0];
	assert!(row.plan_present);
	assert_eq!(row.status.as_deref(), Some("build"));
	assert_eq!(row.question_count, 0);
	assert_eq!(row.fact_map.get("question").map(String::as_str), Some("0"));
}

fn two_root_list(workspace: &Workspace) -> RepoList {
	let text = format!(
		r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":"{}","default":true}},{{"name":"unused","path":"{}","state_root":"{}"}}],"repo":{{"other":{{"layout":"plain"}}}}}}"#,
		workspace.p_root.display(),
		workspace.state_one.display(),
		workspace.unused_root.display(),
		workspace.state_two.display()
	);
	RepoList::parse(&text).expect("list")
}

#[test]
fn waiting_session_of_another_root_is_hidden() {
	let workspace = Workspace::new();
	let directory = Workspace::plain_repo_in(&workspace.unused_root, "other", "feature/other");
	write_progress(
		&workspace.state_two,
		"other",
		"other",
		"---\ngoal: none\nrepo: other\nbranch: feature/other\nstatus: build\nwait: none\nupdated: 2026-12-10\n---\n",
	);
	let sessions = vec![session(
		"s-other",
		SessionStatus::Waiting,
		&directory,
		Some("other/other"),
	)];
	let list = two_root_list(&workspace);
	let slow = FakeSlow::default();
	let board = load_board(&list, "p", &sessions, &slow);
	assert_eq!(board.rows(), []);
	assert_eq!(board.waiting_list.as_slice(), []);
	assert_eq!(board.action_list.as_slice(), []);

	let unused = load_board(&list, "unused", &sessions, &slow);
	assert_eq!(unused.rows().len(), 1);
	assert_eq!(unused.rows()[0].sessions.len(), 1);
	assert_eq!(unused.waiting_list.as_slice(), []);
}

#[test]
fn footer_waiting_session_shows_on_every_board() {
	let workspace = Workspace::new();
	let elsewhere = workspace.temp.path().join("elsewhere");
	fs::create_dir_all(&elsewhere).expect("elsewhere");
	let sessions = vec![session("s-free", SessionStatus::Waiting, &elsewhere, None)];
	let list = two_root_list(&workspace);
	let slow = FakeSlow::default();
	let board = load_board(&list, "p", &sessions, &slow);
	assert_eq!(board.waiting_list.len(), 1);
	assert_eq!(board.waiting_list[0].id, "s-free");
	let other = load_board(&list, "unused", &sessions, &slow);
	assert_eq!(other.waiting_list.len(), 1);
	assert_eq!(other.waiting_list[0].id, "s-free");
}
