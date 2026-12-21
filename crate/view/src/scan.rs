use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use checkout::Checkout;
use repo_list::{Layout, PlanConfig, PlanSource, RepoList, RootConfig};

use crate::frontmatter::{Frontmatter, open_question_count};
use crate::row::Row;

pub(crate) fn worktree_rows(
	list: &RepoList,
	usage_by_root: &BTreeMap<PathBuf, BTreeMap<String, String>>,
) -> BTreeMap<(String, String), Row> {
	let mut rows = BTreeMap::new();
	for (repo, config) in &list.repo {
		if config.layout != Layout::Bare {
			continue;
		}
		let Ok(root) = list.root_for_repo(repo) else {
			continue;
		};
		let Ok(checkout) = Checkout::open(root.path.join(repo)) else {
			continue;
		};
		let Ok(worktree_list) = checkout.worktree_list() else {
			continue;
		};
		for worktree in worktree_list {
			let Some(branch) = worktree.branch.clone() else {
				continue;
			};
			if branch == config.default_branch {
				continue;
			}
			let folder = checkout::dir_name(&branch);
			let state_root = root.state_root.clone();
			let plan = format!("{repo}/{folder}");
			let usage = state_root
				.as_ref()
				.and_then(|state_root| usage_by_root.get(state_root))
				.and_then(|usage_map| usage_map.get(&plan))
				.cloned();
			let row = Row {
				repo: repo.clone(),
				folder: folder.clone(),
				branch,
				goal: String::from("none"),
				goal_name: None,
				status: None,
				task: None,
				wait: None,
				updated: None,
				next: None,
				question_count: 0,
				usage,
				sessions: Vec::new(),
				stalled: true,
				directory: Some(worktree.path),
				state_folder: None,
				state_root,
				layout: Some(config.layout),
				default_branch: config.default_branch.clone(),
				plan_present: false,
				fact_map: BTreeMap::new(),
				cell_state_map: BTreeMap::new(),
				remote_map: BTreeMap::new(),
				detail_list: Vec::new(),
			};
			let _ = rows.insert((repo.clone(), folder), row);
		}
	}
	rows
}

pub(crate) fn apply_worktree_plan(
	root: &RootConfig,
	worktree_row_map: &mut BTreeMap<(String, String), Row>,
) {
	let Some(plan) = &root.plan else {
		return;
	};
	if plan.source != PlanSource::Worktree {
		return;
	}
	for row in worktree_row_map.values_mut() {
		let Some(directory) = row.directory.clone() else {
			continue;
		};
		load_worktree_plan(row, &directory, plan);
	}
}

fn load_worktree_plan(row: &mut Row, directory: &Path, plan: &PlanConfig) {
	let progress_path = directory.join(plan.progress_file.replace("{folder}", &row.folder));
	let Ok(text) = fs::read_to_string(progress_path) else {
		clear_plan(row);
		return;
	};
	let frontmatter = Frontmatter::parse(&text);
	row.goal = frontmatter.goal.unwrap_or_else(|| String::from("none"));
	row.status = frontmatter.status;
	row.task = frontmatter.task;
	row.wait = frontmatter.wait;
	row.updated = frontmatter.updated;
	row.next = frontmatter.next;
	row.question_count = plan.question_file.as_ref().map_or(0, |template| {
		let path = directory.join(template.replace("{folder}", &row.folder));
		fs::read_to_string(path).map_or(0, |text| open_question_count(&text))
	});
	row.plan_present = true;
}

fn clear_plan(row: &mut Row) {
	row.goal = String::from("none");
	row.goal_name = None;
	row.status = None;
	row.task = None;
	row.wait = None;
	row.updated = None;
	row.next = None;
	row.question_count = 0;
	row.plan_present = false;
}

