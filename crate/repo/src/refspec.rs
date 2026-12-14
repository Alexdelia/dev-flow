use std::path::Path;

use checkout::{Git, GitError, GitStep, step};

pub(crate) const FETCH_REFSPEC: &str = "+refs/heads/*:refs/remotes/origin/*";

pub(crate) fn set_fetch_refspec(git: &dyn Git, bare: &Path) -> Result<(), GitError> {
	let _ = step(
		git,
		&GitStep::new(
			bare,
			"config remote.origin.fetch",
			&["config", "remote.origin.fetch", FETCH_REFSPEC],
		),
	)?;
	Ok(())
}
