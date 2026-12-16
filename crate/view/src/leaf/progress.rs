use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const DONE: StyleKey = StyleKey::new("progress.done");
pub(crate) const SEPARATOR: StyleKey = StyleKey::new("progress.separator");
pub(crate) const TOTAL: StyleKey = StyleKey::new("progress.total");
pub(crate) const ZERO: StyleKey = StyleKey::new("progress.zero");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Progress {
	pub(crate) done: u64,
	pub(crate) total: u64,
}

impl Progress {
	pub(crate) fn parse(task: Option<&str>) -> Option<Self> {
		let (done, total) = task?.split_once('/')?;
		if done.is_empty() || total.is_empty() || total.contains('/') {
			return None;
		}
		Some(Self {
			done: done.parse().ok()?,
			total: total.parse().ok()?,
		})
	}

	pub(crate) fn text(self) -> String {
		format!("{}/{}", self.done, self.total)
	}
}

impl Leaf for Progress {
	const PATH: &'static str = "progress";

	fn span_list(&self) -> Vec<Span> {
		if self.done == 0 {
			return vec![Span::text(ZERO, self.text())];
		}
		vec![
			Span::text(DONE, self.done.to_string()),
			Span::text(SEPARATOR, "/"),
			Span::text(TOTAL, self.total.to_string()),
		]
	}
}

pub(crate) fn progress(task: Option<&str>) -> Option<Fragment> {
	Progress::parse(task).map(Fragment::from)
}
