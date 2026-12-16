use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Totals {
	tokens: u64,
	wall_ms: u64,
	cost_usd: f64,
}

impl Totals {
	fn add(&mut self, value: &Value) {
		self.tokens += unsigned(value.get("input_tokens"))
			+ unsigned(value.get("cache_write_tokens"))
			+ unsigned(value.get("cache_read_tokens"))
			+ unsigned(value.get("output_tokens"));
		self.wall_ms += unsigned(value.get("wall_ms"));
		self.cost_usd += value.get("cost_usd").and_then(Value::as_f64).unwrap_or(0.0);
	}

	fn line(&self) -> String {
		let tenths = (self.wall_ms + 3_000) / 6_000;
		let mut line = format!(
			"usage {} tok  {}.{} min",
			self.tokens,
			tenths / 10,
			tenths % 10
		);
		if self.cost_usd != 0.0 {
			let _ = write!(line, "  {:.2} usd", self.cost_usd);
		}
		line
	}
}

fn unsigned(value: Option<&Value>) -> u64 {
	value.and_then(Value::as_u64).unwrap_or(0)
}

pub(crate) fn summary_map(state_root: &Path) -> BTreeMap<String, String> {
	let mut totals_by_plan: BTreeMap<String, Totals> = BTreeMap::new();
	let usage_dir = state_root.join("usage");
	let Ok(directory_list) = fs::read_dir(usage_dir) else {
		return BTreeMap::new();
	};
	for directory_entry in directory_list.flatten() {
		let Ok(file_list) = fs::read_dir(directory_entry.path()) else {
			continue;
		};
		for file_entry in file_list.flatten() {
			let path = file_entry.path();
			if path.extension().and_then(|extension| extension.to_str()) != Some("jsonl") {
				continue;
			}
			let Ok(text) = fs::read_to_string(path) else {
				continue;
			};
			for line in text.lines() {
				let Ok(value) = serde_json::from_str::<Value>(line) else {
					continue;
				};
				let Some(plan) = value.get("plan").and_then(Value::as_str) else {
					continue;
				};
				totals_by_plan
					.entry(plan.to_owned())
					.or_default()
					.add(&value);
			}
		}
	}
	totals_by_plan
		.into_iter()
		.map(|(plan, totals)| (plan, totals.line()))
		.collect()
}

pub(crate) fn proposal_count(state_root: &Path) -> usize {
	let directory = state_root.join("proposal");
	let Ok(entries) = fs::read_dir(directory) else {
		return 0;
	};
	entries
		.flatten()
		.filter(|entry| {
			let path = entry.path();
			path.is_file()
				&& path.extension().and_then(|extension| extension.to_str()) == Some("md")
		})
		.count()
}
