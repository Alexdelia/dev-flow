use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const TEXT: StyleKey = StyleKey::new("muted.text");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct Muted(pub(crate) String);

impl Leaf for Muted {
	const PATH: &'static str = "muted";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(TEXT, self.0.clone())]
	}
}

pub(crate) fn muted(text: impl Into<String>) -> Fragment {
	Fragment::from(Muted(text.into()))
}
