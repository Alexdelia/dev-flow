use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use checkout::{Git, GitError, GitOutput, GitStep};
use repo_list::{Layout, RootConfig};

use crate::flow;
use crate::row::Row;

#[derive(Debug, Default)]
pub(crate) struct GitFacts {
	pub(crate) value_map: BTreeMap<String, String>,
	pub(crate) failed_key_set: BTreeSet<String>,
}

pub(crate) fn needed_key_set(root: &RootConfig) -> BTreeSet<String> {
	let mut needed = BTreeSet::new();
	for column in flow::column_list(root) {
		if column.starts_with("git.") {
			let _ = needed.insert(column);
		}
	}
	for section in flow::section_list(root) {
		for condition in section.when {
			for key in condition.keys() {
				if key.starts_with("git.") {
					let _ = needed.insert(key.clone());
				}
			}
		}
	}
	needed
}

pub(crate) fn row_facts(
	row: &Row,
	git: &dyn Git,
	needed: &BTreeSet<String>,
	timeout: Duration,
) -> GitFacts {
	let mut value_map = BTreeMap::new();
	let mut failed_key_set = BTreeSet::new();
	if needed.is_empty() || row.layout != Some(Layout::Bare) {
		return GitFacts {
			value_map,
			failed_key_set,
		};
	}
	let Some(directory) = row.directory.as_deref() else {
		return GitFacts {
			value_map,
			failed_key_set,
		};
	};
	if needed.contains("git.dirty") {
		match run(
			git,
			directory,
			"status",
			&["status", "--porcelain"],
			timeout,
		) {
			Ok(output) => {
				let count = output
					.stdout
					.lines()
					.filter(|line| !line.trim().is_empty())
					.count();
				let _ = value_map.insert(String::from("git.dirty"), count.to_string());
			}
			Err(_) => {
				let _ = failed_key_set.insert(String::from("git.dirty"));
			}
		}
	}
	if needed.contains("git.upstream")
		|| needed.contains("git.unpushed")
		|| needed.contains("git.unpulled")
	{
		apply_upstream(
			row,
			git,
			directory,
			needed,
			timeout,
			&mut value_map,
			&mut failed_key_set,
		);
	}
	if needed.contains("git.default_unpulled") {
		let range = format!("{}..origin/{}", row.default_branch, row.default_branch);
		match rev_list_count(git, directory, &range, timeout) {
			Ok(Some(value)) => {
				let _ = value_map.insert(String::from("git.default_unpulled"), value);
			}
			Ok(None) => {}
			Err(_) => {
				let _ = failed_key_set.insert(String::from("git.default_unpulled"));
			}
		}
	}
	if needed.contains("git.default_unmerged") {
		let range = format!("HEAD..origin/{}", row.default_branch);
		match rev_list_count(git, directory, &range, timeout) {
			Ok(Some(value)) => {
				let _ = value_map.insert(String::from("git.default_unmerged"), value);
			}
			Ok(None) => {}
			Err(_) => {
				let _ = failed_key_set.insert(String::from("git.default_unmerged"));
			}
		}
	}
	if needed.contains("git.commit_age") {
		match run(
			git,
			directory,
			"log",
			&["log", "-1", "--format=%cs", "HEAD"],
			timeout,
		) {
			Ok(output) => {
				let value = output.stdout.trim();
				if !value.is_empty() {
					let _ = value_map.insert(String::from("git.commit_age"), value.to_owned());
				}
			}
			Err(_) => {
				let _ = failed_key_set.insert(String::from("git.commit_age"));
			}
		}
	}
	GitFacts {
		value_map,
		failed_key_set,
	}
}

