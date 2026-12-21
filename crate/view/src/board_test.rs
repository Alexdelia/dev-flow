use std::fs;

use repo_list::Layout;
use session::SessionStatus;

use crate::board::{Action, Board};
use crate::test_support::{Workspace, board_for, session, write_progress};

#[test]
fn board_merges_rows_associates_sessions_and_orders_actions() {
	let workspace = Workspace::new();
	let dev = workspace.bare_repo("dev", &["main", "feature/x", "feature/orphan"]);
	let plain = workspace.plain_repo("plain", "feature/plain");
	let state = &workspace.state_one;
	fs::write(
		state.join("goal.md"),
		"## Sub-goal\n\n3. toolkit on cli-core, with more\n",
	)
	.expect("goal");
	write_progress(
		state,
		"dev",
		"feature-x",
		"---\ngoal: 3\nrepo: dev\nbranch: feature/x\nstatus: build\ntask: 1/2\nwait: user\nupdated: 2026-12-10\nnext: link\n---\n",
	);
	write_progress(
		state,
		"dev",
		"only-folder",
		"---\ngoal: 3\nrepo: dev\nstatus: spec\nwait: none\nupdated: 2026-12-09\nnext: plan\n---\n",
	);
	write_progress(
		state,
		"plain",
		"folder-a",
		"---\ngoal: 3\nrepo: plain\nbranch: feature/plain\nstatus: build\nwait: user\nupdated: 2026-12-11\nnext: a\n---\n",
	);
	write_progress(
		state,
		"plain",
		"folder-b",
		"---\ngoal: 3\nrepo: plain\nbranch: feature/plain\nstatus: review\nwait: none\nupdated: 2026-12-08\nnext: b\n---\n",
	);
	fs::create_dir_all(state.join("usage/dev")).expect("usage dir");
	fs::write(
		state.join("usage/dev/orphan.jsonl"),
		"{\"plan\":\"dev/feature-orphan\",\"input_tokens\":5,\"wall_ms\":60000,\"cost_usd\":0}\n",
	)
	.expect("usage");
	let folder_path = state.join("repo/dev/branch/feature-x");
	fs::write(folder_path.join("question.md"), "answer:\n").expect("question");
	fs::create_dir_all(state.join("proposal")).expect("proposal");
	fs::write(state.join("proposal/one.md"), "one").expect("proposal");

	let sessions = vec![
		session(
			"s-working",
			SessionStatus::Working,
			&dev.join("feature-x"),
			Some("dev/feature-x"),
		),
		session(
			"s-wait-row",
			SessionStatus::Waiting,
			&plain,
			Some("plain/folder-a"),
		),
		session(
			"s-wait-default",
			SessionStatus::Waiting,
			&dev.join("main"),
			Some("dev/main"),
		),
		session(
			"s-working-default",
			SessionStatus::Working,
			&dev.join("main"),
			Some("dev/main"),
		),
	];
	let board = board_for(&workspace, "p", &sessions);
	assert_merge_board(&board, &dev, &folder_path);
}

fn assert_merge_board(board: &Board, dev: &std::path::Path, folder_path: &std::path::Path) {
	assert_eq!(board.proposal_count, 1);
	assert_eq!(board.rows().len(), 5);

	let merged = board
		.rows()
		.iter()
		.find(|row| row.id() == "dev/feature-x")
		.expect("merged");
	assert_eq!(merged.branch, "feature/x");
	assert_eq!(merged.status.as_deref(), Some("build"));
	assert_eq!(merged.goal_name.as_deref(), Some("toolkit on cli-core"));
	assert_eq!(merged.question_count, 1);
	assert_eq!(
		merged.directory.as_deref(),
		Some(dev.join("feature-x").as_path())
	);
	assert_eq!(merged.state_folder.as_deref(), Some(folder_path));
	assert_eq!(merged.sessions.len(), 1);
	assert!(!merged.stalled);
	assert_eq!(
		merged.fact_map.get("plan").map(String::as_str),
		Some("present")
	);

	let orphan = board
		.rows()
		.iter()
		.find(|row| row.id() == "dev/feature-orphan")
		.expect("orphan");
	assert_eq!(orphan.goal, "none");
	assert_eq!(orphan.usage.as_deref(), Some("usage 5 tok  1.0 min"));
	assert_eq!(orphan.status, None);
	assert_eq!(orphan.layout, Some(Layout::Bare));
	assert!(orphan.stalled);

	let folder = board
		.rows()
		.iter()
		.find(|row| row.id() == "dev/only-folder")
		.expect("folder");
	assert_eq!(folder.layout, Some(Layout::Bare));
	assert_eq!(folder.directory, None);
	assert!(folder.stalled);

	for id in ["plain/folder-a", "plain/folder-b"] {
		let row = board
			.rows()
			.iter()
			.find(|row| row.id() == id)
			.expect("plain");
		assert_eq!(row.layout, Some(Layout::Plain));
		assert_eq!(row.sessions.len(), 1);
		assert_eq!(row.sessions[0].id, "s-wait-row");
		assert!(!row.stalled);
	}

	assert_eq!(board.waiting_list.len(), 1);
	assert_eq!(board.waiting_list[0].id, "s-wait-default");
	assert_eq!(board.action_list.len(), 3);
	match &board.action_list[0] {
		Action::Jump { session, branch } => {
			assert_eq!(session.id, "s-wait-row");
			assert_eq!(branch.as_deref(), Some("feature/plain"));
		}
		Action::Open { row } => panic!("expected jump, got open {}", row.id()),
	}
	for action in &board.action_list[1..] {
		match action {
			Action::Open { row } => assert!(row.stalled),
			Action::Jump { session, .. } => panic!("expected open, got jump {}", session.id),
		}
	}
}

#[test]
fn empty_list_and_sessions_yield_empty_board() {
	let workspace = Workspace::new();
	let board = board_for(&workspace, "p", &[]);
	assert_eq!(board.rows().len(), 0);
	assert_eq!(board.actions().len(), 0);
	assert_eq!(board.proposal_count, 0);
}
