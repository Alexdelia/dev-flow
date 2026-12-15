use std::path::{Path, PathBuf};

use crate::schema::{RepoConfig, RepoList, RootConfig};

#[derive(Debug)]
pub enum LookupError {
	UnknownRepo(String),
	NotInRepo(PathBuf),
	NoRoot(String),
	NoStateRoot(String),
}

impl LookupError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::UnknownRepo(name) => {
				format!("repo {name} is not in the repo list; add `devFlow.repo.{name}`")
			}
			Self::NotInRepo(path) => format!("{} is not under a configured root", path.display()),
			Self::NoRoot(name) => format!("no root holds repo {name} for the repo list"),
			Self::NoStateRoot(name) => format!("root of repo {name} has no `state_root`"),
		}
	}
}

impl RepoList {
	pub fn repo(&self, name: &str) -> Result<&RepoConfig, LookupError> {
		self.repo
			.get(name)
			.ok_or_else(|| LookupError::UnknownRepo(name.to_owned()))
	}

	pub fn repo_name_for_path(&self, cwd: &Path) -> Result<String, LookupError> {
		let resolved = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
		let mut best: Option<(usize, String)> = None;
		for root in &self.root {
			let root_path = root
				.path
				.canonicalize()
				.unwrap_or_else(|_| root.path.clone());
			let Ok(relative) = resolved.strip_prefix(&root_path) else {
				continue;
			};
			let Some(name) = relative
				.components()
				.next()
				.map(|component| component.as_os_str().to_string_lossy().into_owned())
			else {
				continue;
			};
			let candidate = (root_path.components().count(), name);
			if best.as_ref().is_none_or(|known| candidate.0 > known.0) {
				best = Some(candidate);
			}
		}
		best.map(|(_, name)| name)
			.ok_or_else(|| LookupError::NotInRepo(cwd.to_path_buf()))
	}

	pub fn root_for_repo(&self, name: &str) -> Result<&RootConfig, LookupError> {
		self.root
			.iter()
			.find(|root| root.path.join(name).is_dir())
			.ok_or_else(|| LookupError::NoRoot(name.to_owned()))
	}
}
