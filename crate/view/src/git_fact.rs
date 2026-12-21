use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use checkout::{Git, GitOutput, GitStep};
use repo_list::{Layout, RootConfig};

use crate::flow;
use crate::row::Row;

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
) -> BTreeMap<String, String> {
	let mut facts = BTreeMap::new();
	if needed.is_empty() || row.layout != Some(Layout::Bare) {
		return facts;
	}
	let Some(directory) = row.directory.as_deref() else {
		return facts;
	};
	if needed.contains("git.dirty") {
		if let Some(output) = run(git, directory, "status", &["status", "--porcelain"]) {
			let count = output
				.stdout
				.lines()
				.filter(|line| !line.trim().is_empty())
				.count();
			let _ = facts.insert(String::from("git.dirty"), count.to_string());
		}
	}
	let need_upstream = needed.contains("git.upstream");
	let need_unpushed = needed.contains("git.unpushed");
	let need_unpulled = needed.contains("git.unpulled");
	if need_upstream || need_unpushed || need_unpulled {
		let configured = upstream_configured(git, directory, &row.branch);
		let present = upstream_present(git, directory);
		if need_upstream {
			let value = if present {
				"present"
			} else if configured {
				"gone"
			} else {
				"none"
			};
			let _ = facts.insert(String::from("git.upstream"), String::from(value));
		}
		if need_unpushed {
			if present {
				if let Some(value) = rev_list_count(git, directory, "@{upstream}..HEAD") {
					let _ = facts.insert(String::from("git.unpushed"), value);
				}
			} else {
				let _ = facts.insert(String::from("git.unpushed"), String::from("-"));
			}
		}
		if need_unpulled {
			if present {
				if let Some(value) = rev_list_count(git, directory, "HEAD..@{upstream}") {
					let _ = facts.insert(String::from("git.unpulled"), value);
				}
			} else {
				let _ = facts.insert(String::from("git.unpulled"), String::from("0"));
			}
		}
	}
	if needed.contains("git.default_unpulled") {
		let range = format!("{}..origin/{}", row.default_branch, row.default_branch);
		if let Some(value) = rev_list_count(git, directory, &range) {
			let _ = facts.insert(String::from("git.default_unpulled"), value);
		}
	}
	if needed.contains("git.default_unmerged") {
		let range = format!("HEAD..origin/{}", row.default_branch);
		if let Some(value) = rev_list_count(git, directory, &range) {
			let _ = facts.insert(String::from("git.default_unmerged"), value);
		}
	}
	if needed.contains("git.commit_age") {
		if let Some(output) = run(
			git,
			directory,
			"log",
			&["log", "-1", "--format=%cs", "HEAD"],
		) {
			let value = output.stdout.trim();
			if !value.is_empty() {
				let _ = facts.insert(String::from("git.commit_age"), value.to_owned());
			}
		}
	}
	facts
}

fn run(
	git: &dyn Git,
	directory: &Path,
	name: &'static str,
	argument: &[&str],
) -> Option<GitOutput> {
	checkout::step(git, &GitStep::new(directory, name, argument)).ok()
}

fn upstream_configured(git: &dyn Git, directory: &Path, branch: &str) -> bool {
	let key = format!("branch.{branch}.merge");
	let argument = ["config", "--get", key.as_str()];
	run(git, directory, "config", &argument).is_some_and(|output| !output.stdout.trim().is_empty())
}

fn upstream_present(git: &dyn Git, directory: &Path) -> bool {
	run(
		git,
		directory,
		"rev-parse",
		&[
			"rev-parse",
			"--abbrev-ref",
			"--symbolic-full-name",
			"@{upstream}",
		],
	)
	.is_some_and(|output| !output.stdout.trim().is_empty())
}

fn rev_list_count(git: &dyn Git, directory: &Path, range: &str) -> Option<String> {
	let output = run(git, directory, "rev-list", &["rev-list", "--count", range])?;
	let value = output.stdout.trim();
	if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
		return None;
	}
	Some(value.to_owned())
}
