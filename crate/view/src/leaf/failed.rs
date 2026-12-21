use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const MARK: StyleKey = StyleKey::new("failed.mark");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Failed;

impl Leaf for Failed {
	const PATH: &'static str = "failed";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::Mark { style: MARK }]
	}
}

pub(crate) fn failed() -> Fragment {
	Fragment::from(Failed)
}
