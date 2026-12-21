use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct RepoConfig {
	pub layout: Layout,
	#[serde(default = "default_branch")]
	pub default_branch: String,
	#[serde(default)]
	pub link: BTreeMap<String, PathBuf>,
	#[serde(default)]
	pub seed: Vec<String>,
	#[serde(default)]
	pub prune: Vec<String>,
	#[serde(default = "hook_enabled")]
	pub hook: bool,
	#[serde(default)]
	pub hook_route: Option<String>,
	#[serde(default)]
	pub fetch: bool,
	#[serde(default)]
	pub status_command: Option<Vec<String>>,
	#[serde(default = "default_status_timeout_second")]
	pub status_timeout_second: u64,
}

const fn default_status_timeout_second() -> u64 {
	20
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
	Bare,
	Plain,
}

fn default_branch() -> String {
	String::from("main")
}

const fn hook_enabled() -> bool {
	true
}
