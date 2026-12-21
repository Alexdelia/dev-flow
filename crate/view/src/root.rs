use std::path::Path;

use repo_list::{RepoList, RootConfig};

#[must_use]
pub fn roots(list: &RepoList) -> Vec<&RootConfig> {
	list.root.iter().filter(|root| root.path.is_dir()).collect()
}

#[must_use]
pub fn root_named<'a>(roots: &[&'a RootConfig], name: &str) -> Option<&'a RootConfig> {
	roots.iter().copied().find(|root| root.name == name)
}

#[must_use]
pub fn root_for_cwd<'a>(roots: &[&'a RootConfig], cwd: &Path) -> Option<&'a RootConfig> {
	let resolved = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
	roots
		.iter()
		.filter_map(|root| {
			let root_path = root
				.path
				.canonicalize()
				.unwrap_or_else(|_| root.path.clone());
			let _relative = resolved.strip_prefix(&root_path).ok()?;
			Some((root_path.components().count(), *root))
		})
		.max_by_key(|(depth, _root)| *depth)
		.map(|(_depth, root)| root)
}

#[must_use]
pub fn default_root<'a>(roots: &[&'a RootConfig]) -> Option<&'a RootConfig> {
	roots.iter().copied().find(|root| root.default)
}
