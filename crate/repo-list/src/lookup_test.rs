use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::lookup::LookupError;
use crate::{RepoList, RootConfig};

fn list(root: Vec<RootConfig>) -> RepoList {
	RepoList {
		version: 1,
		root,
		repo: std::collections::BTreeMap::from([(
			String::from("nixconf"),
			crate::RepoConfig {
				layout: crate::Layout::Bare,
				default_branch: String::from("main"),
				link: std::collections::BTreeMap::new(),
				seed: Vec::new(),
				prune: Vec::new(),
				hook: true,
				hook_route: None,
				fetch: false,
				status_command: None,
				status_timeout_second: 20,
			},
		)]),
	}
}

fn root(path: &Path, state_root: Option<&Path>) -> RootConfig {
	RootConfig {
		name: String::from("p"),
		path: path.to_path_buf(),
		state_root: state_root.map(Path::to_path_buf),
		default: false,
		plan: None,
		section: None,
		column: None,
		fetch_parallel: 4,
	}
}

#[test]
fn known_repo_is_found() {
	let dir = TempDir::new().expect("temp dir");
	let list = list(vec![root(dir.path(), None)]);
	assert_eq!(list.repo("nixconf").expect("known").default_branch, "main");
}

#[test]
fn unknown_repo_names_the_option() {
	let dir = TempDir::new().expect("temp dir");
	let list = list(vec![root(dir.path(), None)]);
	let error = list.repo("missing").expect_err("unknown");
	assert!(matches!(error, LookupError::UnknownRepo(_)));
	assert!(error.reason().contains("devFlow.repo.missing"));
}

#[test]
fn path_resolves_repo_from_first_component() {
	let dir = TempDir::new().expect("temp dir");
	let nested = dir.path().join("nixconf/main/crate");
	fs::create_dir_all(&nested).expect("nested");
	let list = list(vec![root(dir.path(), None)]);
	assert_eq!(list.repo_name_for_path(&nested).expect("repo"), "nixconf");
}

#[test]
fn worktree_beside_main_resolves_the_same_repo() {
	let dir = TempDir::new().expect("temp dir");
	let worktree = dir.path().join("nixconf/dev-flow");
	fs::create_dir_all(&worktree).expect("worktree");
	let list = list(vec![root(dir.path(), None)]);
	assert_eq!(list.repo_name_for_path(&worktree).expect("repo"), "nixconf");
}

#[test]
fn deeper_root_wins() {
	let dir = TempDir::new().expect("temp dir");
	let work = dir.path().join("dev");
	let nested = work.join("sample/main");
	fs::create_dir_all(&nested).expect("nested");
	let list = list(vec![root(dir.path(), None), root(&work, Some(dir.path()))]);
	assert_eq!(list.repo_name_for_path(&nested).expect("repo"), "sample");
}

#[test]
fn path_outside_every_root_is_refused() {
	let dir = TempDir::new().expect("temp dir");
	let other = TempDir::new().expect("temp dir");
	let list = list(vec![root(dir.path(), None)]);
	assert!(matches!(
		list.repo_name_for_path(other.path()),
		Err(LookupError::NotInRepo(_))
	));
}

#[test]
fn path_at_root_itself_is_refused() {
	let dir = TempDir::new().expect("temp dir");
	let list = list(vec![root(dir.path(), None)]);
	assert!(matches!(
		list.repo_name_for_path(dir.path()),
		Err(LookupError::NotInRepo(_))
	));
}

#[test]
fn root_for_repo_needs_the_folder() {
	let dir = TempDir::new().expect("temp dir");
	fs::create_dir(dir.path().join("nixconf")).expect("repo dir");
	let list = list(vec![root(dir.path(), None)]);
	assert_eq!(
		list.root_for_repo("nixconf").expect("root").path,
		dir.path()
	);
	assert!(matches!(
		list.root_for_repo("missing"),
		Err(LookupError::NoRoot(_))
	));
}
