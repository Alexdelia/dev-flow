use std::io;

use repo_list::SectionTone;
use ui::{Plain, Serializer, StyledLine};

use crate::cell_state::CellState;
use crate::fetch_script_test::{ScriptSlow, first_frame, list_with, run_fetch, status_ok};
use crate::render::render;
use crate::test_support::Workspace;
use crate::theme::THEME;

fn plain_board(board: &crate::board::Board) -> String {
	render(board, 0)
		.iter()
		.map(|line: &StyledLine| Plain::new(&THEME).line(line))
		.collect::<Vec<_>>()
		.join("\n")
}

#[test]
fn provider_fields_set_state_text_tone_and_errors() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["remote.ci", "remote.pr"],
		r#"{"dev":{"layout":"bare","status_command":["provider","{branch}"]}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		Vec::new(),
		vec![Ok(status_ok(
			r#"{"version":1,"field":{"ci":{"state":"ok","text":"green","tone":"good"},"pr":{"error":"rate limited\ntry later"}}}"#,
			"",
		))],
	);
	run_fetch(&list, &mut board, &slow);
	let row = &board.rows()[0];
	let ci = row.remote_map.get("ci").expect("ci field");
	assert_eq!(ci.state, "ok");
	assert_eq!(ci.text, "green");
	assert_eq!(ci.tone, Some(SectionTone::Good));
	assert_eq!(
		row.fact_map.get("remote.ci").map(String::as_str),
		Some("ok")
	);
	assert_eq!(row.cell_state_map.get("remote.ci"), Some(&CellState::Fresh));
	assert!(!row.remote_map.contains_key("pr"));
	assert!(!row.fact_map.contains_key("remote.pr"));
	assert_eq!(
		row.cell_state_map.get("remote.pr"),
		Some(&CellState::Failed)
	);
	assert_eq!(row.detail_list, ["pr: rate limited"]);
	let calls = slow.status_call_list();
	assert_eq!(calls.len(), 1);
	assert_eq!(calls[0].0, ["provider", "feature/x"]);
	assert_eq!(calls[0].2, 20);
}

#[test]
fn provider_failure_marks_all_remote_cells_failed_with_first_stderr_line() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["remote.ci", "remote.pr"],
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		Vec::new(),
		vec![Ok(status_ok(
			"not json",
			"  provider exploded  \nsecond line",
		))],
	);
	run_fetch(&list, &mut board, &slow);
	let row = &board.rows()[0];
	for key in ["remote.ci", "remote.pr"] {
		assert_eq!(
			row.cell_state_map.get(key),
			Some(&CellState::Failed),
			"{key}"
		);
	}
	assert!(!row.fact_map.keys().any(|key| key.starts_with("remote.")));
	assert!(row.remote_map.is_empty());
	assert_eq!(row.detail_list, ["provider exploded"]);

	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(Vec::new(), vec![Ok(status_ok(r#"{"version":2}"#, ""))]);
	run_fetch(&list, &mut board, &slow);
	assert_eq!(
		board.rows()[0].detail_list,
		["provider version 2, expected 1"]
	);
}

#[test]
fn provider_timeout_marks_failed() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["remote.ci"],
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		Vec::new(),
		vec![Err(io::Error::other("timed out after 20s"))],
	);
	run_fetch(&list, &mut board, &slow);
	let row = &board.rows()[0];
	assert_eq!(
		row.cell_state_map.get("remote.ci"),
		Some(&CellState::Failed)
	);
	assert!(!row.fact_map.keys().any(|key| key.starts_with("remote.")));
	assert!(row.remote_map.is_empty());
	assert_eq!(row.detail_list, ["timed out after 20s"]);
}

#[test]
fn rerunning_fetch_replaces_previous_provider_facts() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["remote.ci"],
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let mut board = first_frame(&list);
	let first = ScriptSlow::new(
		Vec::new(),
		vec![Ok(status_ok(
			r#"{"version":1,"field":{"ci":{"state":"ok","text":"green"}}}"#,
			"",
		))],
	);
	run_fetch(&list, &mut board, &first);
	let second = ScriptSlow::new(
		Vec::new(),
		vec![Ok(status_ok(r#"{"version":1,"field":{}}"#, ""))],
	);
	run_fetch(&list, &mut board, &second);
	let row = &board.rows()[0];
	assert_eq!(row.cell_state_map.get("remote.ci"), Some(&CellState::Fresh));
	assert!(!row.fact_map.contains_key("remote.ci"));
	assert!(!row.remote_map.contains_key("ci"));
	assert_eq!(row.detail_list, Vec::<String>::new());
	let text = plain_board(&board);
	let row_line = text
		.lines()
		.find(|line| line.contains("dev/feature-x"))
		.expect("row line");
	assert!(row_line.trim_end().ends_with('-'), "{text}");
}

#[test]
fn missing_declared_remote_prints_fresh_missing() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = list_with(
		&workspace,
		&["remote.ci", "remote.pr"],
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let mut board = first_frame(&list);
	let slow = ScriptSlow::new(
		Vec::new(),
		vec![Ok(status_ok(
			r#"{"version":1,"field":{"ci":{"state":"ok","text":"green"}}}"#,
			"",
		))],
	);
	run_fetch(&list, &mut board, &slow);
	let row = &board.rows()[0];
	assert_eq!(row.cell_state_map.get("remote.pr"), Some(&CellState::Fresh));
	assert!(!row.fact_map.contains_key("remote.pr"));
	assert!(!row.remote_map.contains_key("pr"));
	let text = plain_board(&board);
	let row_line = text
		.lines()
		.find(|line| line.contains("dev/feature-x"))
		.expect("row line");
	assert!(row_line.contains("green"), "{text}");
	assert!(row_line.trim_end().ends_with('-'), "{text}");
}
