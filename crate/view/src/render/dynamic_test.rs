use std::collections::BTreeMap;

use repo_list::{SectionConfig, SectionTone, WhenValue};
use ui::{Ansi, GlyphMode, Plain, Serializer, StyledLine};

use crate::board::Board;
use crate::render::render;
use crate::row::Row;
use crate::theme::THEME;

const NOW_SECOND: i64 = 1_797_395_700;

fn make_row(repo: &str, folder: &str, facts: &[(&str, &str)]) -> Row {
	let fact_map = facts
		.iter()
		.map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
		.collect();
	Row {
		repo: repo.to_owned(),
		folder: folder.to_owned(),
		branch: folder.to_owned(),
		goal: String::from("none"),
		goal_name: None,
		status: None,
		task: None,
		wait: None,
		updated: None,
		next: None,
		question_count: 0,
		usage: None,
		sessions: Vec::new(),
		stalled: true,
		directory: None,
		state_folder: Some(std::path::PathBuf::from("/state")),
		state_root: None,
		layout: None,
		default_branch: String::from("main"),
		plan_present: true,
		fact_map,
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	}
}

fn condition(entries: &[(&str, &str)]) -> BTreeMap<String, WhenValue> {
	entries
		.iter()
		.map(|(key, value)| ((*key).to_owned(), WhenValue::One((*value).to_owned())))
		.collect()
}

fn make_section(
	name: &str,
	tone: SectionTone,
	when: Vec<BTreeMap<String, WhenValue>>,
	hint: Option<&str>,
) -> SectionConfig {
	SectionConfig {
		name: name.to_owned(),
		tone,
		when,
		hint: hint.map(str::to_owned),
	}
}

fn make_board(row_list: Vec<Row>, section_list: Vec<SectionConfig>, column_list: &[&str]) -> Board {
	Board {
		row_list,
		waiting_list: Vec::new(),
		action_list: Vec::new(),
		proposal_count: 0,
		section_list,
		column_list: column_list.iter().map(|key| (*key).to_owned()).collect(),
	}
}

fn plain_text(board: &Board) -> String {
	render(board, NOW_SECOND)
		.iter()
		.map(|line| Plain::new(&THEME).line(line))
		.collect::<Vec<_>>()
		.join("\n")
}

fn ansi_text(board: &Board) -> String {
	render(board, NOW_SECOND)
		.iter()
		.map(|line| Ansi::new(&THEME, GlyphMode::Ascii, true).line(line))
		.collect::<Vec<_>>()
		.join("\n")
}

fn plain(line: &StyledLine) -> String {
	Plain::new(&THEME).line(line)
}

#[test]
fn custom_sections_first_match_other_and_hints_render_in_order() {
	let mut urgent = make_row(
		"dev",
		"feature-x",
		&[
			("plan", "present"),
			("wait", "user"),
			("session", "working"),
			("status", "build"),
			("task", "1/2"),
		],
	);
	urgent.branch = String::from("feature/x");
	urgent.directory = Some(std::path::PathBuf::from("/work/feature-x"));
	urgent.usage = Some(String::from("usage 1 tok"));
	let waiting = make_row(
		"dev",
		"waiting",
		&[("plan", "present"), ("wait", "agent"), ("status", "plan")],
	);
	let other = make_row("dev", "loose", &[("plan", "missing")]);
	let section_list = vec![
		make_section(
			"urgent",
			SectionTone::Attention,
			vec![condition(&[("plan", "present"), ("wait", "user")])],
			Some("on {branch} in {repo}/{folder} at {worktree}"),
		),
		make_section(
			"moving",
			SectionTone::Active,
			vec![condition(&[("session", "working")])],
			None,
		),
		make_section(
			"waiting",
			SectionTone::Muted,
			vec![condition(&[("wait", "agent")])],
			Some("wt={worktree}"),
		),
	];
	let board = make_board(
		vec![urgent, waiting, other],
		section_list,
		&["status", "task"],
	);
	let text = plain_text(&board);
	assert!(text.starts_with("urgent 1\n"), "{text}");
	assert!(text.contains("\nmoving 0\nnone\n"), "{text}");
	assert!(text.contains("\nwaiting 1\n"), "{text}");
	assert!(text.contains("\nother 1\n"), "{text}");
	assert!(
		text.contains("    on feature/x in dev/feature-x at /work/feature-x"),
		"{text}"
	);
	assert!(text.contains("    wt=\n"), "{text}");
	let usage_at = text.find("usage 1 tok").expect("usage");
	let hint_at = text.find("on feature/x").expect("hint");
	assert!(usage_at < hint_at);
	assert_eq!(plain(&render(&board, NOW_SECOND)[0]), "urgent 1");

	let matched_only = vec![make_row(
		"dev",
		"waiting",
		&[("plan", "present"), ("wait", "agent")],
	)];
	let single_section = vec![make_section(
		"waiting",
		SectionTone::Muted,
		vec![condition(&[("wait", "agent")])],
		None,
	)];
	let text = plain_text(&make_board(matched_only, single_section, &["status"]));
	assert!(!text.contains("other"), "{text}");
}

