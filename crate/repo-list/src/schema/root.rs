use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RootConfig {
	pub name: String,
	pub path: PathBuf,
	pub state_root: Option<PathBuf>,
	#[serde(default)]
	pub default: bool,
	#[serde(default)]
	pub plan: Option<PlanConfig>,
	#[serde(default)]
	pub section: Option<Vec<SectionConfig>>,
	#[serde(default)]
	pub column: Option<Vec<String>>,
	#[serde(default = "default_fetch_parallel")]
	pub fetch_parallel: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PlanConfig {
	#[serde(default)]
	pub source: PlanSource,
	#[serde(default = "default_progress_file")]
	pub progress_file: String,
	#[serde(default)]
	pub question_file: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlanSource {
	#[default]
	StateRoot,
	Worktree,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SectionConfig {
	pub name: String,
	pub tone: SectionTone,
	#[serde(default)]
	pub when: Vec<BTreeMap<String, WhenValue>>,
	#[serde(default)]
	pub hint: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SectionTone {
	Attention,
	Active,
	Muted,
	Good,
	Bad,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum WhenValue {
	One(String),
	Many(Vec<String>),
}

fn default_progress_file() -> String {
	String::from("progress.md")
}

const fn default_fetch_parallel() -> usize {
	4
}
