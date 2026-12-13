use std::fs;
use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::Worktree;
use crate::test_support::FakeCheckout;

fn at(second_count: u64) -> SystemTime {
	UNIX_EPOCH + Duration::from_secs(second_count)
}

fn branch_of(list: &[Worktree]) -> Vec<&str> {
	list.iter()
		.filter_map(|worktree| worktree.branch.as_deref())
		.collect()
}

#[test]
fn git_dir_is_dot_bare_under_root() {
	let fake = FakeCheckout::new();
	assert_eq!(fake.git_dir(), fake.root().join(".bare"));
}

#[test]
fn worktree_list_is_newest_index_first() {
	let fake = FakeCheckout::new();
	fake.worktree("old", "old", Some(at(10)));
	fake.worktree("new", "feature/new", Some(at(30)));
	fake.worktree("none", "none", None);
	fake.worktree("mid", "mid", Some(at(20)));
	let list = fake.checkout().worktree_list().unwrap();
	assert_eq!(branch_of(&list), ["feature/new", "mid", "old", "none"]);
	assert_eq!(list[0].path, fake.root().join("feature-new"));
	assert_eq!(list[0].name, "new");
	assert_eq!(list[0].index_modified, Some(at(30)));
	assert_eq!(list[3].index_modified, None);
}

#[test]
fn worktree_list_without_metadata_is_empty() {
	let fake = FakeCheckout::new();
	assert_eq!(
		fake.checkout().worktree_list().unwrap(),
		[] as [Worktree; 0]
	);
	assert_eq!(
		fake.checkout().stale_worktree_list().unwrap(),
		[] as [String; 0]
	);
}

#[test]
fn unreadable_metadata_is_an_error() {
	let fake = FakeCheckout::new();
	fake.directory_gitdir_worktree("broken");
	let checkout = fake.checkout();
	assert!(checkout.worktree_list().is_err());
	assert!(checkout.stale_worktree_list().is_err());
	assert!(checkout.worktree_for("a").is_err());
}

#[test]
fn unreadable_ref_is_an_error() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/remotes/origin/develop");
	fake.corrupt_packed_ref_file();
	let checkout = fake.checkout();
	assert!(checkout.remote_branch_list().is_err());
	assert!(checkout.local_branch_list().is_err());
	assert!(checkout.has_remote_branch("develop").is_err());
}

#[test]
fn detached_head_is_skipped() {
	let fake = FakeCheckout::new();
	fake.worktree("a", "a", Some(at(1)));
	fake.detached_worktree("detached");
	let list = fake.checkout().worktree_list().unwrap();
	assert_eq!(branch_of(&list), ["a"]);
	assert_eq!(
		fake.checkout().stale_worktree_list().unwrap(),
		[] as [String; 0]
	);
}

#[test]
fn worktree_mid_operation_keeps_its_branch() {
	let fake = FakeCheckout::new();
	fake.operation_worktree("rebasing", "rebase-merge/head-name", "refs/heads/feature/r");
	fake.operation_worktree("bisecting", "BISECT_START", "bisected");
	let checkout = fake.checkout();
	let found = checkout.worktree_for("feature/r").unwrap().unwrap();
	assert!(found.operation_in_progress);
	assert_eq!(found.path, fake.root().join("rebasing"));
	assert_eq!(
		checkout.worktree_branch_list().unwrap(),
		["bisected", "feature/r"]
	);
}

#[test]
fn present_worktree_list_keeps_detached_and_skips_missing_dir() {
	let fake = FakeCheckout::new();
	fake.worktree("kept", "kept", Some(at(1)));
	fake.detached_worktree("detached");
	fake.orphan_worktree("gone", "gone");
	let mut name_list: Vec<String> = fake
		.checkout()
		.present_worktree_list()
		.unwrap()
		.into_iter()
		.map(|worktree| worktree.name)
		.collect();
	name_list.sort();
	assert_eq!(name_list, ["detached", "kept"]);
	fake.directory_gitdir_worktree("broken");
	assert!(fake.checkout().present_worktree_list().is_err());
}

