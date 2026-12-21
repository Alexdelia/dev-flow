use crate::schema::ParseError;
use crate::{Layout, RepoList};

const MINIMAL: &str = r#"{
	"version": 1,
	"root": [{ "name": "p", "path": "/home/alex/p", "state_root": "/home/alex/p/llm-state" }],
	"repo": { "nixconf": { "layout": "bare" } }
}"#;

#[test]
fn root_name_parses() {
	let list = RepoList::parse(MINIMAL).expect("minimal list");
	assert_eq!(list.root[0].name, "p");
}

#[test]
fn root_without_name_is_refused() {
	let text = r#"{
		"version": 1,
		"root": [{ "path": "/home/alex/p", "state_root": null }],
		"repo": {}
	}"#;
	assert!(matches!(RepoList::parse(text), Err(ParseError::Json(_))));
}

#[test]
fn repo_defaults_are_main_tracked_and_hooked() {
	let list = RepoList::parse(MINIMAL).expect("minimal list");
	let repo = list.repo("nixconf").expect("nixconf");
	assert_eq!(repo.default_branch, "main");
	assert!(repo.hook);
	assert_eq!(repo.link, std::collections::BTreeMap::new());
	assert_eq!(repo.seed, [] as [String; 0]);
	assert_eq!(repo.prune, [] as [String; 0]);
	assert_eq!(repo.layout, Layout::Bare);
}

#[test]
fn slow_fields_default() {
	let list = RepoList::parse(MINIMAL).expect("minimal list");
	let repo = list.repo("nixconf").expect("nixconf");
	assert!(!repo.fetch);
	assert_eq!(repo.status_command, None);
	assert_eq!(repo.status_timeout_second, 20);
}

fn placeholder(name: &str) -> String {
	format!("{{{name}}}")
}

#[test]
fn slow_fields_parse() {
	let template = r#"{
		"version": 1,
		"root": [],
		"repo": {
			"black-mamba": {
				"layout": "bare",
				"fetch": true,
				"status_command": ["provider", "BRANCH", "FOLDER", "WORKTREE", "REPO"],
				"status_timeout_second": 5
			}
		}
	}"#;
	let text = template
		.replace("BRANCH", &placeholder("branch"))
		.replace("FOLDER", &placeholder("folder"))
		.replace("WORKTREE", &placeholder("worktree"))
		.replace("REPO", &placeholder("repo"));
	let list = RepoList::parse(&text).expect("slow list");
	let repo = list.repo("black-mamba").expect("black-mamba");
	assert!(repo.fetch);
	assert_eq!(
		repo.status_command,
		Some(vec![
			String::from("provider"),
			placeholder("branch"),
			placeholder("folder"),
			placeholder("worktree"),
			placeholder("repo")
		])
	);
	assert_eq!(repo.status_timeout_second, 5);
}

#[test]
fn plain_layout_parses() {
	let text = r#"{
		"version": 1,
		"root": [],
		"repo": { "llm-state": { "layout": "plain" } }
	}"#;
	let list = RepoList::parse(text).expect("plain list");
	assert_eq!(list.repo("llm-state").expect("repo").layout, Layout::Plain);
}

#[test]
fn link_and_seed_parse() {
	let text = r#"{
		"version": 1,
		"root": [],
		"repo": {
			"nixconf": {
				"layout": "bare",
				"default_branch": "release",
				"hook": false,
				"link": { "AGENTS.md": "/nix/store/agents.md" },
				"seed": ["target"]
			}
		}
	}"#;
	let repo = RepoList::parse(text).expect("full list");
	let nixconf = repo.repo("nixconf").expect("repo");
	assert_eq!(nixconf.default_branch, "release");
	assert!(!nixconf.hook);
	assert_eq!(
		nixconf.link.get("AGENTS.md").map(|path| path.to_str()),
		Some(Some("/nix/store/agents.md"))
	);
	assert_eq!(nixconf.seed, ["target"]);
}

#[test]
fn hook_route_parses_and_defaults_to_none() {
	let text = r#"{
		"version": 1,
		"root": [],
		"repo": {
			"blocked": { "layout": "bare", "hook": false, "hook_route": "other-tool worktree add" },
			"plain": { "layout": "bare" }
		}
	}"#;
	let list = RepoList::parse(text).expect("routed list");
	assert_eq!(
		list.repo("blocked").expect("blocked").hook_route.as_deref(),
		Some("other-tool worktree add")
	);
	assert_eq!(list.repo("plain").expect("plain").hook_route, None);
}

#[test]
fn prune_parses() {
	let text = r#"{
		"version": 1,
		"root": [],
		"repo": { "x": { "layout": "bare", "prune": ["documents", "*-shots"] } }
	}"#;
	let list = RepoList::parse(text).expect("pruned list");
	assert_eq!(
		list.repo("x").expect("repo").prune,
		["documents", "*-shots"]
	);
}

#[test]
fn unknown_version_is_refused() {
	let text = r#"{"version": 2, "root": [], "repo": {}}"#;
	match RepoList::parse(text) {
		Err(ParseError::Version(found)) => assert_eq!(found, 2),
		other => panic!("expected a version error, got {other:?}"),
	}
}

#[test]
fn broken_json_is_refused() {
	assert!(matches!(RepoList::parse("{"), Err(ParseError::Json(_))));
}

#[test]
fn unknown_layout_is_refused() {
	let text = r#"{"version": 1, "root": [], "repo": {"x": {"layout": "worktree"}}}"#;
	assert!(matches!(RepoList::parse(text), Err(ParseError::Json(_))));
}
