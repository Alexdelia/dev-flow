use std::path::PathBuf;

use crate::worktree_seed::entry_list;

#[test]
fn entries_keep_the_declared_trees() {
	let seed = vec![String::from("target"), String::from("certs/key.pem")];
	let stdout = "target/\0certs/key.pem\0certs/other.pem\0mytarget/\0app.log\0";
	assert_eq!(
		entry_list(stdout, &seed),
		[PathBuf::from("target"), PathBuf::from("certs/key.pem")]
	);
}

#[test]
fn an_untrailed_file_entry_matches_itself() {
	let seed = vec![String::from("app.log")];
	assert_eq!(
		entry_list("app.log\0other.log\0", &seed),
		[PathBuf::from("app.log")]
	);
}

#[test]
fn no_declared_entry_copies_nothing() {
	assert_eq!(entry_list("target/\0app.log\0", &[]), [] as [PathBuf; 0]);
}
