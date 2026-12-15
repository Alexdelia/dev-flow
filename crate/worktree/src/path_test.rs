use crate::path::{PathError, path};
use crate::test_support::{add_worktree, fake_checkout};

#[test]
fn a_known_branch_resolves_to_its_directory() {
	let (_dir, checkout) = fake_checkout();
	let directory = add_worktree(&checkout, "x", "feature/x");
	assert_eq!(path(&checkout, "feature/x").expect("path"), directory);
}

#[test]
fn an_unknown_branch_is_refused() {
	let (_dir, checkout) = fake_checkout();
	let error = path(&checkout, "absent").expect_err("absent");
	assert!(matches!(error, PathError::UnknownBranch(_)));
	assert!(error.reason().contains("absent"));
}
