use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct GitOutput {
	pub passed: bool,
	pub stdout: String,
	pub stderr: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitStep {
	pub name: &'static str,
	pub directory: PathBuf,
	pub argument: Vec<String>,
	pub timeout: Option<Duration>,
}

impl GitStep {
	#[must_use]
	pub fn new(directory: &Path, name: &'static str, argument: &[&str]) -> Self {
		Self {
			name,
			directory: directory.to_path_buf(),
			argument: argument.iter().map(|item| (*item).to_owned()).collect(),
			timeout: None,
		}
	}

	#[must_use]
	pub fn bounded(
		directory: &Path,
		name: &'static str,
		argument: &[&str],
		timeout: Duration,
	) -> Self {
		Self {
			timeout: Some(timeout),
			..Self::new(directory, name, argument)
		}
	}
}

pub trait Git {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput>;
}

#[derive(Debug)]
pub enum GitError {
	Spawn(io::Error),
	Failed { step: &'static str, stderr: String },
}

impl GitError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Spawn(error) => format!("cannot run git: {error}"),
			Self::Failed { step, stderr } => {
				let detail = stderr.trim();
				if detail.is_empty() {
					format!("git {step} failed")
				} else {
					format!("git {step} failed: {detail}")
				}
			}
		}
	}
}

pub fn step(git: &dyn Git, git_step: &GitStep) -> Result<GitOutput, GitError> {
	let output = git.run(git_step).map_err(GitError::Spawn)?;
	if output.passed {
		Ok(output)
	} else {
		Err(GitError::Failed {
			step: git_step.name,
			stderr: output.stderr,
		})
	}
}
