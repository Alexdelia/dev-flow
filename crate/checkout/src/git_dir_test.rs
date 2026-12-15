use crate::git_dir::read_worktree_list;
use crate::test_support::FakeCheckout;

#[test]
fn half_written_metadata_is_skipped() {
	let fake = FakeCheckout::new();
	fake.worktree("kept", "kept", None);
	fake.half_written_worktree("no-gitdir");
	fake.half_written_worktree_without_head("no-head");
	let list = read_worktree_list(&fake.git_dir()).unwrap();
	assert_eq!(list.len(), 1);
	assert_eq!(list[0].name, "kept");
}

#[test]
fn relative_gitdir_resolves_against_metadata() {
	let fake = FakeCheckout::new();
	fake.relative_worktree("rel", "feature/rel");
	let list = read_worktree_list(&fake.git_dir()).unwrap();
	assert_eq!(list[0].path, fake.root().join("feature-rel"));
}

#[test]
fn absolute_gitdir_is_kept() {
	let fake = FakeCheckout::new();
	fake.worktree("abs", "abs", None);
	let list = read_worktree_list(&fake.git_dir()).unwrap();
	assert_eq!(list[0].path, fake.root().join("abs"));
	assert_eq!(list[0].branch.as_deref(), Some("abs"));
}

#[test]
fn unreadable_gitdir_is_an_error() {
	let fake = FakeCheckout::new();
	fake.directory_gitdir_worktree("dir");
	assert!(read_worktree_list(&fake.git_dir()).is_err());
}

fn only(fake: &FakeCheckout) -> (Option<String>, bool) {
	let list = read_worktree_list(&fake.git_dir()).unwrap();
	assert_eq!(list.len(), 1);
	(list[0].branch.clone(), list[0].operation_in_progress)
}

#[test]
fn symbolic_head_is_no_operation() {
	let fake = FakeCheckout::new();
	fake.worktree("plain", "feature/plain", None);
	assert_eq!(only(&fake), (Some("feature/plain".to_owned()), false));
}

#[test]
fn rebase_merge_keeps_its_branch() {
	let fake = FakeCheckout::new();
	fake.operation_worktree("x", "rebase-merge/head-name", "refs/heads/feature/x");
	assert_eq!(only(&fake), (Some("feature/x".to_owned()), true));
}

#[test]
fn rebase_apply_keeps_its_branch() {
	let fake = FakeCheckout::new();
	fake.operation_worktree("y", "rebase-apply/head-name", "refs/heads/y");
	assert_eq!(only(&fake), (Some("y".to_owned()), true));
}

#[test]
fn rebase_started_detached_has_no_branch() {
	let fake = FakeCheckout::new();
	fake.operation_worktree("d", "rebase-merge/head-name", "detached HEAD");
	fake.write(".bare/worktrees/d/BISECT_START", "ignored\n");
	assert_eq!(only(&fake), (None, false));
}

#[test]
fn bisect_keeps_its_branch() {
	let fake = FakeCheckout::new();
	fake.operation_worktree("b", "BISECT_START", "BM-1234");
	assert_eq!(only(&fake), (Some("BM-1234".to_owned()), true));
}

#[test]
fn bisect_started_detached_has_no_branch() {
	for start in [
		"0123456789abcdef0123456789abcdef01234567",
		"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
	] {
		let fake = FakeCheckout::new();
		fake.operation_worktree("b", "BISECT_START", start);
		assert_eq!(only(&fake), (None, false));
	}
}

#[test]
fn bisect_branch_of_object_id_length_is_kept_when_not_hex() {
	let fake = FakeCheckout::new();
	fake.operation_worktree(
		"b",
		"BISECT_START",
		"feature/branch-name-is-forty-characters1",
	);
	assert_eq!(
		only(&fake),
		(
			Some("feature/branch-name-is-forty-characters1".to_owned()),
			true
		)
	);
}

#[test]
fn plain_detached_head_has_no_branch() {
	let fake = FakeCheckout::new();
	fake.detached_worktree("plain");
	fake.write(".bare/worktrees/plain/BISECT_START", "");
	assert_eq!(only(&fake), (None, false));
}
