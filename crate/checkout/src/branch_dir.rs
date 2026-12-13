#[must_use]
pub fn dir_name(branch: &str) -> String {
	branch.replace('/', "-")
}
