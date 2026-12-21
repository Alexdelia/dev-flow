use std::fs;

use app::Exit;
use session::SessionStatus;
use ui::test_support::scripted_prompter::ScriptedAnswer;

use crate::test_support::{
	Sandbox, err, out, ran, ran_with_answers, root_dir, root_entry, state_at, two_root_fixture,
	write_progress_at, write_roots, write_session,
};

#[test]
fn root_argument_selects_its_board() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let (exit, captured) = ran(&sandbox, &["dev"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("dev/two"), "{text}");
	assert!(!text.contains("p/one"), "{text}");
	let (exit, captured) = ran(&sandbox, &["p"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("p/one"), "{text}");
	assert!(!text.contains("dev/two"), "{text}");
}

#[test]
fn missing_root_path_is_not_offered() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let gone_path = sandbox.dir.path().join("gone");
	let roots = root_entry("p", &p_path, None, true);
	write_roots(&sandbox, &roots, "{}");
	let (exit, captured) = ran(&sandbox, &["gone"], None, None);
	assert_eq!(exit, Exit::Usage);
	let text = err(&captured);
	assert!(text.contains("unknown root gone"), "{text}");
	assert!(
		text.contains("available roots: p; run dev-flow view <root>"),
		"{text}"
	);
	assert!(!gone_path.exists());
}

#[test]
fn cwd_root_wins_over_picker() {
	let sandbox = Sandbox::new();
	let (_p_path, dev_path, _p_state, _dev_state) = two_root_fixture(&sandbox, true);
	let inside = dev_path.join("nested");
	fs::create_dir_all(&inside).expect("inside");
	let (exit, captured, asked) = ran_with_answers(&sandbox, &[], Some(&inside), Vec::new());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("dev/two"), "{text}");
	assert!(!text.contains("p/one"), "{text}");
	assert_eq!(asked.plain_list(), Vec::<Vec<String>>::new());
}

#[test]
fn interactive_picker_picks_root() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let dev_path = root_dir(&sandbox, "dev");
	let gone_path = sandbox.dir.path().join("gone");
	let p_state = state_at(&sandbox, "p-state");
	let dev_state = state_at(&sandbox, "dev-state");
	write_progress_at(
		&p_state,
		"p",
		"one",
		"goal: none\nrepo: p\nbranch: feature/p\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: p",
	);
	write_progress_at(
		&dev_state,
		"dev",
		"two",
		"goal: none\nrepo: dev\nbranch: feature/d\nstatus: build\nwait: none\nupdated: 2026-12-11\nnext: dev",
	);
	let roots = format!(
		"{},{},{}",
		root_entry("p", &p_path, Some(&p_state), true),
		root_entry("dev", &dev_path, Some(&dev_state), false),
		root_entry("gone", &gone_path, None, false)
	);
	write_roots(&sandbox, &roots, "{}");
	let (exit, captured, asked) =
		ran_with_answers(&sandbox, &[], None, vec![ScriptedAnswer::Pick(Some(1))]);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("dev/two"), "{text}");
	assert!(!text.contains("p/one"), "{text}");
	assert_eq!(
		asked.plain_list(),
		[vec![String::from("p"), String::from("dev")]]
	);

	let (exit, captured, asked) =
		ran_with_answers(&sandbox, &[], None, vec![ScriptedAnswer::Pick(None)]);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");
	assert_eq!(asked.plain_list().len(), 1);
}

#[test]
fn single_root_skips_picker() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let roots = root_entry("p", &p_path, None, false);
	write_roots(&sandbox, &roots, "{}");
	let (exit, captured, asked) = ran_with_answers(&sandbox, &[], None, Vec::new());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");
	assert_eq!(asked.plain_list(), Vec::<Vec<String>>::new());
}

#[test]
fn non_interactive_uses_default_root() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("p/one"), "{text}");
	assert!(!text.contains("dev/two"), "{text}");
}

#[test]
fn no_default_root_is_usage_error_naming_roots() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, false);
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Usage);
	assert!(
		err(&captured).contains("available roots: p, dev; run dev-flow view <root>"),
		"{}",
		err(&captured)
	);
}

#[test]
fn unknown_root_is_usage_error() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let (exit, captured) = ran(&sandbox, &["nope"], None, None);
	assert_eq!(exit, Exit::Usage);
	let text = err(&captured);
	assert!(text.contains("unknown root nope"), "{text}");
	assert!(
		text.contains("available roots: p, dev; run dev-flow view <root>"),
		"{text}"
	);
}

#[test]
fn waiting_session_of_another_root_is_hidden() {
	let sandbox = Sandbox::new();
	let p_path = root_dir(&sandbox, "p");
	let dev_path = root_dir(&sandbox, "dev");
	let p_state = state_at(&sandbox, "p-state");
	let dev_state = state_at(&sandbox, "dev-state");
	let directory = dev_path.join("work");
	fs::create_dir_all(directory.join(".git")).expect("plain git");
	fs::write(directory.join(".git/HEAD"), "ref: refs/heads/feature/x\n").expect("head");
	write_progress_at(
		&dev_state,
		"work",
		"feature-x",
		"goal: none\nrepo: work\nbranch: feature/x\nstatus: build\nwait: none\nupdated: 2026-12-10\nnext: fix",
	);
	let roots = format!(
		"{},{}",
		root_entry("p", &p_path, Some(&p_state), true),
		root_entry("dev", &dev_path, Some(&dev_state), false)
	);
	write_roots(&sandbox, &roots, r#"{"work":{"layout":"plain"}}"#);
	write_session(
		&sandbox,
		"s-other",
		SessionStatus::Waiting,
		&directory,
		Some("work/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &["p"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert_eq!(out(&captured), "");

	let (exit, captured) = ran(&sandbox, &["dev"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.starts_with("needs you 1\n"), "{text}");
	assert!(text.contains("work/feature-x"), "{text}");
	assert!(text.contains("session s-other waiting"), "{text}");
}

#[test]
fn footer_waiting_session_shows_on_every_board() {
	let sandbox = Sandbox::new();
	let _fixture = two_root_fixture(&sandbox, true);
	let elsewhere = sandbox.dir.path().join("elsewhere");
	fs::create_dir_all(&elsewhere).expect("elsewhere");
	write_session(
		&sandbox,
		"free-session",
		SessionStatus::Waiting,
		&elsewhere,
		None,
	);
	let expected = format!("waiting free-session {}", elsewhere.display());
	let (exit, captured) = ran(&sandbox, &["p"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(out(&captured).contains(&expected), "{}", out(&captured));
	let (exit, captured) = ran(&sandbox, &["dev"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	assert!(out(&captured).contains(&expected), "{}", out(&captured));
}
