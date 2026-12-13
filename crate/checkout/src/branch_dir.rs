pub(crate) fn dir_name(branch: &str) -> String {
	branch.replace('/', "-")
}
