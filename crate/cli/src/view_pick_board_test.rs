use std::io::{self, Write};

use app::Exit;
use clap::ColorChoice;
use session::SessionStatus;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{AskError, Fragment, LiveChoice, Mode, OutputOption, Prompter, UiEnv};
use view::StatusOutput;

use crate::dispatch::reported;
use crate::test_support::{Sandbox, err, out, parsed, ran, write_root_list, write_session};
use crate::view_command;

const PROVIDER_READY: &str =
	r#"{"version":1,"field":{"ci":{"state":"ready","text":"green","tone":"good"}}}"#;

fn status_ok(stdout: &str) -> io::Result<StatusOutput> {
	Ok(StatusOutput {
		stdout: stdout.to_owned(),
		stderr: String::new(),
	})
}

struct MarkerPrompter {
	out: SharedBuffer,
	scripted: ScriptedPrompter,
}

impl Prompter for MarkerPrompter {
	fn confirm(
		&mut self,
		question: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<bool, AskError> {
		self.scripted.confirm(question, mode, interrupted)
	}

	fn pick(
		&mut self,
		item_list: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<Option<usize>, AskError> {
		let _ = self.out.write_all(b"PICKER-MARKER\n");
		self.scripted.pick(item_list, mode, interrupted)
	}
}

fn ran_marked(
	sandbox: &Sandbox,
	argument: &[&str],
	option: OutputOption,
	size: Option<(u16, u16)>,
	pick: Option<usize>,
) -> (Exit, Captured) {
	let mut captured = captured(size);
	let prompter = MarkerPrompter {
		out: captured.out.clone(),
		scripted: ScriptedPrompter::new(vec![ScriptedAnswer::Pick(pick)]),
	};
	captured.stdio = captured.stdio.with_prompter(Box::new(prompter));
	let mode = ui::mode(
		&option,
		captured.stdio.terminal(),
		&UiEnv::default(),
		&view::THEME,
	);
	let args = parsed(argument);
	let mut session = sandbox.session(&mut captured.stdio, None);
	session.mode = mode;
	let exit = reported(view_command::run(&args, &mut session), &mut session);
	(exit, captured)
}

fn pick_fixture(sandbox: &Sandbox) -> crate::test_support::Fixture {
	write_root_list(
		sandbox,
		r#","column":["status","remote.ci"],"section":[{"name":"ready","tone":"good","when":[{"remote.ci":"ready"}]}]"#,
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	sandbox.bare("dev", &["main", "feature/x"])
}

#[test]
fn pick_draws_board_above_picker_and_uses_final_facts() {
	let sandbox = Sandbox::new();
	let fixture = pick_fixture(&sandbox);
	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	let option = OutputOption {
		color: Some(ColorChoice::Never),
		live: Some(LiveChoice::Auto),
		..OutputOption::default()
	};
	let (exit, captured) = ran_marked(&sandbox, &["--pick"], option, Some((20, 80)), Some(0));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-x");
	assert_eq!(open[0].1, fixture.worktree("feature/x"));
	let text = out(&captured);
	let marker = text.find("PICKER-MARKER").expect("picker marker");
	let board_part = &text[..marker];
	let final_frame = board_part
		.rsplit("\x1b[?7l")
		.next()
		.unwrap_or_else(|| panic!("final frame: {text:?}"));
	assert!(final_frame.contains("ready 1"), "{final_frame}");
	assert!(final_frame.contains("green"), "{final_frame}");
	assert!(!final_frame.contains("other 1"), "{final_frame}");
	assert!(board_part.ends_with("\r\n"), "{text:?}");
	assert!(text.ends_with("PICKER-MARKER\n"), "{text:?}");
	assert_eq!(sandbox.slow.status_call_list().len(), 1);
}

#[test]
fn pick_non_live_prints_one_frame_then_picker() {
	let sandbox = Sandbox::new();
	let fixture = pick_fixture(&sandbox);
	sandbox.slow.push_status(status_ok(PROVIDER_READY));
	let option = OutputOption {
		color: Some(ColorChoice::Never),
		live: Some(LiveChoice::Never),
		..OutputOption::default()
	};
	let (exit, captured) = ran_marked(&sandbox, &["--pick"], option, Some((20, 80)), Some(0));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let open = sandbox.desktop.open_call.borrow();
	assert_eq!(open.len(), 1);
	assert_eq!(open[0].0, "dev/feature-x");
	assert_eq!(open[0].1, fixture.worktree("feature/x"));
	let text = out(&captured);
	assert!(!text.contains('\u{1b}'), "{text:?}");
	let marker = text.find("PICKER-MARKER").expect("picker marker");
	let board_part = &text[..marker];
	assert_eq!(board_part.matches("dev/feature-x").count(), 1, "{text:?}");
	assert!(board_part.contains("ready 1"), "{board_part}");
	assert!(board_part.contains("green"), "{board_part}");
	assert!(board_part.ends_with('\n'), "{text:?}");
	assert!(text.ends_with("PICKER-MARKER\n"), "{text:?}");
}

#[test]
fn pick_board_frame_precedes_nothing_actionable_message() {
	let sandbox = Sandbox::new();
	write_root_list(&sandbox, "", r#"{"dev":{"layout":"bare"}}"#);
	let fixture = sandbox.bare("dev", &["main", "feature/x"]);
	write_session(
		&sandbox,
		"working-session",
		SessionStatus::Working,
		&fixture.worktree("feature/x"),
		Some("dev/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &["--pick"], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	let row_index = text.find("dev/feature-x").expect("row");
	let message_index = text.find("nothing waiting or stalled").expect("message");
	assert!(row_index < message_index, "{text}");
	assert_eq!(text.matches("nothing waiting or stalled").count(), 1);
}
