use std::path::Path;

use checkout::{Git, GitError, GitStep, step};

pub(crate) const OBJECT_FORMAT: &str = "sha1";

pub(crate) fn object_format(git: &dyn Git, bare: &Path) -> Result<String, GitError> {
	step(
		git,
		&GitStep::new(
			bare,
			"rev-parse --show-object-format",
			&["rev-parse", "--show-object-format"],
		),
	)
	.map(|output| output.stdout.trim().to_owned())
}
