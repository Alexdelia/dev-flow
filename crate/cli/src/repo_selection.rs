use std::path::PathBuf;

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
	let list = loaded(session)?;
	let name = name_of(&list, session, arg)?;
	let config = list
		.repo(&name)
		.map_err(|error| CliError::usage(error.reason()))?
		.clone();
	if config.layout == Layout::Plain {
		return Err(CliError::usage(format!(
			"{name} is a plain checkout, it has no worktree"
		)));
	}
	let directory = list
		.root_for_repo(&name)
		.map_err(|error| CliError::usage(error.reason()))?
		.path
		.join(&name);
	let checkout = Checkout::open(directory.clone())
		.map_err(|error| CliError::io(format!("cannot read {}: {error}", directory.display())))?;
	Ok(Selected {
		checkout,
		config,
		directory,
		name,
	})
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

fn name_of(list: &RepoList, session: &Session<'_>, arg: &RepoArg) -> Result<String, CliError> {
	if let Some(name) = &arg.repo {
		return Ok(name.clone());
	}
	let cwd = session.cwd.as_deref().ok_or_else(|| {
		CliError::usage(format!("cannot read the current directory, {REPO_HINT}"))
	})?;
	list.repo_name_for_path(cwd)
		.map_err(|error| CliError::usage(format!("{}; {REPO_HINT}", error.reason())))
}