#[test]
fn kept_worktree_list_keeps_locked_and_fails_closed() {
	use std::os::unix::fs::PermissionsExt;
	let fake = FakeCheckout::new();
	fake.worktree("kept", "kept", Some(at(1)));
	fake.orphan_worktree("gone", "gone");
	fake.orphan_worktree("locked", "locked");
	fs::write(fake.root().join(".bare/worktrees/locked/locked"), "usb\n").unwrap();
	let mut name_list: Vec<String> = fake
		.checkout()
		.kept_worktree_list()
		.unwrap()
		.into_iter()
		.map(|worktree| worktree.name)
		.collect();
	name_list.sort();
	assert_eq!(name_list, ["kept", "locked"]);
	let fenced = fake.root().join("kept");
	let open_mode = fs::metadata(fake.root()).unwrap().permissions().mode();
	fs::create_dir_all(fenced.join("inner")).unwrap();
	fs::write(
		fake.root().join(".bare/worktrees/kept/gitdir"),
		format!("{}\n", fenced.join("inner/.git").display()),
	)
	.unwrap();
	fs::set_permissions(&fenced, fs::Permissions::from_mode(0o000)).unwrap();
	let denied = fake.checkout().kept_worktree_list();
	fs::set_permissions(&fenced, fs::Permissions::from_mode(open_mode)).unwrap();
	assert_eq!(denied.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
	for (name, half) in [("half", true), ("headless", false)] {
		let fake = FakeCheckout::new();
		if half {
			fake.half_written_worktree(name);
		} else {
			fake.half_written_worktree_without_head(name);
		}
		assert_eq!(
			fake.checkout().kept_worktree_list().unwrap_err().kind(),
			io::ErrorKind::InvalidData
		);
	}
	let empty = FakeCheckout::new();
	assert_eq!(
		empty.checkout().kept_worktree_list().unwrap(),
		[] as [Worktree; 0]
	);
	empty.write(".bare/worktrees/adding/locked", "initializing\n");
	assert_eq!(
		empty.checkout().kept_worktree_list().unwrap(),
		[] as [Worktree; 0]
	);
	empty.write(".bare/worktrees/adding/gitdir", "/nowhere/.git\n");
	assert_eq!(
		empty.checkout().kept_worktree_list().unwrap(),
		[] as [Worktree; 0]
	);
	let held = FakeCheckout::new();
	held.write(".bare/worktrees/held/locked", "usb drive\n");
	assert_eq!(
		held.checkout().kept_worktree_list().unwrap_err().kind(),
		io::ErrorKind::InvalidData
	);
	empty.directory_gitdir_worktree("broken");
	assert!(empty.checkout().kept_worktree_list().is_err());
}

#[test]
fn worktree_with_missing_dir_is_skipped() {
	let fake = FakeCheckout::new();
	fake.worktree("kept", "kept", Some(at(1)));
	fake.orphan_worktree("gone", "gone");
	fake.orphan_worktree("also-gone", "also-gone");
	fake.orphan_worktree("locked", "locked");
	fs::write(
		fake.root().join(".bare/worktrees/locked/locked"),
		"usb drive\n",
	)
	.unwrap();
	let checkout = fake.checkout();
	assert_eq!(branch_of(&checkout.worktree_list().unwrap()), ["kept"]);
	assert_eq!(
		checkout.stale_worktree_list().unwrap(),
		["also-gone", "gone"]
	);
	assert!(checkout.worktree_for("gone").unwrap().is_none());
}

#[test]
fn dir_for_maps_slash_to_dash() {
	let fake = FakeCheckout::new();
	assert_eq!(
		fake.checkout().dir_for("feature/x"),
		fake.root().join("feature-x")
	);
	assert_eq!(
		fake.checkout().dir_for("develop"),
		fake.root().join("develop")
	);
}

#[test]
fn worktree_for_finds_branch_with_slash() {
	let fake = FakeCheckout::new();
	fake.worktree("x", "feature/x", Some(at(1)));
	fake.worktree("y", "y", Some(at(2)));
	let found = fake.checkout().worktree_for("feature/x").unwrap().unwrap();
	assert_eq!(found.path, fake.root().join("feature-x"));
	assert!(fake.checkout().worktree_for("absent").unwrap().is_none());
}

#[test]
fn active_matches_by_component() {
	let fake = FakeCheckout::new();
	fake.worktree("one", "BM-1", Some(at(1)));
	fake.worktree("ten", "BM-10", Some(at(2)));
	let nested = fake.root().join("BM-10/src/deep");
	fs::create_dir_all(&nested).unwrap();
	let checkout = fake.checkout();
	assert_eq!(
		checkout.active(&nested).unwrap().branch.as_deref(),
		Some("BM-10")
	);
	assert_eq!(
		checkout
			.active(&fake.root().join("BM-1"))
			.unwrap()
			.branch
			.as_deref(),
		Some("BM-1")
	);
	assert!(checkout.active(fake.root()).is_none());
	assert!(checkout.active(&fake.root().join("missing")).is_none());
}

#[test]
fn remote_branch_list_without_ref_is_empty() {
	let fake = FakeCheckout::new();
	assert_eq!(
		fake.checkout().remote_branch_list().unwrap(),
		[] as [String; 0]
	);
	assert!(!fake.checkout().has_remote_branch("develop").unwrap());
}

#[test]
fn facade_reads_remote_local_and_upstream() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/remotes/origin/feature/x");
	fake.loose_ref("refs/heads/feature/x");
	fake.config("[branch \"feature/x\"]\n\tmerge = refs/heads/feature/x\n");
	let checkout = fake.checkout();
	assert!(checkout.has_remote_branch("feature/x").unwrap());
	assert!(!checkout.has_remote_branch("develop").unwrap());
	assert_eq!(checkout.remote_branch_list().unwrap(), ["feature/x"]);
	assert_eq!(checkout.local_branch_list().unwrap(), ["feature/x"]);
	assert_eq!(
		checkout.upstream("feature/x").unwrap().as_deref(),
		Some("refs/heads/feature/x")
	);
	assert_eq!(checkout.upstream("develop").unwrap(), None);
	assert_eq!(checkout.upstream_remote("feature/x").unwrap(), None);
	fake.config("[branch \"feature/x\"]\n\tremote = origin\n");
	assert_eq!(
		fake.checkout()
			.upstream_remote("feature/x")
			.unwrap()
			.as_deref(),
		Some("origin")
	);
}

