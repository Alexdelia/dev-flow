use std::path::Path;
use std::time::Duration;

use crate::git::GitStep;

#[test]
fn new_is_unbounded_and_bounded_carries_the_duration() {
	let directory = Path::new("/work/feature-x");
	let plain = GitStep::new(directory, "status", &["status", "--porcelain"]);
	assert_eq!(plain.timeout, None);
	assert_eq!(plain.directory, directory);
	assert_eq!(plain.name, "status");
	assert_eq!(plain.argument, ["status", "--porcelain"]);

	let timeout = Duration::from_secs(5);
	let bounded = GitStep::bounded(directory, "status", &["status", "--porcelain"], timeout);
	assert_eq!(bounded.timeout, Some(timeout));
	assert_eq!(bounded.directory, directory);
	assert_eq!(bounded.name, "status");
	assert_eq!(bounded.argument, ["status", "--porcelain"]);
}
