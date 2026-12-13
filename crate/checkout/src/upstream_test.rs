use crate::upstream::{merge_ref, remote};

#[test]
fn merge_option_before_merge_is_ignored() {
	let config = "[branch \"a\"]\n\tmergeOptions = --no-ff\n\tmerge = refs/heads/a\n";
	assert_eq!(merge_ref(config, "a").as_deref(), Some("refs/heads/a"));
}

#[test]
fn only_merge_option_is_none() {
	let config = "[branch \"a\"]\n\tmergeOptions = --no-ff\n";
	assert_eq!(merge_ref(config, "a"), None);
}

#[test]
fn header_and_key_tolerate_whitespace_and_case() {
	let config = "[ branch   \"a\" ]\n  Merge=refs/heads/a  \n";
	assert_eq!(merge_ref(config, "a").as_deref(), Some("refs/heads/a"));
}

#[test]
fn other_section_header_is_not_a_branch() {
	let config = "[remote \"a\"]\n\tmerge = refs/heads/x\n[branch]\n\tmerge = refs/heads/y\n";
	assert_eq!(merge_ref(config, "a"), None);
}

#[test]
fn merge_of_other_branch_is_ignored() {
	let config = "[branch \"b\"]\n\tmerge = refs/heads/b\n[branch \"a\"]\n\tremote = origin\n";
	assert_eq!(merge_ref(config, "a"), None);
}

#[test]
fn remote_is_read_from_the_branch_section() {
	let config = "[branch \"a\"]\n\tremote = fork\n\tmerge = refs/heads/a\n[branch \"b\"]\n\tmerge = refs/heads/b\n";
	assert_eq!(remote(config, "a").as_deref(), Some("fork"));
	assert_eq!(remote(config, "b"), None);
}
