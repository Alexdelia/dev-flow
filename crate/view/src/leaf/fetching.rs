use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const MARK: StyleKey = StyleKey::new("fetching.mark");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Fetching;

impl Leaf for Fetching {
	const PATH: &'static str = "fetching";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::Mark { style: MARK }]
	}
}

pub(crate) fn fetching() -> Fragment {
	Fragment::from(Fetching)
}
