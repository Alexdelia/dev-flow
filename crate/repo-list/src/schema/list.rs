use std::collections::BTreeMap;

use serde::Deserialize;

use super::repo::RepoConfig;
use super::root::RootConfig;

pub const SUPPORTED_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize)]
pub struct RepoList {
	pub version: u32,
	pub root: Vec<RootConfig>,
	pub repo: BTreeMap<String, RepoConfig>,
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
