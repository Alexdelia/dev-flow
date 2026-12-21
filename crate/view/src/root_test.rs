use std::fs;
use std::path::Path;

use repo_list::RepoList;
use tempfile::TempDir;

use crate::root::{default_root, root_for_cwd, root_named, roots};

fn list(temp: &TempDir) -> RepoList {
	let p = temp.path().join("p");
	let dev = temp.path().join("dev");
	fs::create_dir_all(&p).expect("p dir");
	fs::create_dir_all(&dev).expect("dev dir");
	let text = format!(
		r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":null,"default":true}},{{"name":"dev","path":"{}","state_root":null}},{{"name":"gone","path":"{}","state_root":null}}],"repo":{{}}}}"#,
		p.display(),
		dev.display(),
		temp.path().join("missing").display()
	);
	RepoList::parse(&text).expect("list")
}

#[test]
fn unexisting_root_path_is_not_offered() {
	let temp = TempDir::new().expect("temp");
	let list = list(&temp);
	let offered = roots(&list);
	let names: Vec<&str> = offered.iter().map(|root| root.name.as_str()).collect();
	assert_eq!(names, ["p", "dev"]);
	assert!(root_named(&offered, "gone").is_none());
	assert_eq!(
		root_named(&offered, "dev").map(|root| root.name.as_str()),
		Some("dev")
	);
}

#[test]
fn cwd_root_picks_the_deepest_root() {
	let temp = TempDir::new().expect("temp");
	let list = list(&temp);
	let offered = roots(&list);
	let inside = temp.path().join("p").join("repo").join("branch");
	fs::create_dir_all(&inside).expect("inside");
	let picked = root_for_cwd(&offered, &inside).expect("root");
	assert_eq!(picked.name, "p");
	let outside = temp.path().join("elsewhere");
	fs::create_dir_all(&outside).expect("outside");
	assert!(root_for_cwd(&offered, &outside).is_none());
	assert!(root_for_cwd(&offered, Path::new("/")).is_none());
}

#[test]
fn default_root_is_the_marked_root() {
	let temp = TempDir::new().expect("temp");
	let list = list(&temp);
	let offered = roots(&list);
	let picked = default_root(&offered).expect("default");
	assert_eq!(picked.name, "p");
}
