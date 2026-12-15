use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::schema::{ParseError, RepoList, SUPPORTED_VERSION};

const CONFIG_DIR: &str = "dev-flow";
const CONFIG_FILE: &str = "repo-list.json";

#[derive(Debug)]
pub enum LoadError {
	Missing(PathBuf),
	Io(io::Error, PathBuf),
	Parse(ParseError, PathBuf),
}

impl LoadError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Missing(path) => format!("no repo list at {}", path.display()),
			Self::Io(error, path) => format!("{}: {error}", path.display()),
			Self::Parse(ParseError::Json(error), path) => {
				format!("{}: {error}", path.display())
			}
			Self::Parse(ParseError::Version(found), path) => format!(
				"{}: version {found}, this binary reads version {SUPPORTED_VERSION}; rebuild dev-flow",
				path.display()
			),
		}
	}
}

#[must_use]
pub fn default_path() -> Option<PathBuf> {
	config_home().map(|home| path_in(&home))
}

#[must_use]
pub fn path_in(config_home: &Path) -> PathBuf {
	config_home.join(CONFIG_DIR).join(CONFIG_FILE)
}

fn config_home() -> Option<PathBuf> {
	env::var_os("XDG_CONFIG_HOME")
		.filter(|value| !value.is_empty() && !is_relative(value))
		.map(PathBuf::from)
		.or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
}

fn is_relative(value: &OsString) -> bool {
	Path::new(value).is_relative()
}

pub fn load(path: &Path) -> Result<RepoList, LoadError> {
	let text = fs::read_to_string(path).map_err(|error| {
		if error.kind() == io::ErrorKind::NotFound {
			LoadError::Missing(path.to_path_buf())
		} else {
			LoadError::Io(error, path.to_path_buf())
		}
	})?;
	RepoList::parse(&text).map_err(|error| LoadError::Parse(error, path.to_path_buf()))
}

pub fn load_default() -> Result<RepoList, LoadError> {
	let path = default_path().ok_or_else(|| {
		LoadError::Missing(PathBuf::from("$XDG_CONFIG_HOME/dev-flow/repo-list.json"))
	})?;
	load(&path)
}