pub(crate) fn folder_rows(
	list: &RepoList,
	root: &RootConfig,
	usage_by_root: &BTreeMap<PathBuf, BTreeMap<String, String>>,
	names_by_root: &BTreeMap<PathBuf, BTreeMap<String, String>>,
	worktree_row_map: &mut BTreeMap<(String, String), Row>,
) -> Vec<Row> {
	let mut rows = Vec::new();
	let Some(state_root) = root.state_root.as_deref() else {
		return rows;
	};
	let worktree_plan = root
		.plan
		.as_ref()
		.is_some_and(|plan| plan.source == PlanSource::Worktree);
	let Ok(repo_entry_list) = fs::read_dir(state_root.join("repo")) else {
		return rows;
	};
	for repo_path in sorted_paths(repo_entry_list) {
		let Some(repo) = file_name(&repo_path) else {
			continue;
		};
		let Ok(branch_entry_list) = fs::read_dir(repo_path.join("branch")) else {
			continue;
		};
		for folder_path in sorted_paths(branch_entry_list) {
			let Some(row) = folder_row(
				list,
				state_root,
				usage_by_root,
				names_by_root,
				repo.clone(),
				folder_path,
			) else {
				continue;
			};
			let worktree_key = (row.repo.clone(), checkout::dir_name(&row.branch));
			if let Some(worktree_row) = worktree_row_map.get_mut(&worktree_key)
				&& worktree_row.state_folder.is_none()
			{
				merge(worktree_row, row, worktree_plan);
				continue;
			}
			rows.push(row);
		}
	}
	rows
}

fn folder_row(
	list: &RepoList,
	state_root: &Path,
	usage_by_root: &BTreeMap<PathBuf, BTreeMap<String, String>>,
	names_by_root: &BTreeMap<PathBuf, BTreeMap<String, String>>,
	repo: String,
	folder_path: PathBuf,
) -> Option<Row> {
	let progress_text = fs::read_to_string(folder_path.join("progress.md")).ok()?;
	let slug = file_name(&folder_path)?;
	let frontmatter = Frontmatter::parse(&progress_text);
	let branch = frontmatter.branch.clone().unwrap_or_else(|| slug.clone());
	let question_count = fs::read_to_string(folder_path.join("question.md"))
		.map_or(0, |text| open_question_count(&text));
	let plan = format!("{repo}/{slug}");
	let usage = usage_by_root
		.get(state_root)
		.and_then(|usage_map| usage_map.get(&plan))
		.cloned();
	let goal = frontmatter
		.goal
		.clone()
		.unwrap_or_else(|| String::from("none"));
	let goal_name = (goal != "none")
		.then(|| {
			names_by_root
				.get(state_root)
				.and_then(|names| names.get(&goal))
				.cloned()
		})
		.flatten();
	let layout = list.repo(&repo).ok().map(|config| config.layout);
	let default_branch = list.repo(&repo).ok().map_or_else(
		|| String::from("main"),
		|config| config.default_branch.clone(),
	);
	let directory = (layout == Some(Layout::Plain))
		.then(|| {
			list.root_for_repo(&repo)
				.ok()
				.map(|root| root.path.join(&repo))
		})
		.flatten()
		.filter(|directory| directory.is_dir());
	Some(Row {
		repo,
		folder: slug,
		branch,
		goal,
		goal_name,
		status: frontmatter.status,
		task: frontmatter.task,
		wait: frontmatter.wait,
		updated: frontmatter.updated,
		next: frontmatter.next,
		question_count,
		usage,
		sessions: Vec::new(),
		stalled: true,
		directory,
		state_folder: Some(folder_path),
		state_root: Some(state_root.to_path_buf()),
		layout,
		default_branch,
		plan_present: true,
		fact_map: BTreeMap::new(),
		cell_state_map: BTreeMap::new(),
		remote_map: BTreeMap::new(),
		detail_list: Vec::new(),
	})
}

fn merge(worktree_row: &mut Row, folder_row: Row, worktree_plan: bool) {
	worktree_row.usage = folder_row.usage;
	worktree_row.state_folder = folder_row.state_folder;
	worktree_row.state_root = folder_row.state_root;
	worktree_row.layout = folder_row.layout.or(worktree_row.layout);
	if worktree_plan {
		return;
	}
	worktree_row.goal = folder_row.goal;
	worktree_row.goal_name = folder_row.goal_name;
	worktree_row.status = folder_row.status;
	worktree_row.task = folder_row.task;
	worktree_row.wait = folder_row.wait;
	worktree_row.updated = folder_row.updated;
	worktree_row.next = folder_row.next;
	worktree_row.question_count = folder_row.question_count;
	worktree_row.plan_present = folder_row.plan_present;
}

fn sorted_paths(entry_list: fs::ReadDir) -> Vec<PathBuf> {
	let mut path_list: Vec<PathBuf> = entry_list.flatten().map(|entry| entry.path()).collect();
	path_list.sort();
	path_list
}

fn file_name(path: &Path) -> Option<String> {
	path.file_name()
		.map(|name| name.to_string_lossy().into_owned())
}
