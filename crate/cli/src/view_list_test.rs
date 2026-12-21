use app::Exit;
use clap::ColorChoice;
use session::SessionStatus;
use ui::{ColorEnv, LiveChoice, OutputOption, UiEnv};

use crate::test_support::{
	BARE, Sandbox, dev_with_feature, err, out, ran, ran_with_option, write_session,
};

#[test]
fn list_prints_the_board_with_associated_session() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	write_session(
		&sandbox,
		"1234567890abcdef",
		SessionStatus::Waiting,
		&fixture.worktree("feature/x"),
		Some("dev/feature-x"),
	);
	let (exit, captured) = ran(&sandbox, &[], None, Some(&fixture.worktree("feature/x")));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.starts_with("needs you 1\n"), "{text}");
	assert!(text.contains("dev/feature-x"));
	assert!(text.contains("    session 12345678 waiting\n"));
	assert!(!text.contains("    stalled\n"));
	assert_eq!(err(&captured), "");
}

#[test]
fn list_plain_output_prints_all_sections_without_ansi() {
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
	let (exit, captured) = ran(&sandbox, &[], None, Some(&cwd));
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.starts_with("needs you 1\ndev/feature-x"), "{text}");
	assert!(!text.contains('\u{1b}'), "{text:?}");
	assert!(
		text.contains("\nin motion 0\nnone\n\nstalled 0\nnone\n\nno plan data 0\nnone\n"),
		"{text}"
	);
}

#[test]
fn list_no_color_output_has_no_ansi_on_a_terminal() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	let env = UiEnv {
		color: ColorEnv {
			no_color: true,
			..ColorEnv::default()
		},
		..UiEnv::default()
	};
	let (exit, captured) = ran_with_option(
		&sandbox,
		&[],
		None,
		Some(&cwd),
		OutputOption {
			live: Some(LiveChoice::Never),
			..OutputOption::default()
		},
		&env,
	);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(!text.contains('\u{1b}'), "{text:?}");
	assert!(text.starts_with("needs you 0\nnone\n"), "{text}");
}

#[test]
fn list_color_always_output_uses_the_view_theme() {
	let sandbox = Sandbox::new();
	let fixture = dev_with_feature(&sandbox);
	let cwd = fixture.worktree("feature/x");
	let option = OutputOption {
		color: Some(ColorChoice::Always),
		live: Some(LiveChoice::Never),
		..OutputOption::default()
	};
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, Some(&cwd), option, &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(
		text.contains("\u{1b}[33mneeds you \u{1b}[0m\u{1b}[2m0\u{1b}[0m"),
		"{text:?}"
	);
	assert!(
		text.contains("\u{1b}[38;2;130;170;255mbuild\u{1b}[0m"),
		"{text:?}"
	);
}

#[test]
fn list_markup_output_keeps_leaf_tags() {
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
	let option = OutputOption {
		markup: true,
		..OutputOption::default()
	};
	let (exit, captured) =
		ran_with_option(&sandbox, &[], None, Some(&cwd), option, &UiEnv::default());
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(text.contains("{section}needs you 1{/}"), "{text:?}");
	assert!(text.contains("{plan_id}dev/feature-x{/}"), "{text:?}");
	assert!(text.contains("{phase}build{/}"), "{text:?}");
	assert!(
		text.contains("{note}session 12345678 waiting{/}"),
		"{text:?}"
	);
}

#[test]
fn list_empty_board_prints_nothing() {
	let sandbox = Sandbox::new();
	sandbox.list("dev", BARE);
	let _fixture = sandbox.bare("dev", &["main"]);
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out(&captured), "");
}
