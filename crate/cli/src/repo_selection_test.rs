use std::fs;

use app::Exit;

use crate::repo_selection::{RepoArg, selected, selected_at, selected_checkout};
use crate::test_support::Sandbox;

fn repo_arg(name: Option<&str>) -> RepoArg {
	RepoArg {
		repo: name.map(str::to_owned),
	}
}

#[test]
fn the_cwd_selects_its_repo() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, Some(&fixture.worktree("main")));
	let found = selected(&session, &repo_arg(None)).expect("selected");
	assert_eq!(found.name, "dev");
	assert_eq!(found.directory, fixture.root);
	assert_eq!(found.config.default_branch, "main");
}

#[test]
fn selected_at_uses_the_given_cwd() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let fixture = sandbox.bare("dev", &["main"]);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, None);
	let found =
		selected_at(&session, &repo_arg(None), Some(&fixture.worktree("main"))).expect("selected");
	assert_eq!(found.name, "dev");
}

#[test]
fn an_explicit_repo_wins_over_the_cwd() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let _fixture = sandbox.bare("dev", &["main"]);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, None);
	let found = selected(&session, &repo_arg(Some("dev"))).expect("selected");
	assert_eq!(found.name, "dev");
}

#[test]
fn a_cwd_outside_every_root_is_usage() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let _fixture = sandbox.bare("dev", &["main"]);
	let outside = sandbox.dir.path().join("outside");
	fs::create_dir_all(&outside).expect("outside");
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, Some(&outside));
	let error = selected(&session, &repo_arg(None)).expect_err("outside");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("pass --repo"));
}

#[test]
fn an_unknown_repo_names_its_option() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, None);
	let error = selected(&session, &repo_arg(Some("absent"))).expect_err("unknown");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("devFlow.repo.absent"));
}

#[test]
fn a_plain_repo_has_no_worktree() {
	let sandbox = Sandbox::new();
	sandbox.list("notes", r#"{"layout":"plain"}"#);
	let directory = sandbox.root.join("notes");
	fs::create_dir_all(&directory).expect("repo dir");
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, None);
	let error = selected(&session, &repo_arg(Some("notes"))).expect_err("plain");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("plain checkout"));
}

#[test]
fn a_bare_repo_without_a_git_dir_is_io_error() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", r#"{"layout":"bare"}"#);
	fs::create_dir_all(sandbox.root.join("dev")).expect("repo dir");
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, None);
	let error = selected(&session, &repo_arg(Some("dev"))).expect_err("no git dir");
	assert_eq!(error.exit, Exit::IoError);
}

#[test]
fn a_missing_repo_list_stops_the_cwd_selection() {
	let sandbox = Sandbox::new();
	let fixture = sandbox.bare("secret", &["main"]);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, Some(&fixture.worktree("main")));
	let error = selected_checkout(&session, &repo_arg(None)).expect_err("missing list");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("no repo list"), "{}", error.message);
}

#[test]
fn a_malformed_repo_list_stops_the_cwd_selection() {
	let sandbox = Sandbox::new();
	sandbox.write_list("{not json");
	let fixture = sandbox.bare("secret", &["main"]);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, Some(&fixture.worktree("main")));
	let error = selected_checkout(&session, &repo_arg(None)).expect_err("malformed list");
	assert_eq!(error.exit, Exit::Usage);
	assert!(
		error.message.contains("repo-list.json"),
		"{}",
		error.message
	);
}

#[test]
fn an_unknown_repo_list_version_stops_the_cwd_selection() {
	let sandbox = Sandbox::new();
	sandbox.write_list(r#"{"version":9,"root":[],"repo":{}}"#);
	let fixture = sandbox.bare("secret", &["main"]);
	let mut captured = ui::test_support::captured::captured(None);
	let session = sandbox.session(&mut captured.stdio, Some(&fixture.worktree("main")));
	let error = selected_checkout(&session, &repo_arg(None)).expect_err("version");
	assert_eq!(error.exit, Exit::Usage);
	assert!(
		error.message.contains("rebuild dev-flow"),
		"{}",
		error.message
	);
}
