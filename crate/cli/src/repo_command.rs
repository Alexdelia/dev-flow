use std::path::PathBuf;

use clap::{Args, Subcommand};
use repo::AddRequest;

use crate::dispatch::{CliError, Session};
use crate::repo_selection;

const GIT_SUFFIX: &str = ".git";

#[derive(Debug, Subcommand)]
pub(crate) enum RepoCommand {
	#[command(about = "clone a repo bare into a configured root")]
	Add(AddArgs),
}

#[derive(Debug, Args)]
pub(crate) struct AddArgs {
	#[arg(value_name = "URL", help = "url of the repo to clone")]
	pub(crate) url: String,
	#[arg(value_name = "NAME", help = "repo folder name, default from the url")]
	pub(crate) name: Option<String>,
	#[arg(
		long,
		value_name = "PATH",
		help = "root receiving the repo, default the only root of the repo list"
	)]
	pub(crate) root: Option<PathBuf>,
}

pub(crate) fn run(command: &RepoCommand, session: &mut Session<'_>) -> Result<(), CliError> {
	match command {
		RepoCommand::Add(args) => add(args, session),
	}
}

fn add(args: &AddArgs, session: &mut Session<'_>) -> Result<(), CliError> {
	let list = repo_selection::loaded(session)?;
	let root = match &args.root {
		Some(root) => root.clone(),
		None => only_root(&list)?,
	};
	let name = match &args.name {
		Some(name) => name.clone(),
		None => url_name(&args.url)?,
	};
	if name.is_empty() {
		return Err(CliError::usage("the repo name cannot be empty"));
	}
	if name.contains('/') || name == "." || name == ".." {
		return Err(CliError::usage(format!("{name} is not a repo folder name")));
	}
	let directory = root.join(&name);
	let created = !directory.exists();
	std::fs::create_dir_all(&directory).map_err(|error| {
		CliError::cant_create(format!("cannot create {}: {error}", directory.display()))
	})?;
	let request = AddRequest {
		git: session.git,
		root: &directory,
		url: &args.url,
	};
	let main_dir = match repo::add(&request) {
		Ok(main_dir) => main_dir,
		Err(error) => {
			if created {
				cleanup_directory(&directory, &error.reason())?;
			}
			return Err(CliError::failure(error.reason()));
		}
	};
	session.warned(&format!("add `devFlow.repo.{name}` to the repo list"))?;
	session.printed(&main_dir.display().to_string())
}

fn cleanup_directory(directory: &std::path::Path, original: &str) -> Result<(), CliError> {
	std::fs::remove_dir_all(directory).map_err(|error| {
		CliError::io(format!(
			"{original}; cannot remove {}: {error}",
			directory.display()
		))
	})
}

fn only_root(list: &repo_list::RepoList) -> Result<PathBuf, CliError> {
	let [root] = list.root.as_slice() else {
		return Err(CliError::usage(
			"the repo list has several roots or none, pass --root",
		));
	};
	Ok(root.path.clone())
}

fn url_name(url: &str) -> Result<String, CliError> {
	let base = url.rsplit(['/', ':']).next().unwrap_or(url);
	let name = base.strip_suffix(GIT_SUFFIX).unwrap_or(base);
	if name.is_empty() {
		return Err(CliError::usage(format!("no repo name in {url}, pass NAME")));
	}
	Ok(name.to_owned())
}
