use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const COUNT: StyleKey = StyleKey::new("git.count");
pub(crate) const LABEL: StyleKey = StyleKey::new("git.label");
pub(crate) const ZERO: StyleKey = StyleKey::new("git.zero");
pub(crate) const DIM: StyleKey = StyleKey::new("git.dim");
pub(crate) const GONE: StyleKey = StyleKey::new("git.gone");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct GitCount {
	pub(crate) label: String,
	pub(crate) value: String,
}

impl Leaf for GitCount {
	const PATH: &'static str = "git";

	fn span_list(&self) -> Vec<Span> {
		match self.value.parse::<usize>() {
			Ok(0) | Err(_) => {
				vec![Span::text(ZERO, format!("{} {}", self.value, self.label))]
			}
			Ok(_) => vec![
				Span::text(COUNT, self.value.clone()),
				Span::text(LABEL, format!(" {}", self.label)),
			],
		}
	}
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct GitUpstream(pub(crate) String);

impl Leaf for GitUpstream {
	const PATH: &'static str = "git";

	fn span_list(&self) -> Vec<Span> {
		let key = if self.0 == "gone" { GONE } else { DIM };
		vec![Span::text(key, self.0.clone())]
	}
}

pub(crate) fn count(value: &str, label: &str) -> Fragment {
	Fragment::from(GitCount {
		label: label.to_owned(),
		value: value.to_owned(),
	})
}

pub(crate) fn upstream(value: &str) -> Fragment {
	Fragment::from(GitUpstream(value.to_owned()))
}
