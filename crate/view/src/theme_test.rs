use std::collections::BTreeSet;

use ui::test_support::{
	LEAF_PATH_LIST, PLAIN_KEY_LIST, sample_list, theme_coverage, theme_meaning,
};
use ui::{Ansi, Fragment, GlyphMode, Piece, Serializer, StyledLine, Tone};

use crate::leaf::section::SectionTone;
use crate::leaf::{
	failed, fetching, git, goal, missing, muted, note, phase, plan_id, progress, proposal,
	question, remote, section,
};
use crate::theme::THEME;

const APP_LEAF_PATH_LIST: &[&str] = &[
	"failed", "fetching", "git", "goal", "missing", "muted", "note", "phase", "plan_id",
	"progress", "proposal", "question", "remote", "section",
];
const APP_PLAIN_KEY_LIST: &[&str] = &["proposal.gap"];

fn section_sample_list() -> Vec<(&'static str, Fragment)> {
	vec![
		(
			"section.attention",
			section::section_heading("needs you", SectionTone::Attention, 4),
		),
		(
			"section.active",
			section::section_heading("in motion", SectionTone::Active, 2),
		),
		(
			"section.muted",
			section::section_heading("stalled", SectionTone::Muted, 3),
		),
		(
			"section.good",
			section::section_heading("done", SectionTone::Good, 2),
		),
		(
			"section.bad",
			section::section_heading("blocked", SectionTone::Bad, 2),
		),
		(
			"section.zero",
			section::section_heading("needs you", SectionTone::Attention, 0),
		),
	]
}

fn git_sample_list() -> Vec<(&'static str, Fragment)> {
	vec![
		("git.count", git::count("3", "dirty")),
		("git.zero", git::count("0", "dirty")),
		("git.dim", git::upstream("present")),
		("git.gone", git::upstream("gone")),
	]
}

fn slow_sample_list() -> Vec<(&'static str, Fragment)> {
	vec![
		("fetching", fetching::fetching()),
		("failed", failed::failed()),
		("remote.default", remote::remote("ok", None)),
		(
			"remote.attention",
			remote::remote("ok", Some(SectionTone::Attention)),
		),
		(
			"remote.active",
			remote::remote("ok", Some(SectionTone::Active)),
		),
		(
			"remote.muted",
			remote::remote("ok", Some(SectionTone::Muted)),
		),
		("remote.good", remote::remote("ok", Some(SectionTone::Good))),
		("remote.bad", remote::remote("ok", Some(SectionTone::Bad))),
	]
}

fn cell_sample_list() -> Vec<(&'static str, Fragment)> {
	vec![
		("plan_id", plan_id::plan_id("dev-flow", "view-output")),
		("phase.spec", phase::phase("spec")),
		("phase.plan", phase::phase("plan")),
		("phase.build", phase::phase("build")),
		("phase.review", phase::phase("review")),
		("phase.land", phase::phase("land")),
		("phase.blocked", phase::phase("blocked")),
		("phase.done", phase::phase("done")),
		("phase.unknown", phase::phase("paused")),
		(
			"progress",
			progress::progress(Some("11/16")).expect("progress"),
		),
		(
			"progress.zero",
			progress::progress(Some("0/0")).expect("progress"),
		),
		("question", question::question(3)),
		("goal", goal::goal("7")),
		("note", note::note("review Task 4")),
	]
}

fn footer_sample_list() -> Vec<(&'static str, Fragment)> {
	vec![
		("missing", missing::missing()),
		("muted", muted::muted("none")),
		("proposal", proposal::proposal(45)),
	]
}

fn app_sample_list() -> Vec<(&'static str, Fragment)> {
	[
		section_sample_list(),
		git_sample_list(),
		slow_sample_list(),
		cell_sample_list(),
		footer_sample_list(),
	]
	.concat()
}

fn styled(fragment: Fragment) -> StyledLine {
	StyledLine {
		piece_list: vec![Piece::Fragment(fragment)],
		tone: Tone::Normal,
	}
}

fn ansi(fragment: Fragment) -> String {
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(&styled(fragment))
}

#[test]
fn theme_covers_every_view_leaf() {
	theme_coverage(
		&THEME,
		&[sample_list(), app_sample_list()].concat(),
		&[PLAIN_KEY_LIST, APP_PLAIN_KEY_LIST].concat(),
		&[LEAF_PATH_LIST, APP_LEAF_PATH_LIST].concat(),
	);
}

#[test]
fn theme_meaning_is_consistent() {
	theme_meaning(&THEME);
}

#[test]
fn sample_names_are_unique() {
	let name_set: BTreeSet<&str> = app_sample_list().iter().map(|(name, _)| *name).collect();
	assert_eq!(name_set.len(), app_sample_list().len());
}