fn apply_upstream(
	row: &Row,
	git: &dyn Git,
	directory: &Path,
	needed: &BTreeSet<String>,
	timeout: Duration,
	value_map: &mut BTreeMap<String, String>,
	failed_key_set: &mut BTreeSet<String>,
) {
	let need_upstream = needed.contains("git.upstream");
	let need_unpushed = needed.contains("git.unpushed");
	let need_unpulled = needed.contains("git.unpulled");
	let configured_result =
		need_upstream.then(|| upstream_configured(git, directory, row, timeout));
	let present_result = upstream_present(git, directory, timeout);
	let failed = configured_result.as_ref().is_some_and(Result::is_err) || present_result.is_err();
	if failed {
		for key in ["git.upstream", "git.unpushed", "git.unpulled"] {
			let wanted = match key {
				"git.upstream" => need_upstream,
				"git.unpushed" => need_unpushed,
				_ => need_unpulled,
			};
			if wanted {
				let _ = failed_key_set.insert(String::from(key));
			}
		}
		return;
	}
	let configured = configured_result.and_then(Result::ok).unwrap_or(false);
	let present = present_result.unwrap_or(false);
	if need_upstream {
		let value = if present {
			"present"
		} else if configured {
			"gone"
		} else {
			"none"
		};
		let _ = value_map.insert(String::from("git.upstream"), String::from(value));
	}
	if need_unpushed {
		if present {
			match rev_list_count(git, directory, "@{upstream}..HEAD", timeout) {
				Ok(Some(value)) => {
					let _ = value_map.insert(String::from("git.unpushed"), value);
				}
				Ok(None) => {}
				Err(_) => {
					let _ = failed_key_set.insert(String::from("git.unpushed"));
				}
			}
		} else {
			let _ = value_map.insert(String::from("git.unpushed"), String::from("-"));
		}
	}
	if need_unpulled {
		if present {
			match rev_list_count(git, directory, "HEAD..@{upstream}", timeout) {
				Ok(Some(value)) => {
					let _ = value_map.insert(String::from("git.unpulled"), value);
				}
				Ok(None) => {}
				Err(_) => {
					let _ = failed_key_set.insert(String::from("git.unpulled"));
				}
			}
		} else {
			let _ = value_map.insert(String::from("git.unpulled"), String::from("0"));
		}
	}
}

fn run(
	git: &dyn Git,
	directory: &Path,
	name: &'static str,
	argument: &[&str],
	timeout: Duration,
) -> Result<GitOutput, GitError> {
	checkout::step(git, &GitStep::bounded(directory, name, argument, timeout))
}

fn is_missing_upstream(error: &GitError) -> bool {
	let GitError::Failed { stderr, .. } = error else {
		return false;
	};
	let stderr = stderr.trim();
	stderr.is_empty()
		|| stderr.contains("no upstream configured")
		|| stderr.contains("does not point to a branch")
		|| stderr.contains("not stored as a remote-tracking branch")
		|| stderr.contains("no such branch")
}

fn upstream_configured(
	git: &dyn Git,
	directory: &Path,
	row: &Row,
	timeout: Duration,
) -> Result<bool, GitError> {
	let key = format!("branch.{}.merge", row.branch);
	let argument = ["config", "--get", key.as_str()];
	match run(git, directory, "config", &argument, timeout) {
		Ok(output) => Ok(!output.stdout.trim().is_empty()),
		Err(error) if is_missing_upstream(&error) => Ok(false),
		Err(error) => Err(error),
	}
}

fn upstream_present(git: &dyn Git, directory: &Path, timeout: Duration) -> Result<bool, GitError> {
	let argument = [
		"rev-parse",
		"--abbrev-ref",
		"--symbolic-full-name",
		"@{upstream}",
	];
	match run(git, directory, "rev-parse", &argument, timeout) {
		Ok(output) => Ok(!output.stdout.trim().is_empty()),
		Err(error) if is_missing_upstream(&error) => Ok(false),
		Err(error) => Err(error),
	}
}

fn rev_list_count(
	git: &dyn Git,
	directory: &Path,
	range: &str,
	timeout: Duration,
) -> Result<Option<String>, GitError> {
	let output = run(
		git,
		directory,
		"rev-list",
		&["rev-list", "--count", range],
		timeout,
	)?;
	let value = output.stdout.trim();
	if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
		return Ok(None);
	}
	Ok(Some(value.to_owned()))
}
