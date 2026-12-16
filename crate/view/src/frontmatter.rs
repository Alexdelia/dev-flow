use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Frontmatter {
	pub(crate) goal: Option<String>,
	pub(crate) repo: Option<String>,
	pub(crate) branch: Option<String>,
	pub(crate) status: Option<String>,
	pub(crate) task: Option<String>,
	pub(crate) wait: Option<String>,
	pub(crate) updated: Option<String>,
	pub(crate) next: Option<String>,
}

impl Frontmatter {
	pub(crate) fn parse(text: &str) -> Self {
		let mut frontmatter = Self::default();
		let mut fence_count = 0;
		for line in text.lines() {
			if line == "---" {
				fence_count += 1;
				if fence_count == 2 {
					break;
				}
				continue;
			}
			if fence_count != 1 {
				continue;
			}
			let Some((key, value)) = parse_field(line) else {
				continue;
			};
			if value.is_empty() {
				continue;
			}
			let Some(target) = frontmatter.field_mut(key) else {
				continue;
			};
			*target = Some(value);
		}
		frontmatter
	}

	fn field_mut(&mut self, key: &str) -> Option<&mut Option<String>> {
		match key {
			"goal" => Some(&mut self.goal),
			"repo" => Some(&mut self.repo),
			"branch" => Some(&mut self.branch),
			"status" => Some(&mut self.status),
			"task" => Some(&mut self.task),
			"wait" => Some(&mut self.wait),
			"updated" => Some(&mut self.updated),
			"next" => Some(&mut self.next),
			_ => None,
		}
	}
}

fn parse_field(line: &str) -> Option<(&str, String)> {
	let colon = line.find(':')?;
	let key = &line[..colon];
	if key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_lowercase()) {
		return None;
	}
	let mut value = &line[colon + 1..];
	if let Some(rest) = value.strip_prefix(' ') {
		value = rest;
	}
	let value = value
		.replace('\t', " ")
		.trim_end_matches([' ', '\r'])
		.to_owned();
	Some((key, value))
}

pub(crate) fn open_question_count(text: &str) -> usize {
	text.lines()
		.filter(|line| line.trim_end_matches([' ', '\t', '\r']) == "answer:")
		.count()
}

pub(crate) fn goal_names(text: &str) -> BTreeMap<String, String> {
	let mut name_by_number = BTreeMap::new();
	let mut in_sub_goal = false;
	for line in text.lines() {
		if line.starts_with("## ") {
			in_sub_goal = line == "## Sub-goal";
			continue;
		}
		if !in_sub_goal {
			continue;
		}
		let Some((number, name)) = numbered_line(line) else {
			continue;
		};
		let _ = name_by_number.insert(number.to_owned(), truncated_name(name));
	}
	name_by_number
}

fn numbered_line(line: &str) -> Option<(&str, &str)> {
	let digits = line.bytes().take_while(u8::is_ascii_digit).count();
	if digits == 0 || line.as_bytes().get(digits..digits + 2) != Some(b". ") {
		return None;
	}
	Some((&line[..digits], &line[digits + 2..]))
}

fn truncated_name(name: &str) -> String {
	let cut = [name.find(','), name.find(" (")]
		.into_iter()
		.flatten()
		.min()
		.unwrap_or(name.len());
	name[..cut].to_owned()
}
