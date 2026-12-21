use std::io;

use app::Exit;
use checkout::GitOutput;
use clap::ColorChoice;
use ui::{LiveChoice, OutputOption, UiEnv};
use view::StatusOutput;

use crate::test_support::{Sandbox, err, out, ran_piped, ran_with_option, write_root_list};

const PROVIDER_READY: &str =
	r#"{"version":1,"field":{"ci":{"state":"ready","text":"green","tone":"good"}}}"#;

fn status_ok(stdout: &str) -> io::Result<StatusOutput> {
	Ok(StatusOutput {
		stdout: stdout.to_owned(),
		stderr: String::new(),
	})
}

fn git_passed(stdout: &str) -> io::Result<GitOutput> {
	Ok(GitOutput {
		passed: true,
		stdout: stdout.to_owned(),
		stderr: String::new(),
	})
}

fn live_option() -> OutputOption {
	OutputOption {
		color: Some(ColorChoice::Never),
		live: Some(LiveChoice::Auto),
		..OutputOption::default()
	}
}

fn provider_fixture(sandbox: &Sandbox, branch_list: &[&str]) {
	write_root_list(
		sandbox,
		r#","column":["status","remote.ci"]"#,
		r#"{"dev":{"layout":"bare","status_command":["provider","{branch}"]}}"#,
	);
	let _fixture = sandbox.bare("dev", branch_list);
}

#[test]
fn live_draws_first_frame_with_fetching_cells_then_redraws_on_each_job() {
	let sandbox = Sandbox::new();
	provider_fixture(&sandbox, &["main", "feature/x", "feature/y"]);
	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, None, live_option(), &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	let (first_frame, rest) = text
		.split_once("\x1b[?7h")
		.unwrap_or_else(|| panic!("first frame end: {text:?}"));
	assert!(first_frame.contains("\x1b[?7l"), "{text:?}");
	assert!(first_frame.contains("dev/feature-x"), "{first_frame}");
	assert!(first_frame.contains("dev/feature-y"), "{first_frame}");
	assert!(first_frame.matches("..").count() >= 2, "{first_frame}");
	assert!(rest.contains("green"), "{text:?}");
	assert_eq!(text.matches("\x1b[?7l").count(), 4, "{text:?}");
	let final_frame = text
		.rsplit("\x1b[?7l")
		.next()
		.unwrap_or_else(|| panic!("final frame: {text:?}"));
	assert_eq!(final_frame.matches("green").count(), 2, "{final_frame}");
	assert!(!final_frame.contains(".."), "{final_frame}");
	let call_list = sandbox.slow.status_call_list();
	assert_eq!(call_list.len(), 2);
	assert!(
		call_list
			.iter()
			.all(|(_argv, _cwd, timeout)| *timeout == 20)
	);
}

#[test]
fn live_final_frame_stays_after_last_job() {
	let sandbox = Sandbox::new();
	provider_fixture(&sandbox, &["main", "feature/x"]);
	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, None, live_option(), &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains(".."), "{text:?}");
	assert!(text.contains("\x1b[J"), "{text:?}");
	assert!(text.ends_with("\x1b[?7h\r\n"), "{text:?}");
	let final_frame = text
		.rsplit("\x1b[?7l")
		.next()
		.unwrap_or_else(|| panic!("final frame: {text:?}"));
	assert!(final_frame.contains("green"), "{final_frame}");
	assert!(!final_frame.contains(".."), "{final_frame}");
}

#[test]
fn tall_board_is_not_drawn_live_and_prints_one_frame_after_jobs() {
	let sandbox = Sandbox::new();
	let branch_name_list: Vec<String> = (1..=12)
		.map(|number| format!("feature/{number:02}"))
		.collect();
	let branch_list: Vec<&str> = branch_name_list.iter().map(String::as_str).collect();
	let _fixture = sandbox.bare("dev", &branch_list);
	for _ in 0..12 {
		sandbox.slow.push_git(git_passed(" M a.rs\n"));
	}
	write_root_list(
		&sandbox,
		r#","column":["status","git.dirty"]"#,
		r#"{"dev":{"layout":"bare"}}"#,
	);
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, None, live_option(), &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(!text.contains('\u{1b}'), "{text:?}");
	assert!(text.lines().count() > 20, "{text}");
	assert_eq!(text.matches("no plan data 12").count(), 1, "{text}");
	assert!(text.contains("dev/feature-01"), "{text}");
	assert!(text.contains("dev/feature-12"), "{text}");
	assert_eq!(text.matches("1 dirty").count(), 12, "{text}");
	assert!(!text.contains(".."), "{text}");
	assert_eq!(sandbox.slow.git_call_list().len(), 12);
}

#[test]
fn markup_and_pipe_are_not_live() {
	let sandbox = Sandbox::new();
	provider_fixture(&sandbox, &["main", "feature/x"]);
	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	let markup = OutputOption {
		color: Some(ColorChoice::Never),
		markup: true,
		..OutputOption::default()
	};
	let (exit, captured) = ran_with_option(&sandbox, &[], None, None, markup, &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let markup_text = out(&captured);
	assert!(!markup_text.contains('\u{1b}'), "{markup_text:?}");
	assert_eq!(
		markup_text.matches("dev/feature-x").count(),
		1,
		"{markup_text}"
	);
	assert!(markup_text.contains("{section}"), "{markup_text:?}");
	assert!(markup_text.contains("green"), "{markup_text:?}");

	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	let (exit, captured) = ran_piped(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let pipe_text = out(&captured);
	assert!(!pipe_text.contains('\u{1b}'), "{pipe_text:?}");
	assert_eq!(pipe_text.matches("dev/feature-x").count(), 1, "{pipe_text}");
	assert!(pipe_text.contains("green"), "{pipe_text:?}");
	assert_eq!(sandbox.slow.status_call_list().len(), 2);
}
