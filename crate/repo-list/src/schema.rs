use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;

pub const SUPPORTED_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize)]
pub struct RepoList {
	pub version: u32,
	pub root: Vec<RootConfig>,
	pub repo: BTreeMap<String, RepoConfig>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RootConfig {
	pub name: String,
	pub path: PathBuf,
	pub state_root: Option<PathBuf>,
}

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

impl RepoList {
	pub fn parse(text: &str) -> Result<Self, ParseError> {
		let list: Self = serde_json::from_str(text).map_err(ParseError::Json)?;
		if list.version == SUPPORTED_VERSION {
			Ok(list)
		} else {
			Err(ParseError::Version(list.version))
		}
	}
}

#[derive(Debug)]
pub enum ParseError {
	Json(serde_json::Error),
	Version(u32),
}
