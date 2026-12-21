use std::fs;

use app::Exit;
use session::SessionStatus;

use crate::test_support::{
	BARE, NOW_SECOND, Sandbox, dev_with_feature, err, list_with_state, out, plain_repo, ran,
	state_root, write_progress, write_session,
};
use crate::view_command;

#[test]
fn pick_with_nothing_actionable_prints_short_message() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let _fixture = sandbox.bare("dev", &["main"]);
	let (exit, captured) = ran(&sandbox, &["--pick"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "nothing waiting or stalled\n");
}

#[test]
fn pick_jumps_waiting_session_by_activating_activity() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		Some("dev/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&cwd));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(out(&captured).contains("dev/feature-x"));
	assert_eq!(*sandbox.desktop.activate_call.borrow(), ["dev/feature-x"]);
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_waiting_session_without_activity_is_usage() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		None,
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&cwd));
	assert_eq!(exit, Exit::Usage);
	assert!(out(&captured).contains("dev/feature-x"));
	assert!(err(&captured).contains("1234567890abcdef"));
	assert!(err(&captured).contains("activity"));
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_opens_plain_repo_checkout_with_resume_plan() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"plain":{"layout":"plain"}}"#);
	let directory = plain_repo(&sandbox);
	write_progress(
		&sandbox,
		"plain",
		"feature",
		"goal: none\nrepo: plain\nbranch: feature/plain\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: work",
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(out(&captured).contains("plain/feature"));
	let state_folder = state_root(&sandbox).join("repo/plain/branch/feature");
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "plain/feature");
	assert_eq!(open[0].1, directory);
	assert_eq!(
		open[0].2,
		[format!("/resume-plan {}", state_folder.display())]
	);
}

#[test]
fn pick_opens_existing_bare_worktree_with_local_resume() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let directory = fixture.worktree("feature/x");
	let encoded = directory
		.to_string_lossy()
		.chars()
		.map(|character| {
			if character.is_ascii_alphanumeric() {
				character
			} else {
				'-'
			}
		})
		.collect::<String>();
	let projects = sandbox.home.join(".claude/projects").join(encoded);
	fs::create_dir_all(&projects).expect("projects");
	fs::write(projects.join("resume-id.jsonl"), "{}\n").expect("transcript");
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-x");
	assert_eq!(open[0].1, directory);
	assert_eq!(open[0].2, ["--resume", "resume-id"]);
}

#[test]
fn pick_opens_worktree_only_row_with_plain_claude() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let fixture = sandbox.bare("dev", &["main", "feature/orphan"]);
	let directory = fixture.worktree("feature/orphan");
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-orphan");
	assert_eq!(open[0].1, directory);
	assert_eq!(open[0].2.len(), 0);
}

#[test]
fn pick_adds_missing_bare_worktree_before_launching() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	write_progress(
		&sandbox,
		"dev",
		"feature-new",
		"goal: 3\nrepo: dev\nbranch: feature/new\nstatus: build\ntask: 0/2\nwait: agent\nupdated: 2026-12-10\nnext: start",
	);
	*sandbox.git.create_worktree.borrow_mut() = true;
	*sandbox.git.flake_nix.borrow_mut() = true;
	let directory = fixture.worktree("feature/new");
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&fixture.root));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let directory_text = directory.to_str().expect("utf8").to_owned();
	assert_eq!(
		sandbox.git.command_list(),
		[
			vec!["fetch", "--prune", "--quiet"],
			vec![
				"worktree",
				"add",
				"-b",
				"feature/new",
				&directory_text,
				"main"
			],
		]
	);
	assert_eq!(
		sandbox.direnv.call.borrow().as_slice(),
		std::slice::from_ref(&directory)
	);
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-new");
	assert_eq!(open[0].1, directory);
	let state_folder = state_root(&sandbox).join("repo/dev/branch/feature-new");
	assert_eq!(
		open[0].2,
		[format!("/resume-plan {}", state_folder.display())]
	);
}

#[test]
fn pick_add_failure_is_failure_and_launches_nothing() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	write_progress(
		&sandbox,
		"dev",
		"feature-new",
		"goal: 3\nrepo: dev\nbranch: feature/new\nstatus: build\ntask: 0/2\nwait: agent\nupdated: 2026-12-10\nnext: start",
	);
	sandbox
		.git
		.output
		.borrow_mut()
		.push_back(crate::test_support::FakeGit::failed("no remote"));
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&fixture.root));
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("cannot add worktree"));
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_default_branch_without_worktree_is_failure() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &[]);
	write_progress(
		&sandbox,
		"dev",
		"main-folder",
		"goal: 3\nrepo: dev\nbranch: main\nstatus: build\ntask: 0/2\nwait: agent\nupdated: 2026-12-10\nnext: start",
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&fixture.root));
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("no worktree for default branch main"));
	assert!(sandbox.desktop.open_call.borrow().is_empty());
}

#[test]
fn pick_desktop_failure_is_failure() {
	let sandbox = Sandbox::new();
	list_with_state(&sandbox, r#"{"plain":{"layout":"plain"}}"#);
	let directory = plain_repo(&sandbox);
	write_progress(
		&sandbox,
		"plain",
		"feature",
		"goal: none\nrepo: plain\nbranch: feature/plain\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: work",
	);
	*sandbox.desktop.operation_failure.borrow_mut() = Some(String::from("desktop down"));
	let (exit, captured) = ran(&sandbox, &["--pick"], Some(0), Some(&directory));
	assert_eq!(exit, Exit::Unavailable);
	assert!(err(&captured).contains("cannot open plain/feature"));
	assert!(err(&captured).contains("desktop down"));
}

#[test]
fn action_labels_name_branch_and_cwd_with_activity_and_age() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&cwd,
		Some("dev/feature-x"),
	);
	let list = repo_list::load(&sandbox.config_path).expect("list");
	let entries: Vec<view::SessionEntry> =
		session::read_all(&session::directory(&sandbox.runtime_dir))
			.expect("sessions")
			.into_iter()
			.map(|(id, record)| view::SessionEntry { id, record })
			.collect();
	let root = view::roots(&list)[0];
	let mut board = view::Board::load(&list, root, &entries).expect("board");
	view::fetch_slow(&list, root, &mut board, &sandbox.slow, &mut |_board| {});
	let label = view_command::action_label(&board.actions()[0], NOW_SECOND);
	assert!(label.contains("12345678"));
	assert!(label.contains("feature/x"));
	assert!(label.contains("dev/feature-x"));
	assert!(label.contains("2m"));
	let open_index = board
		.actions()
		.iter()
		.position(|action| matches!(action, view::Action::Open { .. }));
	assert!(open_index.is_none());
}
