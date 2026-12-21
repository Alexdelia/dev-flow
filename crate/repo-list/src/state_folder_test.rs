use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::lookup::LookupError;
use crate::{Layout, RepoConfig, RepoList, RootConfig};

fn list(root: RootConfig) -> RepoList {
	RepoList {
		version: 1,
		root: vec![root],
		repo: BTreeMap::from([(
			String::from("nixconf"),
			RepoConfig {
				layout: Layout::Bare,
				default_branch: String::from("main"),
				link: BTreeMap::new(),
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
fn state_folder_follows_branch_with_dash() {
	let dir = TempDir::new().expect("temp dir");
	let work = dir.path().join("work");
	let state = dir.path().join("llm-state");
	fs::create_dir_all(work.join("nixconf")).expect("repo dir");
	let list = list(root(&work, Some(&state)));
	assert_eq!(
		list.state_folder("nixconf", "feature/x").expect("folder"),
		state.join("repo/nixconf/branch/feature-x")
	);
}

#[test]
fn root_without_state_store_has_no_folder() {
	let dir = TempDir::new().expect("temp dir");
	fs::create_dir_all(dir.path().join("nixconf")).expect("repo dir");
	let list = list(root(dir.path(), None));
	let error = list.state_folder("nixconf", "main").expect_err("no store");
	assert!(matches!(error, LookupError::NoStateRoot(_)));
}

#[test]
fn repo_outside_every_root_has_no_folder() {
	let dir = TempDir::new().expect("temp dir");
	let state = dir.path().join("llm-state");
	let list = list(root(&dir.path().join("p"), Some(&state)));
	assert!(matches!(
		list.state_folder("nixconf", "main"),
		Err(LookupError::NoRoot(_))
	));
}