#[test]
fn status_palette_follows_the_spec() {
	let table = [
		("build", "\u{1b}[38;2;130;170;255mbuild\u{1b}[0m"),
		("plan", "\u{1b}[38;2;255;180;84mplan\u{1b}[0m"),
		("spec", "\u{1b}[38;2;199;146;234mspec\u{1b}[0m"),
		("review", "\u{1b}[38;2;255;143;171mreview\u{1b}[0m"),
		("land", "\u{1b}[38;2;78;201;176mland\u{1b}[0m"),
		(
			"blocked",
			"\u{1b}[38;2;255;107;107m\u{1b}[1mblocked\u{1b}[0m",
		),
		("done", "\u{1b}[32m\u{1b}[2mdone\u{1b}[0m"),
		("paused", "paused"),
	];
	for (word, expected) in table {
		assert_eq!(ansi(phase::phase(word)), expected, "{word}");
	}
}

#[test]
fn section_heading_colors_and_zero_count_are_distinct() {
	assert_eq!(
		ansi(section::section_heading(
			"needs you",
			SectionTone::Attention,
			4
		)),
		"\u{1b}[33mneeds you \u{1b}[0m\u{1b}[33m\u{1b}[1m4\u{1b}[0m"
	);
	assert_eq!(
		ansi(section::section_heading(
			"in motion",
			SectionTone::Active,
			0
		)),
		"\u{1b}[36min motion \u{1b}[0m\u{1b}[2m0\u{1b}[0m"
	);
}

#[test]
fn section_tones_use_their_fixed_palette() {
	let table = [
		(SectionTone::Attention, "needs you", "\u{1b}[33mneeds you"),
		(SectionTone::Active, "in motion", "\u{1b}[36min motion"),
		(SectionTone::Muted, "stalled", "\u{1b}[2mstalled"),
		(SectionTone::Good, "done", "\u{1b}[32mdone"),
		(SectionTone::Bad, "blocked", "\u{1b}[31mblocked"),
	];
	for (tone, name, expected) in table {
		let text = ansi(section::section_heading(name, tone, 0));
		assert!(text.starts_with(expected), "{tone:?}: {text:?}");
	}
}

#[test]
fn git_cells_carry_fixed_colors() {
	assert_eq!(
		ansi(git::count("3", "dirty")),
		"\u{1b}[33m\u{1b}[1m3\u{1b}[0m dirty"
	);
	assert_eq!(ansi(git::count("0", "dirty")), "\u{1b}[2m0 dirty\u{1b}[0m");
	assert_eq!(ansi(git::upstream("gone")), "\u{1b}[31mgone\u{1b}[0m");
	for word in ["present", "none"] {
		assert_eq!(
			ansi(git::upstream(word)),
			format!("\u{1b}[2m{word}\u{1b}[0m")
		);
	}
}

#[test]
fn slow_cell_marks_and_remote_tones_carry_their_fixed_colors() {
	assert_eq!(ansi(fetching::fetching()), "\u{1b}[2m..\u{1b}[0m");
	assert_eq!(ansi(failed::failed()), "\u{1b}[31m!\u{1b}[0m");
	let table = [
		(None, "ok"),
		(Some(SectionTone::Attention), "\u{1b}[33mok"),
		(Some(SectionTone::Active), "\u{1b}[36mok"),
		(Some(SectionTone::Muted), "\u{1b}[2mok"),
		(Some(SectionTone::Good), "\u{1b}[32mok"),
		(Some(SectionTone::Bad), "\u{1b}[31mok"),
	];
	for (tone, expected) in table {
		assert!(
			ansi(remote::remote("ok", tone)).starts_with(expected),
			"{tone:?}"
		);
	}
}

#[test]
fn cells_and_footer_carry_their_fixed_colors() {
	assert_eq!(
		ansi(plan_id::plan_id("dev-flow", "view-output")),
		"\u{1b}[35m\u{1b}[1mdev-flow\u{1b}[0m\u{1b}[2m/\u{1b}[0m\u{1b}[35m\u{1b}[1mview-output\u{1b}[0m"
	);
	assert_eq!(ansi(goal::goal("7")), "\u{1b}[32mg7\u{1b}[0m");
	assert_eq!(
		ansi(progress::progress(Some("11/16")).expect("progress")),
		"\u{1b}[32m\u{1b}[1m11\u{1b}[0m\u{1b}[2m/\u{1b}[0m\u{1b}[1m16\u{1b}[0m"
	);
	assert_eq!(
		ansi(progress::progress(Some("0/0")).expect("progress")),
		"\u{1b}[2m0/0\u{1b}[0m"
	);
	assert_eq!(
		ansi(proposal::proposal(45)),
		"\u{1b}[33m\u{1b}[1m45\u{1b}[0m \u{1b}[33mproposals open\u{1b}[0m"
	);
}