#[test]
fn custom_columns_render_in_declared_order_and_hide_empty_questions() {
	let row = make_row(
		"dev",
		"flow",
		&[
			("status", "build"),
			("task", "1/2"),
			("next", "review"),
			("question", "0"),
		],
	);
	let section_list = vec![make_section("all", SectionTone::Muted, Vec::new(), None)];
	let text = plain_text(&make_board(
		vec![row],
		section_list.clone(),
		&["next", "status", "task"],
	));
	assert_eq!(text, "all 1\ndev/flow  review  build  1/2");

	let row = make_row("dev", "flow", &[("status", "build"), ("question", "0")]);
	let text = plain_text(&make_board(
		vec![row],
		section_list,
		&["question", "status"],
	));
	assert_eq!(text, "all 1\ndev/flow  build");
}

#[test]
fn git_cells_render_labels_tones_zero_dim_and_commit_age() {
	let row = make_row(
		"dev",
		"flow",
		&[
			("git.dirty", "0"),
			("git.unpushed", "3"),
			("git.unpulled", "2"),
			("git.default_unpulled", "4"),
			("git.default_unmerged", "5"),
			("git.upstream", "gone"),
			("git.commit_age", "2026-12-16"),
		],
	);
	let section_list = vec![make_section("git", SectionTone::Muted, Vec::new(), None)];
	let columns = [
		"git.dirty",
		"git.unpushed",
		"git.unpulled",
		"git.default_unpulled",
		"git.default_unmerged",
		"git.upstream",
		"git.commit_age",
	];
	let board = make_board(vec![row], section_list.clone(), &columns);
	assert_eq!(
		plain_text(&board),
		"git 1\ndev/flow  0 dirty  3 to push  2 behind  4 to pull  5 to merge  gone  4h 35m ago"
	);
	let ansi = ansi_text(&board);
	assert!(ansi.contains("\u{1b}[2m0 dirty\u{1b}[0m"), "{ansi:?}");
	assert!(
		ansi.contains("\u{1b}[33m\u{1b}[1m3\u{1b}[0m to push"),
		"{ansi:?}"
	);
	assert!(
		ansi.contains("\u{1b}[33m\u{1b}[1m2\u{1b}[0m behind"),
		"{ansi:?}"
	);
	assert!(ansi.contains("\u{1b}[31mgone\u{1b}[0m"), "{ansi:?}");

	for (value, expected) in [
		("present", "\u{1b}[2mpresent\u{1b}[0m"),
		("none", "\u{1b}[2mnone\u{1b}[0m"),
	] {
		let row = make_row("dev", "flow", &[("git.upstream", value)]);
		let board = make_board(vec![row], section_list.clone(), &["git.upstream"]);
		assert!(ansi_text(&board).contains(expected));
	}
}

#[test]
fn question_column_appears_only_when_a_row_has_questions() {
	let mut asked = make_row(
		"alpha",
		"asked",
		&[
			("status", "build"),
			("updated", "2026-12-16"),
			("question", "2"),
			("goal", "1"),
			("next", "answer"),
		],
	);
	asked.question_count = 2;
	let quiet = make_row(
		"alpha",
		"quiet",
		&[
			("status", "build"),
			("updated", "2026-12-16"),
			("question", "0"),
			("goal", "1"),
			("next", "work"),
		],
	);
	let section_list = vec![make_section("all", SectionTone::Muted, Vec::new(), None)];
	let columns = ["status", "task", "updated", "question", "goal", "next"];
	let text = plain_text(&make_board(vec![asked, quiet], section_list, &columns));
	assert!(
		text.contains("alpha/asked  build  -  4h 35m ago  q2  g1  answer\n"),
		"{text}"
	);
	assert!(
		text.contains("alpha/quiet  build  -  4h 35m ago      g1  work"),
		"{text}"
	);
	assert!(!text.contains("q0"));
}
