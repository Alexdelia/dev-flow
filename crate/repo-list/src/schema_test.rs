use crate::schema::ParseError;
use crate::{Layout, RepoList};

const MINIMAL: &str = r#"{
	"version": 1,
	"root": [{ "path": "/home/alex/p", "state_root": "/home/alex/p/llm-state" }],
	"repo": { "nixconf": { "layout": "bare" } }
}"#;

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
				"default_branch": "develop",
				"hook": false,
				"link": { "AGENTS.md": "/nix/store/agents.md" },
				"seed": ["target"]
			}
		}
	}"#;
	let repo = RepoList::parse(text).expect("full list");
	let nixconf = repo.repo("nixconf").expect("repo");
	assert_eq!(nixconf.default_branch, "develop");
	assert!(!nixconf.hook);
	assert_eq!(
		nixconf.link.get("AGENTS.md").map(|path| path.to_str()),
		Some(Some("/nix/store/agents.md"))
	);
	assert_eq!(nixconf.seed, ["target"]);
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
