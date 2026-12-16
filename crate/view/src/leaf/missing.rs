use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const DASH: StyleKey = StyleKey::new("missing.dash");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Missing;

impl Leaf for Missing {
	const PATH: &'static str = "missing";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(DASH, "-")]
	}
}

pub(crate) fn missing() -> Fragment {
	Fragment::from(Missing)
}
