use std::ffi::OsStr;
use std::path::Path;

use crate::seed_prune::{entry_pruned, is_pruned};

fn pattern_list(pattern: &[&str]) -> Vec<String> {
	pattern.iter().map(|item| (*item).to_owned()).collect()
}

fn pruned(name: &str, pattern: &[&str]) -> bool {
	is_pruned(OsStr::new(name), &pattern_list(pattern))
}

#[test]
fn prune_names_match_like_find() {
	let pattern = pattern_list(&[
		"*_[0-9]*.log",
		"documents*",
		"parallel-tests*",
		"test-shots",
	]);
	for name in [
		"run_12.log",
		"a_9.log",
		"test-shots",
		"documents",
		"documents-2026",
	] {
		assert!(is_pruned(OsStr::new(name), &pattern), "{name}");
	}
	for name in ["run_x.log", "run12.log", "test-shot", "my-documents", ""] {
		assert!(!is_pruned(OsStr::new(name), &pattern), "{name}");
	}
}

#[test]
fn class_takes_range_and_single_byte() {
	assert!(pruned("b", &["[ab0-9]"]));
	assert!(pruned("7", &["[ab0-9]"]));
	assert!(!pruned("c", &["[ab0-9]"]));
	assert!(!pruned("", &["[a]"]));
}

#[test]
fn unclosed_bracket_is_literal() {
	assert!(pruned("[x", &["[x"]));
	assert!(!pruned("ax", &["[x"]));
}

#[test]
fn an_entry_matches_its_name_or_a_path_prefix() {
	let pattern = pattern_list(&["test-shots", "documents"]);
	assert!(entry_pruned(Path::new("test-shots"), &pattern));
	assert!(entry_pruned(Path::new("documents/2026"), &pattern));
	assert!(!entry_pruned(Path::new("documents-2026"), &pattern));
	assert!(!entry_pruned(Path::new("target"), &pattern));
}
