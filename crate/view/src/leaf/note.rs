use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const TEXT: StyleKey = StyleKey::new("note.text");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct Note(pub(crate) String);

impl Leaf for Note {
	const PATH: &'static str = "note";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(TEXT, self.0.clone())]
	}
}

pub(crate) fn note(text: impl Into<String>) -> Fragment {
	Fragment::from(Note(text.into()))
}
