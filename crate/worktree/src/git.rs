use std::io;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct GitOutput {
	pub passed: bool,
	pub stdout: String,
	pub stderr: String,
}

pub trait Git {
	fn run(&self, directory: &Path, argument: &[&str]) -> io::Result<GitOutput>;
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

pub(crate) fn step(
	git: &dyn Git,
	directory: &Path,
	argument: &[&str],
	name: &'static str,
) -> Result<GitOutput, GitError> {
	let output = git.run(directory, argument).map_err(GitError::Spawn)?;
	if output.passed {
		Ok(output)
	} else {
		Err(GitError::Failed {
			step: name,
			stderr: output.stderr,
		})
	}
}
