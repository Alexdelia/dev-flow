use app::Exit;
use ui::OutputOption;
use ui::test_support::captured::captured;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};

use crate::picker::{ABSENT, Picker, TerminalPicker};

fn mode() -> ui::Mode {
	ui::mode(
		&OutputOption::default(),
		&ui::Terminal::default(),
		&ui::UiEnv::default(),
		&view::THEME,
	)
}

#[test]
fn an_empty_candidate_list_picks_nothing() {
	let mut captured = captured(Some((10, 40)));
	let picked = TerminalPicker
		.pick(&mut captured.stdio, mode(), &[])
		.expect("pick");
	assert_eq!(picked, None);
}

#[test]
fn a_terminal_picks_the_chosen_candidate() {
	let mut captured = captured(Some((10, 40)));
	captured.stdio = captured
		.stdio
		.with_prompter(Box::new(ScriptedPrompter::new(vec![ScriptedAnswer::Pick(
			Some(1),
		)])));
	let candidate = vec![String::from("main"), String::from("feature/x")];
	let picked = TerminalPicker
		.pick(&mut captured.stdio, mode(), &candidate)
		.expect("pick");
	assert_eq!(picked, Some(String::from("feature/x")));
}

#[test]
fn no_terminal_is_usage() {
	let mut captured = captured(None);
	let candidate = vec![String::from("main")];
	let error = TerminalPicker
		.pick(&mut captured.stdio, mode(), &candidate)
		.expect_err("no terminal");
	assert_eq!(error.exit, Exit::Usage);
	assert!(error.message.contains("pass the branch"));
}

#[test]
fn the_library_picker_is_absent() {
	assert_eq!(worktree::Picker::pick(&ABSENT, &[]).expect("pick"), None);
}
