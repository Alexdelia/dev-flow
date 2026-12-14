use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use crate::link::link_into;
use crate::link_record::read_record;
use crate::test_support::FakeWorktree;

const CLAUDE: &str = "CLAUDE.md";
const NESTED: &str = "backend/CLAUDE.md";

fn link(fake: &FakeWorktree, worktree: &Path) -> crate::LinkReport {
	link_into(&fake.link_dir(), worktree)
}

fn record_lines(record: &Path) -> Vec<String> {
	fs::read_to_string(record)
		.expect("record")
		.lines()
		.map(str::to_owned)
		.collect()
}

#[test]
fn each_declared_file_is_linked_and_the_second_run_is_idempotent() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let dir = fake.link_dir();
	for name in [CLAUDE, NESTED] {
		let _ = fake.declare(name);
	}
	let first = link(&fake, &worktree);
	assert!(!first.failed());
	assert_eq!(first.item.len(), 2);
	for name in [CLAUDE, NESTED] {
		assert_eq!(
			fs::read_link(worktree.join(name)).expect("link"),
			dir.join(name)
		);
	}
	assert_eq!(
		record_lines(&FakeWorktree::record(&worktree)),
		[CLAUDE, NESTED]
	);
	let second = link(&fake, &worktree);
	assert_eq!(
		second
			.item
			.iter()
			.map(|item| item.placement)
			.collect::<Vec<_>>(),
		[crate::Placement::Linked, crate::Placement::Linked]
	);
}

#[test]
fn an_old_link_is_replaced_and_a_regular_file_kept() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let dir = fake.link_dir();
	let _ = fake.declare(CLAUDE);
	let _ = fake.declare(NESTED);
	symlink(fake.root().join("old"), worktree.join(CLAUDE)).expect("old link");
	fs::create_dir_all(worktree.join("backend")).expect("backend");
	fs::write(worktree.join(NESTED), "mine").expect("regular");
	let report = link(&fake, &worktree);
	assert!(!report.failed());
	assert_eq!(
		report
			.item
			.iter()
			.map(|item| item.placement)
			.collect::<Vec<_>>(),
		[crate::Placement::Linked, crate::Placement::Kept]
	);
	assert_eq!(
		fs::read_link(worktree.join(CLAUDE)).expect("relinked"),
		dir.join(CLAUDE)
	);
	assert_eq!(
		fs::read_to_string(worktree.join(NESTED)).expect("kept"),
		"mine"
	);
}

#[test]
fn a_stale_link_is_removed_and_the_record_rewritten() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let dir = fake.link_dir();
	let _ = fake.declare(CLAUDE);
	symlink(dir.join("gone.md"), worktree.join("gone.md")).expect("stale");
	fs::write(FakeWorktree::record(&worktree), "CLAUDE.md\ngone.md\n").expect("record");
	let _ = link(&fake, &worktree);
	assert!(fs::symlink_metadata(worktree.join("gone.md")).is_err());
	assert_eq!(record_lines(&FakeWorktree::record(&worktree)), [CLAUDE]);
}

#[test]
fn a_repointed_undeclared_link_is_kept_and_dropped_from_the_record() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let _ = fake.declare(CLAUDE);
	let mine = fake.root().join("mine");
	fs::write(&mine, "mine").expect("mine");
	symlink(&mine, worktree.join("mine.md")).expect("repointed");
	fs::write(FakeWorktree::record(&worktree), "CLAUDE.md\nmine.md\n").expect("record");
	let _ = link(&fake, &worktree);
	assert_eq!(fs::read_link(worktree.join("mine.md")).expect("kept"), mine);
	assert_eq!(record_lines(&FakeWorktree::record(&worktree)), [CLAUDE]);
}

#[test]
fn a_nested_stale_link_is_removed_and_its_dir_kept() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let _ = fake.declare(CLAUDE);
	fs::create_dir_all(worktree.join("backend")).expect("backend dir");
	symlink(fake.link_dir().join(NESTED), worktree.join(NESTED)).expect("stale");
	fs::write(
		FakeWorktree::record(&worktree),
		format!("{CLAUDE}\n{NESTED}\n"),
	)
	.expect("record");
	let _ = link(&fake, &worktree);
	assert!(fs::symlink_metadata(worktree.join(NESTED)).is_err());
	assert!(worktree.join("backend").is_dir());
	assert_eq!(record_lines(&FakeWorktree::record(&worktree)), [CLAUDE]);
}

#[test]
fn stale_links_are_removed_when_nothing_is_declared() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let dir = fake.link_dir();
	symlink(dir.join("gone.md"), worktree.join("gone.md")).expect("stale");
	fs::write(FakeWorktree::record(&worktree), "gone.md\n").expect("record");
	let report = link(&fake, &worktree);
	assert_eq!(report.item.len(), 1);
	assert!(fs::symlink_metadata(worktree.join("gone.md")).is_err());
	assert!(!FakeWorktree::record(&worktree).exists());
}

