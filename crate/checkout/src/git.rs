use std::io;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct GitOutput {
	pub passed: bool,
	pub stdout: String,
	pub stderr: String,
}

#[derive(Clone, Copy, Debug)]
pub struct GitStep<'a> {
	pub name: &'static str,
	pub argument: &'a [&'a str],
}

impl<'a> GitStep<'a> {
	#[must_use]
	pub const fn new(name: &'static str, argument: &'a [&'a str]) -> Self {
		Self { name, argument }
	}
}

pub trait Git {
	fn run(&self, directory: &Path, step: &GitStep<'_>) -> io::Result<GitOutput>;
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

pub fn step(
	git: &dyn Git,
	directory: &Path,
	git_step: &GitStep<'_>,
) -> Result<GitOutput, GitError> {
	let output = git.run(directory, git_step).map_err(GitError::Spawn)?;
	if output.passed {
		Ok(output)
	} else {
		Err(GitError::Failed {
			step: git_step.name,
			stderr: output.stderr,
		})
	}
}
