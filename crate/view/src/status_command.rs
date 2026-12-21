use crate::row::Row;

const BRANCH_PLACEHOLDER: &str = "{branch}";
const FOLDER_PLACEHOLDER: &str = "{folder}";
const REPO_PLACEHOLDER: &str = "{repo}";
const WORKTREE_PLACEHOLDER: &str = "{worktree}";

pub(crate) fn expand_command(template: &[String], row: &Row) -> Vec<String> {
	let worktree = row
		.directory
		.as_ref()
		.map_or_else(String::new, |path| path.display().to_string());
	template
		.iter()
		.map(|argument| {
			argument
				.replace(BRANCH_PLACEHOLDER, &row.branch)
				.replace(FOLDER_PLACEHOLDER, &row.folder)
				.replace(REPO_PLACEHOLDER, &row.repo)
				.replace(WORKTREE_PLACEHOLDER, &worktree)
		})
		.collect()
}

pub(crate) fn first_line(text: &str) -> String {
	text.lines()
		.map(str::trim)
		.find(|line| !line.is_empty())
		.unwrap_or("")
		.to_owned()
}

pub(crate) fn detail_line(text: &str, fallback: &str) -> String {
	let line = first_line(text);
	if line.is_empty() {
		fallback.to_owned()
	} else {
		line
	}
}
