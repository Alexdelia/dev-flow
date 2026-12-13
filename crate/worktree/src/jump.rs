use std::io;
use std::path::{Path, PathBuf};

use checkout::Checkout;

use crate::cwd_file::write_cwd_file;
use crate::path::{PathError, path};

pub trait Picker {
	fn pick(&self, candidate: &[String]) -> io::Result<Option<String>>;
}

pub struct JumpRequest<'a> {
	pub checkout: &'a Checkout,
	pub branch: Option<&'a str>,
	pub picker: &'a dyn Picker,
	pub cwd_file: Option<&'a Path>,
}

#[derive(Debug)]
pub enum JumpError {
	Path(PathError),
	Pick(io::Error),
	CwdFile(io::Error),
}

impl JumpError {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Path(error) => error.reason(),
			Self::Pick(error) => format!("cannot pick a branch: {error}"),
			Self::CwdFile(error) => format!("cannot write the cwd file: {error}"),
		}
	}
}

pub fn jump(request: &JumpRequest<'_>) -> Result<Option<PathBuf>, JumpError> {
	let Some(branch) = chosen(request)? else {
		write_cwd(request, None).map_err(JumpError::CwdFile)?;
		return Ok(None);
	};
	let directory = path(request.checkout, &branch).map_err(JumpError::Path)?;
	write_cwd(request, Some(&directory)).map_err(JumpError::CwdFile)?;
	Ok(Some(directory))
}

fn chosen(request: &JumpRequest<'_>) -> Result<Option<String>, JumpError> {
	request.branch.map_or_else(
		|| pick(request).map_err(JumpError::Pick),
		|branch| Ok(Some(branch.to_owned())),
	)
}

fn pick(request: &JumpRequest<'_>) -> io::Result<Option<String>> {
	let candidate = request
		.checkout
		.remote_branch_without_worktree_list()
		.map_err(io::Error::other)?;
	request.picker.pick(&candidate)
}

fn write_cwd(request: &JumpRequest<'_>, directory: Option<&Path>) -> io::Result<()> {
	request
		.cwd_file
		.map_or(Ok(()), |path| write_cwd_file(path, directory))
}

impl std::fmt::Debug for JumpRequest<'_> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("JumpRequest")
			.field("branch", &self.branch)
			.field("cwd_file", &self.cwd_file)
			.finish_non_exhaustive()
	}
}
