use std::path::Path;

use checkout::GitStep;

pub const RECENT_SECOND: i64 = 30 * 24 * 60 * 60;

const FORMAT: &str = "--format=%(committerdate:unix) %(refname:short)";
const REMOTE_PREFIX: &str = "origin/";
const REMOTE_HEAD: &str = "origin";

#[must_use]
pub fn recent_branch_step(git_dir: &Path) -> GitStep {
	GitStep::new(
		git_dir,
		"for-each-ref",
		&[
			"for-each-ref",
			"--sort=-committerdate",
			FORMAT,
			"refs/remotes/origin",
		],
	)
}

#[must_use]
pub fn recent_branch_list(stdout: &str, cutoff: i64, checked_out: &[String]) -> Vec<String> {
	stdout
		.lines()
		.filter_map(|line| line.split_once(' '))
		.filter(|(second, _)| {
			second
				.parse::<i64>()
				.is_ok_and(|committer| committer >= cutoff)
		})
		.map(|(_, name)| name.strip_prefix(REMOTE_PREFIX).unwrap_or(name).to_owned())
		.filter(|branch| branch != REMOTE_HEAD && !checked_out.contains(branch))
		.collect()
}
