use std::path::PathBuf;

use checkout::dir_name;

use crate::lookup::LookupError;
use crate::schema::RepoList;

const REPO_DIR: &str = "repo";
const BRANCH_DIR: &str = "branch";

impl RepoList {
	pub fn state_folder(&self, name: &str, branch: &str) -> Result<PathBuf, LookupError> {
		let root = self.root_for_repo(name)?;
		let state_root = root
			.state_root
			.as_ref()
			.ok_or_else(|| LookupError::NoStateRoot(name.to_owned()))?;
		Ok(state_root
			.join(REPO_DIR)
			.join(name)
			.join(BRANCH_DIR)
			.join(dir_name(branch)))
	}
}
