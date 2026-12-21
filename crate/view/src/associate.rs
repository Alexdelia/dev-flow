use std::fs;
use std::path::{Path, PathBuf};

use checkout::Checkout;
use repo_list::{Layout, RepoList};
use session::SessionStatus;

use crate::board::{Action, SessionEntry};
use crate::row::Row;

#[derive(Clone, Debug)]
pub(crate) struct Resolved {
	pub(crate) repo: String,
	pub(crate) branch: String,
	pub(crate) is_default: bool,
}

pub(crate) fn resolve_cwd(list: &RepoList, cwd: &Path) -> Option<Resolved> {
	let resolved = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
	let repo = list.repo_name_for_path(&resolved).ok()?;
	let config = list.repo(&repo).ok()?;
	let root = list.root_for_repo(&repo).ok()?;
	let repo_dir = root.path.join(&repo);
	let branch = match config.layout {
		Layout::Bare => {
			let checkout = Checkout::open(repo_dir).ok()?;
			checkout.active(&resolved)?.branch?
		}
		Layout::Plain => plain_branch(&repo_dir, &config.default_branch),
	};
	let is_default = branch == config.default_branch;
	Some(Resolved {
		repo,
		branch,
		is_default,
	})
}

fn plain_branch(repo_dir: &Path, default_branch: &str) -> String {
	let git_dir = git_dir_path(repo_dir);
	fs::read_to_string(git_dir.join("HEAD"))
		.ok()
		.and_then(|text| {
			text.lines()
				.next()
				.and_then(|line| line.strip_prefix("ref: refs/heads/"))
				.map(str::to_owned)
		})
		.unwrap_or_else(|| default_branch.to_owned())
}

fn git_dir_path(repo_dir: &Path) -> PathBuf {
	let dot = repo_dir.join(".git");
	let Ok(text) = fs::read_to_string(&dot) else {
		return dot;
	};
	let Some(rest) = text.trim().strip_prefix("gitdir: ") else {
		return dot;
	};
	let path = PathBuf::from(rest);
	if path.is_absolute() {
		path
	} else {
		repo_dir.join(path)
	}
}

pub(crate) fn action_list(
	session_list: &[SessionEntry],
	resolved_list: &[Option<Resolved>],
	associated: &[bool],
	other_associated: &[bool],
	row_list: &[Row],
) -> Vec<Action> {
	let mut action_list = Vec::new();
	for (index, entry) in session_list.iter().enumerate() {
		if entry.record.status != SessionStatus::Waiting {
			continue;
		}
		if other_associated.get(index).copied().unwrap_or(false) {
			continue;
		}
		let resolved = resolved_list.get(index).and_then(Option::as_ref);
		if !associated.get(index).copied().unwrap_or(false)
			&& resolved.is_some_and(|resolved| resolved.is_default)
		{
			continue;
		}
		let branch = resolved.and_then(|resolved| {
			row_list
				.iter()
				.find(|row| row.repo == resolved.repo && row.branch == resolved.branch)
				.map(|row| row.branch.clone())
		});
		action_list.push(Action::Jump {
			session: entry.clone(),
			branch,
		});
	}
	for row in row_list.iter().filter(|row| row.stalled) {
		action_list.push(Action::Open {
			row: Box::new(row.clone()),
		});
	}
	action_list
}
