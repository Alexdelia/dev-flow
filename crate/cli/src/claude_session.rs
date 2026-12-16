use std::fs;
use std::path::Path;

use crate::dispatch::Session;

pub(crate) fn argument_list(
	session: &Session<'_>,
	target: &Path,
	state_folder: Option<&Path>,
) -> Vec<String> {
	let Some(home) = session.home.as_deref() else {
		return fresh_argument_list(state_folder);
	};
	let Some(session_id) = latest_session(home, target) else {
		return fresh_argument_list(state_folder);
	};
	vec![String::from("--resume"), session_id]
}

fn fresh_argument_list(state_folder: Option<&Path>) -> Vec<String> {
	state_folder.map_or_else(Vec::new, |folder| {
		vec![format!("/resume-plan {}", folder.display())]
	})
}

fn latest_session(home: &Path, target: &Path) -> Option<String> {
	let encoded: String = target
		.to_string_lossy()
		.chars()
		.map(|character| {
			if character.is_ascii_alphanumeric() {
				character
			} else {
				'-'
			}
		})
		.collect();
	let directory = home.join(".claude").join("projects").join(encoded);
	let entry_list = fs::read_dir(directory).ok()?;
	entry_list
		.flatten()
		.filter_map(|entry| {
			let path = entry.path();
			if path.extension().and_then(|extension| extension.to_str()) != Some("jsonl") {
				return None;
			}
			let id = path.file_stem()?.to_str()?.to_owned();
			let modified = entry.metadata().ok()?.modified().ok()?;
			Some((modified, id))
		})
		.max_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)))
		.map(|(_, id)| id)
}
