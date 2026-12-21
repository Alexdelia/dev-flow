use std::path::PathBuf;

use session::{SessionRecord, SessionStatus};
use ui::{Ansi, GlyphMode, Plain, Serializer, StyledLine};

use crate::board::{Board, SessionEntry};
use crate::render::render;
use crate::row::Row;
use crate::theme::THEME;

const NOW_SECOND: i64 = 1_797_395_700;

#[derive(Default)]
struct RowSpec<'a> {
	task: Option<&'a str>,
	wait: Option<&'a str>,
	updated: Option<&'a str>,
	question_count: usize,
	next: Option<&'a str>,
	usage: Option<&'a str>,
	sessions: Vec<SessionEntry>,
	no_plan_data: bool,
}

fn row(repo: &str, folder: &str, goal: &str, status: Option<&str>, spec: RowSpec<'_>) -> Row {
	let mut row = Row {
		repo: repo.to_owned(),
		folder: folder.to_owned(),
		branch: folder.to_owned(),
		goal: goal.to_owned(),
		goal_name: None,
		status: status.map(str::to_owned),
		task: spec.task.map(str::to_owned),
		wait: spec.wait.map(str::to_owned),
		updated: spec.updated.map(str::to_owned),
		next: spec.next.map(str::to_owned),
		question_count: spec.question_count,
		usage: spec.usage.map(str::to_owned),
		stalled: spec.sessions.is_empty(),
		sessions: spec.sessions,
		directory: None,
		state_folder: (!spec.no_plan_data).then(|| PathBuf::from(format!("/state/{folder}"))),
		state_root: None,
		layout: None,
		default_branch: String::from("main"),
		plan_present: !spec.no_plan_data,
		fact_map: std::collections::BTreeMap::new(),
	};
	row.fact_map = crate::fact::fact_map(&row);
	row
}

fn session(id: &str, status: SessionStatus, cwd: &str) -> SessionEntry {
	SessionEntry {
		id: id.to_owned(),
		record: SessionRecord {
			cwd: PathBuf::from(cwd),
			status,
			time: 10,
			activity: None,
		},
	}
}

fn board(row_list: Vec<Row>, waiting_list: Vec<SessionEntry>, proposal_count: usize) -> Board {
	Board {
		row_list,
		waiting_list,
		action_list: Vec::new(),
		proposal_count,
		section_list: crate::flow::default_section_list(),
		column_list: crate::flow::default_column_list(),
	}
}

fn plain(line: &StyledLine) -> String {
	Plain::new(&THEME).line(line)
}

fn colored(line: &StyledLine) -> String {
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(line)
}

fn plain_text(line_list: &[StyledLine]) -> String {
	line_list.iter().map(plain).collect::<Vec<_>>().join("\n")
}

fn sample_board() -> Board {
	board(
		vec![
			row(
				"alpha",
				"user-new",
				"3",
				Some("build"),
				RowSpec {
					task: Some("3/5"),
					wait: Some("user"),
					updated: Some("2026-12-16"),
					next: Some("user commits Task 3: on go"),
					usage: Some("usage 290 tok  3.0 min  0.75 usd"),
					sessions: vec![session("abcdefgh123", SessionStatus::Working, "/work/a")],
					..RowSpec::default()
				},
			),
			row(
				"alpha",
				"agent-new",
				"3",
				Some("review"),
				RowSpec {
					task: Some("4/5"),
					wait: Some("agent"),
					updated: Some("2026-12-16"),
					next: Some("review Task 4"),
					sessions: vec![session("1234567890", SessionStatus::Working, "/work/b")],
					..RowSpec::default()
				},
			),
			row(
				"alpha",
				"loose",
				"none",
				Some("plan"),
				RowSpec {
					wait: Some("none"),
					updated: Some("2026-12-15"),
					next: Some("write plan"),
					sessions: vec![session(
						"fedcba987654321",
						SessionStatus::Waiting,
						"/work/c",
					)],
					..RowSpec::default()
				},
			),
			row(
				"beta",
				"paused",
				"none",
				Some("blocked"),
				RowSpec {
					task: Some("6/23"),
					wait: Some("none"),
					updated: Some("2026-12-11"),
					next: Some("paused until cli-core is done"),
					..RowSpec::default()
				},
			),
			row(
				"gamma",
				"orphan",
				"none",
				None,
				RowSpec {
					no_plan_data: true,
					..RowSpec::default()
				},
			),
		],
		vec![session(
			"abcdef987654",
			SessionStatus::Waiting,
			"/work/unassociated",
		)],
		45,
	)
}