#[test]
fn worktree_branch_list_is_newest_index_first() {
	let fake = FakeCheckout::new();
	fake.worktree("old", "old", Some(at(10)));
	fake.worktree("new", "feature/new", Some(at(30)));
	fake.orphan_worktree("gone", "gone");
	fake.detached_worktree("detached");
	assert_eq!(
		fake.checkout().worktree_branch_list().unwrap(),
		["feature/new", "old"]
	);
}

#[test]
fn remote_branch_without_worktree_list_skips_checked_out() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/remotes/origin/develop");
	fake.loose_ref("refs/remotes/origin/feature/x");
	fake.loose_ref("refs/remotes/origin/feature/y");
	fake.worktree("x", "feature/x", Some(at(1)));
	assert_eq!(
		fake.checkout()
			.remote_branch_without_worktree_list()
			.unwrap(),
		["develop", "feature/y"]
	);
}

#[test]
fn remote_branch_without_worktree_list_fails_on_unreadable_metadata() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/remotes/origin/develop");
	fake.directory_gitdir_worktree("broken");
	assert!(
		fake.checkout()
			.remote_branch_without_worktree_list()
			.is_err()
	);
	assert!(fake.checkout().worktree_branch_list().is_err());
}

#[test]
fn upstream_without_config_is_an_error() {
	let fake = FakeCheckout::new();
	assert!(fake.checkout().upstream("a").is_err());
	assert!(fake.checkout().upstream_remote("a").is_err());
}
