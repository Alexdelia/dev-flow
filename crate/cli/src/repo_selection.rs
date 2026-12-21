use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use checkout::Checkout;
use clap::Args;
use repo_list::{Layout, RepoConfig, RepoList};

use crate::dispatch::{CliError, Session};

const REPO_HINT: &str = "pass --repo";

#[derive(Debug, Args)]
pub(crate) struct RepoArg {
	#[arg(
		long,
		value_name = "NAME",
		help = "repo in the repo list, default the one holding the current directory"
	)]
	pub(crate) repo: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Selected {
	pub(crate) checkout: Checkout,
	pub(crate) config: RepoConfig,
	pub(crate) directory: PathBuf,
	pub(crate) name: String,
}

pub(crate) fn selected(session: &Session<'_>, arg: &RepoArg) -> Result<Selected, CliError> {
	selected_at(session, arg, session.cwd.as_deref())
}

pub(crate) fn selected_at(
	session: &Session<'_>,
	arg: &RepoArg,
	cwd: Option<&Path>,
) -> Result<Selected, CliError> {
	let list = loaded(session)?;
	let name = name_of(&list, arg, cwd)?;
	selected_named(&list, &name)
}

pub(crate) fn selected_checkout(
	session: &Session<'_>,
	arg: &RepoArg,
) -> Result<Selected, CliError> {
	let list = loaded(session)?;
	if let Some(name) = &arg.repo {
		return selected_named(&list, name);
	}
	let cwd = session.cwd.as_deref().ok_or_else(|| {
		CliError::usage(format!("cannot read the current directory, {REPO_HINT}"))
	})?;
	if let Ok(name) = list.repo_name_for_path(cwd)
		&& let Ok(config) = list.repo(&name)
	{
		if config.layout == Layout::Plain {
			return Err(plain_error(&name));
		}
		return selected_named(&list, &name);
	}
	discovered(cwd).ok_or_else(|| {
		CliError::usage(format!(
			"{} is in no bare checkout; {REPO_HINT}",
			cwd.display()
		))
	})
}

fn selected_named(list: &RepoList, name: &str) -> Result<Selected, CliError> {
	let config = list
		.repo(name)
		.map_err(|error| CliError::usage(error.reason()))?
		.clone();
	if config.layout == Layout::Plain {
		return Err(plain_error(name));
	}
	let directory = list
		.root_for_repo(name)
		.map_err(|error| CliError::usage(error.reason()))?
		.path
		.join(name);
	let checkout = Checkout::open(directory.clone())
		.map_err(|error| CliError::io(format!("cannot read {}: {error}", directory.display())))?;
	Ok(Selected {
		checkout,
		config,
		directory,
		name: name.to_owned(),
	})
}

fn discovered(cwd: &Path) -> Option<Selected> {
	cwd.ancestors()
		.filter(|ancestor| !ancestor.as_os_str().is_empty())
		.find_map(|ancestor| {
			let checkout = Checkout::open(ancestor.to_path_buf()).ok()?;
			let name = ancestor.file_name()?.to_string_lossy().into_owned();
			Some(Selected {
				checkout,
				config: default_config(),
				directory: ancestor.to_path_buf(),
				name,
			})
		})
}

fn default_config() -> RepoConfig {
	RepoConfig {
		layout: Layout::Bare,
		default_branch: String::from("main"),
		link: BTreeMap::new(),
		seed: Vec::new(),
		prune: Vec::new(),
		hook: true,
		hook_route: None,
		fetch: false,
		status_command: None,
		status_timeout_second: 20,
	}
}

fn plain_error(name: &str) -> CliError {
	CliError::usage(format!("{name} is a plain checkout, it has no worktree"))
}

pub(crate) fn loaded(session: &Session<'_>) -> Result<RepoList, CliError> {
	let path = session
		.config_path
		.clone()
		.ok_or_else(|| CliError::usage("no XDG_CONFIG_HOME or HOME for the repo list"))?;
	repo_list::load(&path).map_err(|error| CliError::usage(error.reason()))
}

pub(crate) fn link_directory(
	session: &Session<'_>,
	name: &str,
) -> Result<Option<PathBuf>, CliError> {
	session.data_home.as_deref().map_or(Ok(None), |data_home| {
		Ok(Some(worktree::default_link_dir(data_home, name)))
	})
}

fn name_of(list: &RepoList, arg: &RepoArg, cwd: Option<&Path>) -> Result<String, CliError> {
	if let Some(name) = &arg.repo {
		return Ok(name.clone());
	}
	let cwd = cwd.ok_or_else(|| {
		CliError::usage(format!("cannot read the current directory, {REPO_HINT}"))
	})?;
	list.repo_name_for_path(cwd)
		.map_err(|error| CliError::usage(format!("{}; {REPO_HINT}", error.reason())))
}
