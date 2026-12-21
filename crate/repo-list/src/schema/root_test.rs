use std::collections::BTreeMap;

use crate::{PlanSource, RepoList, SectionTone, WhenValue};

const VIEW_LIST: &str = r#"{
	"version": 1,
	"root": [
		{
			"name": "p",
			"path": "/home/alex/p",
			"state_root": "/home/alex/p/llm-state",
			"default": true,
			"plan": {
				"source": "worktree",
				"progress_file": "{folder}-PROGRESS.md",
				"question_file": "{folder}-QUESTION.md"
			},
			"section": [
				{
					"name": "needs you",
					"tone": "attention",
					"when": [
						{"wait": "user", "plan": "present"},
						{"session": ["waiting", "working"]},
						{"git.unpushed": ">0"}
					],
					"hint": "open {worktree}"
				}
			],
			"column": ["status", "git.dirty"]
		}
	],
	"repo": {}
}"#;

#[test]
fn root_view_fields_default_when_absent() {
	let text = r#"{
		"version": 1,
		"root": [{"name": "p", "path": "/home/alex/p", "state_root": null}],
		"repo": {}
	}"#;
	let list = RepoList::parse(text).expect("minimal list");
	let root = &list.root[0];
	assert!(!root.default);
	assert_eq!(root.plan, None);
	assert_eq!(root.section, None);
	assert_eq!(root.column, None);
	assert_eq!(root.fetch_parallel, 4);
}

#[test]
fn fetch_parallel_defaults_and_parses() {
	let text = r#"{
		"version": 1,
		"root": [{"name": "p", "path": "/home/alex/p", "state_root": null, "fetch_parallel": 2}],
		"repo": {}
	}"#;
	let list = RepoList::parse(text).expect("parallel list");
	assert_eq!(list.root[0].fetch_parallel, 2);
}

#[test]
fn root_view_fields_parse() {
	let list = RepoList::parse(VIEW_LIST).expect("view list");
	let root = &list.root[0];
	assert!(root.default);
	let plan = root.plan.as_ref().expect("plan");
	assert_eq!(plan.source, PlanSource::Worktree);
	assert_eq!(plan.progress_file, "{folder}-PROGRESS.md");
	assert_eq!(plan.question_file.as_deref(), Some("{folder}-QUESTION.md"));
	let section = &root.section.as_ref().expect("section")[0];
	assert_eq!(section.name, "needs you");
	assert_eq!(section.tone, SectionTone::Attention);
	assert_eq!(section.hint.as_deref(), Some("open {worktree}"));
	assert_eq!(
		root.column,
		Some(vec![String::from("status"), String::from("git.dirty")])
	);
	assert_eq!(
		section.when[0].get("wait"),
		Some(&WhenValue::One(String::from("user")))
	);
	assert_eq!(
		section.when[1].get("session"),
		Some(&WhenValue::Many(vec![
			String::from("waiting"),
			String::from("working")
		]))
	);
	assert_eq!(
		section.when[2].get("git.unpushed"),
		Some(&WhenValue::One(String::from(">0")))
	);
}

#[test]
fn plan_defaults_state_root_and_progress_file() {
	let text = r#"{
		"version": 1,
		"root": [{"name": "p", "path": "/home/alex/p", "state_root": null, "plan": {}}],
		"repo": {}
	}"#;
	let list = RepoList::parse(text).expect("plan defaults");
	let plan = list.root[0].plan.as_ref().expect("plan");
	assert_eq!(plan.source, PlanSource::StateRoot);
	assert_eq!(plan.progress_file, "progress.md");
	assert_eq!(plan.question_file, None);
	assert_eq!(
		plan,
		&crate::PlanConfig {
			source: PlanSource::StateRoot,
			progress_file: String::from("progress.md"),
			question_file: None,
		}
	);
}

#[test]
fn section_tone_and_when_list_parse() {
	let text = r#"{
		"version": 1,
		"root": [{
			"name": "p",
			"path": "/home/alex/p",
			"state_root": null,
			"section": [
				{"name": "a", "tone": "active", "when": []},
				{"name": "b", "tone": "muted"},
				{"name": "c", "tone": "good", "when": [{"remote.ci": "green"}]},
				{"name": "d", "tone": "bad", "when": [{"remote.ci": ["red", "old"]}]}
			]
		}],
		"repo": {}
	}"#;
	let list = RepoList::parse(text).expect("sections");
	let sections = list.root[0].section.as_ref().expect("sections");
	let tone_list: Vec<SectionTone> = sections.iter().map(|section| section.tone).collect();
	assert_eq!(
		tone_list,
		[
			SectionTone::Active,
			SectionTone::Muted,
			SectionTone::Good,
			SectionTone::Bad
		]
	);
	assert_eq!(sections[0].when, Vec::<BTreeMap<String, WhenValue>>::new());
	assert_eq!(sections[1].when, Vec::<BTreeMap<String, WhenValue>>::new());
	assert_eq!(
		sections[3].when[0],
		BTreeMap::from([(
			String::from("remote.ci"),
			WhenValue::Many(vec![String::from("red"), String::from("old")])
		)])
	);
}

#[test]
fn invalid_tone_is_refused() {
	let text = r#"{
		"version": 1,
		"root": [{
			"name": "p",
			"path": "/home/alex/p",
			"state_root": null,
			"section": [{"name": "a", "tone": "fancy"}]
		}],
		"repo": {}
	}"#;
	assert!(matches!(
		RepoList::parse(text),
		Err(crate::schema::ParseError::Json(_))
	));
}
