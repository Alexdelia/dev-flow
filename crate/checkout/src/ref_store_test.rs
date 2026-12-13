use crate::ref_store::branch_list;
use crate::test_support::FakeCheckout;

const REMOTE: &str = "refs/remotes/origin";

#[test]
fn merges_loose_and_packed_without_head() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/remotes/origin/develop");
	fake.loose_ref("refs/remotes/origin/feature/x");
	fake.loose_ref("refs/remotes/origin/HEAD");
	fake.loose_ref("refs/heads/local-only");
	fake.packed_ref_file(
		"# pack-refs with: peeled fully-peeled sorted\n\
		 aaaa refs/remotes/origin/develop\n\
		 ^bbbb\n\
		 cccc refs/remotes/origin/packed\n\
		 dddd refs/remotes/origin/HEAD\n\
		 eeee refs/tags/v1\n\
		 malformed\n",
	);
	let list = branch_list(&fake.git_dir(), REMOTE).unwrap();
	assert_eq!(list, ["develop", "feature/x", "packed"]);
}

#[test]
fn lock_file_is_skipped() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/remotes/origin/develop");
	fake.loose_ref("refs/remotes/origin/develop.lock");
	fake.loose_ref("refs/remotes/origin/feature/x.lock");
	let list = branch_list(&fake.git_dir(), REMOTE).unwrap();
	assert_eq!(list, ["develop"]);
}

#[test]
fn local_prefix_reads_head() {
	let fake = FakeCheckout::new();
	fake.loose_ref("refs/heads/develop");
	fake.packed_ref_file("aaaa refs/heads/feature/y\nbbbb refs/remotes/origin/develop\n");
	let list = branch_list(&fake.git_dir(), "refs/heads").unwrap();
	assert_eq!(list, ["develop", "feature/y"]);
}

#[test]
fn missing_ref_dir_is_empty() {
	let fake = FakeCheckout::new();
	assert_eq!(
		branch_list(&fake.git_dir(), REMOTE).unwrap(),
		[] as [String; 0]
	);
}

#[test]
fn corrupt_packed_ref_file_is_an_error() {
	let fake = FakeCheckout::new();
	fake.corrupt_packed_ref_file();
	assert!(branch_list(&fake.git_dir(), REMOTE).is_err());
}
