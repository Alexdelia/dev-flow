use crate::row::Row;

pub(crate) fn expand_command(template: &[String], row: &Row) -> Vec<String> {
	let worktree = row
		.directory
		.as_ref()
		.map_or_else(String::new, |path| path.display().to_string());
	template
		.iter()
		.map(|argument| {
			argument
				.replace("{branch}", &row.branch)
				.replace("{folder}", &row.folder)
				.replace("{repo}", &row.repo)
				.replace("{worktree}", &worktree)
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