#[test]
fn empty_board_renders_no_lines() {
	assert_eq!(render(&board(Vec::new(), Vec::new(), 0), NOW_SECOND), []);
}

#[test]
fn renders_sections_aligned_rows_details_and_footer() {
	let text = plain_text(&render(&sample_board(), NOW_SECOND));
	let expected = concat!(
		"needs you 2\n",
		"alpha/user-new   build    3/5   4h 35m ago  g3  user commits Task 3: on go\n",
		"    usage 290 tok  3.0 min  0.75 usd\n",
		"    session abcdefgh working\n",
		"alpha/loose      plan     -     1d 04h ago  -   write plan\n",
		"    session fedcba98 waiting\n",
		"\n",
		"in motion 1\n",
		"alpha/agent-new  review   4/5   4h 35m ago  g3  review Task 4\n",
		"    session 12345678 working\n",
		"\n",
		"stalled 1\n",
		"beta/paused      blocked  6/23  5d 04h ago  -   paused until cli-core is done\n",
		"\n",
		"no plan data 1\n",
		"gamma/orphan     -        -     -           -   -\n",
		"\n",
		"waiting abcdef987654 /work/unassociated\n",
		"\n",
		"45 proposals open",
	);
	assert_eq!(text, expected);
}

#[test]
fn question_column_appears_only_when_a_row_has_questions() {
	let board = board(
		vec![
			row(
				"alpha",
				"asked",
				"1",
				Some("build"),
				RowSpec {
					updated: Some("2026-12-16"),
					question_count: 2,
					next: Some("answer"),
					..RowSpec::default()
				},
			),
			row(
				"alpha",
				"quiet",
				"1",
				Some("build"),
				RowSpec {
					updated: Some("2026-12-16"),
					next: Some("work"),
					..RowSpec::default()
				},
			),
		],
		Vec::new(),
		0,
	);
	let text = plain_text(&render(&board, NOW_SECOND));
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

#[test]
fn non_empty_board_prints_all_four_sections_with_none_lines() {
	let board = board(
		vec![row(
			"alpha",
			"waiting",
			"1",
			Some("spec"),
			RowSpec {
				updated: Some("2026-12-16"),
				next: Some("next"),
				..RowSpec::default()
			},
		)],
		Vec::new(),
		0,
	);
	let text = plain_text(&render(&board, NOW_SECOND));
	let expected = concat!(
		"needs you 0\n",
		"none\n",
		"\n",
		"in motion 0\n",
		"none\n",
		"\n",
		"stalled 1\n",
		"alpha/waiting  spec  -  4h 35m ago  g1  next\n",
		"\n",
		"no plan data 0\n",
		"none",
	);
	assert_eq!(text, expected);
}

#[test]
fn rows_without_sections_still_show_waiting_then_proposals() {
	let board = board(
		Vec::new(),
		vec![session(
			"waiting-session",
			SessionStatus::Waiting,
			"/work/lone",
		)],
		45,
	);
	let text = plain_text(&render(&board, NOW_SECOND));
	assert_eq!(
		text,
		"waiting waiting-session /work/lone\n\n45 proposals open"
	);
}

#[test]
fn colored_output_uses_fixed_theme_styles() {
	let line_list = render(&sample_board(), NOW_SECOND);
	let text: String = line_list.iter().map(colored).collect::<Vec<_>>().join("\n");
	assert!(
		text.contains("\u{1b}[33mneeds you \u{1b}[0m\u{1b}[33m\u{1b}[1m2\u{1b}[0m"),
		"{text:?}"
	);
	assert!(text.contains("\u{1b}[38;2;130;170;255mbuild\u{1b}[0m"));
	assert!(text.contains("\u{1b}[38;2;255;180;84mplan\u{1b}[0m"));
	assert!(text.contains("\u{1b}[38;2;255;143;171mreview\u{1b}[0m"));
	assert!(text.contains("\u{1b}[38;2;255;107;107m\u{1b}[1mblocked\u{1b}[0m"));
	assert!(text.contains("\u{1b}[2m-\u{1b}[0m"));
	assert!(text.contains("\u{1b}[32mg3\u{1b}[0m"));
	assert!(text.contains("\u{1b}[32m\u{1b}[1m3\u{1b}[0m\u{1b}[2m/\u{1b}[0m\u{1b}[1m5\u{1b}[0m"));
	assert!(text.contains("\u{1b}[33m\u{1b}[1m45\u{1b}[0m \u{1b}[33mproposals open\u{1b}[0m"));
}
