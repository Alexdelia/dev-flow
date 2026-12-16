use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use crate::usage::{proposal_count, summary_map};

#[test]
fn summarizes_matching_plan_lines() {
	let temp = TempDir::new().expect("temp");
	let state = temp.path();
	fs::create_dir_all(state.join("usage/alpha")).expect("usage dir");
	fs::write(
		state.join("usage/alpha/one.jsonl"),
		concat!(
			"{\"plan\":\"alpha/user-new\",\"input_tokens\":100,\"cache_write_tokens\":20,\"cache_read_tokens\":30,\"output_tokens\":40,\"cost_usd\":0.5,\"wall_ms\":120000}\n",
			"{\"plan\":\"alpha/other\",\"input_tokens\":1}\n",
			"broken\n",
			"{\"plan\":\"alpha/user-new\",\"input_tokens\":10,\"cache_write_tokens\":20,\"cache_read_tokens\":30,\"output_tokens\":40,\"cost_usd\":0.25,\"wall_ms\":60000}\n",
			"{\"plan\":\"alpha/agent-new\",\"input_tokens\":1,\"cache_write_tokens\":2,\"cache_read_tokens\":0,\"output_tokens\":4,\"cost_usd\":0,\"wall_ms\":30000}\n"
		),
	)
	.expect("usage");
	let summary = summary_map(state);
	let expected = BTreeMap::from([
		(
			String::from("alpha/agent-new"),
			String::from("usage 7 tok  0.5 min"),
		),
		(
			String::from("alpha/other"),
			String::from("usage 1 tok  0.0 min"),
		),
		(
			String::from("alpha/user-new"),
			String::from("usage 290 tok  3.0 min  0.75 usd"),
		),
	]);
	assert_eq!(summary, expected);
}

#[test]
fn missing_usage_directory_is_empty() {
	let temp = TempDir::new().expect("temp");
	assert!(summary_map(temp.path()).is_empty());
}

#[test]
fn proposal_count_counts_markdown_files_directly() {
	let temp = TempDir::new().expect("temp");
	let state = temp.path();
	assert_eq!(proposal_count(state), 0);
	fs::create_dir_all(state.join("proposal/nested")).expect("proposal dir");
	fs::write(state.join("proposal/one.md"), "one").expect("one");
	fs::write(state.join("proposal/two.md"), "two").expect("two");
	fs::write(state.join("proposal/notes.txt"), "no").expect("notes");
	fs::write(state.join("proposal/nested/three.md"), "no").expect("nested");
	assert_eq!(proposal_count(state), 2);
}
