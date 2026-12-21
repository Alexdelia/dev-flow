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
		.map(|argument| expand_argument(argument, row, &worktree))
		.collect()
}

fn expand_argument(argument: &str, row: &Row, worktree: &str) -> String {
	let mut output = String::with_capacity(argument.len());
	let mut rest = argument;
	while let Some(open) = rest.find('{') {
		let (head, tail) = rest.split_at(open);
		output.push_str(head);
		let placeholder = [
			(BRANCH_PLACEHOLDER, row.branch.as_str()),
			(FOLDER_PLACEHOLDER, row.folder.as_str()),
			(REPO_PLACEHOLDER, row.repo.as_str()),
			(WORKTREE_PLACEHOLDER, worktree),
		]
		.into_iter()
		.find(|(token, _)| tail.starts_with(token));
		if let Some((token, value)) = placeholder {
			output.push_str(value);
			rest = &tail[token.len()..];
		} else {
			output.push('{');
			rest = &tail[1..];
		}
	}
	output.push_str(rest);
	output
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