#[test]
fn a_declared_entry_that_became_a_dir_replaces_the_link() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let dir = fake.link_dir();
	let _ = fake.declare("foo/bar.md");
	fs::write(FakeWorktree::record(&worktree), "foo\n").expect("record");
	symlink(dir.join("foo"), worktree.join("foo")).expect("dir link");
	let report = link(&fake, &worktree);
	assert!(!report.failed());
	assert!(worktree.join("foo").is_dir());
	assert!(!worktree.join("foo").is_symlink());
	assert_eq!(
		fs::read_link(worktree.join("foo/bar.md")).expect("nested"),
		dir.join("foo/bar.md")
	);
}

#[test]
fn a_file_where_a_dir_is_needed_fails_that_entry_only() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let _ = fake.declare(CLAUDE);
	let _ = fake.declare(NESTED);
	fs::write(worktree.join("backend"), "a file").expect("blocking file");
	let report = link(&fake, &worktree);
	assert!(report.failed());
	assert_eq!(
		report
			.item
			.iter()
			.filter(|item| item.placement == crate::Placement::Failed)
			.count(),
		1
	);
	assert_eq!(
		fs::read_link(worktree.join(CLAUDE)).expect("other placed"),
		fake.link_dir().join(CLAUDE)
	);
	assert_eq!(
		record_lines(&FakeWorktree::record(&worktree)),
		[CLAUDE, NESTED]
	);
	assert_eq!(staging_list(&worktree), [] as [PathBuf; 0]);
}

#[test]
fn an_unreadable_record_is_reported_and_the_links_are_still_placed() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let _ = fake.declare(CLAUDE);
	fs::create_dir(FakeWorktree::record(&worktree)).expect("dir in place of record");
	let report = link_into(&fake.link_dir(), &worktree);
	assert!(report.failed());
	assert_eq!(report.item.len(), 1);
	assert_eq!(report.item[0].placement, crate::Placement::Linked);
	assert!(matches!(
		report.record_error,
		Some(crate::LinkRecordError::Read { .. })
	));
	assert_eq!(
		fs::read_link(worktree.join(CLAUDE)).expect("link"),
		fake.link_dir().join(CLAUDE)
	);
}

#[test]
fn an_unreadable_record_is_reported_when_nothing_is_declared() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	fs::create_dir(FakeWorktree::record(&worktree)).expect("dir in place of record");
	let report = link_into(&fake.link_dir(), &worktree);
	assert!(report.failed());
	assert_eq!(report.item.len(), 0);
	assert!(matches!(
		report.record_error,
		Some(crate::LinkRecordError::Read { .. })
	));
}

#[test]
fn an_unwritable_record_is_reported_and_the_links_are_still_placed() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let record = FakeWorktree::record(&worktree);
	let _ = fake.declare(CLAUDE);
	use std::os::unix::fs::PermissionsExt as _;
	let metadata = record.parent().expect("metadata").to_path_buf();
	fs::set_permissions(&metadata, fs::Permissions::from_mode(0o500)).expect("read only");
	let report = link_into(&fake.link_dir(), &worktree);
	fs::set_permissions(&metadata, fs::Permissions::from_mode(0o700)).expect("writable");
	assert!(report.failed());
	assert_eq!(report.item[0].placement, crate::Placement::Linked);
	assert!(matches!(
		report.record_error,
		Some(crate::LinkRecordError::Write { .. })
	));
	assert!(!record.exists());
	assert_eq!(
		fs::read_link(worktree.join(CLAUDE)).expect("link"),
		fake.link_dir().join(CLAUDE)
	);
}

#[test]
fn a_gone_gitdir_links_without_a_record() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	fs::write(
		worktree.join(".git"),
		format!("gitdir: {}\n", fake.root().join("missing").display()),
	)
	.expect("git file");
	let _ = fake.declare(CLAUDE);
	let report = link(&fake, &worktree);
	assert!(!report.failed());
	assert_eq!(
		fs::read_link(worktree.join(CLAUDE)).expect("link"),
		fake.link_dir().join(CLAUDE)
	);
}

fn staging_list(dir: &Path) -> Vec<PathBuf> {
	fs::read_dir(dir)
		.expect("dir")
		.map(|entry| entry.expect("entry").path())
		.filter(|path| path.to_string_lossy().contains(".linking-"))
		.collect()
}

#[test]
fn record_written_on_first_run_uses_the_dev_flow_name() {
	let fake = FakeWorktree::new();
	let worktree = fake.worktree();
	let _ = fake.declare(CLAUDE);
	let _ = link(&fake, &worktree);
	let record = FakeWorktree::record(&worktree);
	assert_eq!(
		record.file_name().and_then(|name| name.to_str()),
		Some(crate::RECORD_FILE)
	);
	assert_eq!(read_record(&record).expect("read"), [PathBuf::from(CLAUDE)]);
}
