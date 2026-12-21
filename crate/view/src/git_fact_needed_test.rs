use std::collections::BTreeSet;

use repo_list::{RepoList, RootConfig};

use crate::git_fact::needed_key_set;
use crate::test_support::{FakeSlow, Workspace, load_board};

#[test]
fn needed_keys_come_from_columns_and_section_conditions() {
	let text = r#"{"version":1,"root":[{"name":"dev","path":"/tmp","state_root":null,"column":["status","git.dirty"],"section":[{"name":"pushed","tone":"active","when":[{"git.unpushed":"0"},{"wait":"user"}]}]}],"repo":{}}"#;
	let list = RepoList::parse(text).expect("list");
	let root: &RootConfig = &list.root[0];
	let needed = needed_key_set(root);
	let expected: BTreeSet<String> = ["git.dirty", "git.unpushed"]
		.into_iter()
		.map(str::to_owned)
		.collect();
	assert_eq!(needed, expected);

	let default_text =
		r#"{"version":1,"root":[{"name":"p","path":"/tmp","state_root":null}],"repo":{}}"#;
	let default_list = RepoList::parse(default_text).expect("list");
	assert!(needed_key_set(&default_list.root[0]).is_empty());
}

#[test]
fn default_root_board_makes_zero_git_calls() {
	let workspace = Workspace::new();
	let _fixture = workspace.bare_repo("dev", &["main", "feature/x"]);
	let list = workspace.list();
	let slow = FakeSlow::default();
	let board = load_board(&list, "p", &[], &slow);
	assert_eq!(board.rows().len(), 1);
	assert!(slow.git_call_list.lock().expect("lock").is_empty());

	let text = format!(
		r#"{{"version":1,"root":[{{"name":"dev","path":"{}","state_root":null,"column":["git.dirty"]}}],"repo":{{"dev":{{"layout":"bare"}}}}}}"#,
		workspace.p_root.display()
	);
	let list = RepoList::parse(&text).expect("list");
	let slow = FakeSlow::default();
	let column_board = load_board(&list, "dev", &[], &slow);
	assert_eq!(column_board.rows().len(), 1);
	assert_eq!(slow.git_call_list.lock().expect("lock").len(), 1);
}
