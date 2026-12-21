use std::collections::BTreeSet;
use std::fs;

use checkout::Checkout;
use repo_list::{Layout, RepoList};

use crate::frontmatter::Frontmatter;

pub(crate) fn row_key_set(list: &RepoList) -> BTreeSet<(String, String)> {
	let mut keys = BTreeSet::new();
	for root in list.root.iter().filter(|root| root.path.is_dir()) {
		add_worktree_keys(list, root, &mut keys);
		if let Some(state_root) = &root.state_root {
			add_folder_keys(state_root, &mut keys);
		}
	}
	keys
}

fn add_worktree_keys(
	list: &RepoList,
	root: &repo_list::RootConfig,
	keys: &mut BTreeSet<(String, String)>,
) {
	for (repo, config) in &list.repo {
		if config.layout != Layout::Bare {
			continue;
		}
		if !list
			.root_for_repo(repo)
			.is_ok_and(|matched| matched.name == root.name)
		{
			continue;
		}
		let Ok(checkout) = Checkout::open(root.path.join(repo)) else {
			continue;
		};
		for worktree in checkout.worktree_list().unwrap_or_default() {
			let Some(branch) = worktree.branch else {
				continue;
			};
			if branch != config.default_branch {
				let _ = keys.insert((repo.clone(), branch));
			}
		}
	}
}

fn add_folder_keys(state_root: &std::path::Path, keys: &mut BTreeSet<(String, String)>) {
	let Ok(repo_entry_list) = fs::read_dir(state_root.join("repo")) else {
		return;
	};
	for repo_path in repo_entry_list.flatten().map(|entry| entry.path()) {
		let Some(repo) = repo_path
			.file_name()
			.map(|name| name.to_string_lossy().into_owned())
		else {
			continue;
		};
		let Ok(branch_entry_list) = fs::read_dir(repo_path.join("branch")) else {
			continue;
		};
		for folder_path in branch_entry_list.flatten().map(|entry| entry.path()) {
			let Some(slug) = folder_path
				.file_name()
				.map(|name| name.to_string_lossy().into_owned())
			else {
				continue;
			};
			let Ok(text) = fs::read_to_string(folder_path.join("progress.md")) else {
				continue;
			};
			let frontmatter = Frontmatter::parse(&text);
			let branch = frontmatter.branch.unwrap_or(slug);
			let _ = keys.insert((repo.clone(), branch));
		}
	}
}
