use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const COUNT: StyleKey = StyleKey::new("proposal.count");
pub(crate) const GAP: StyleKey = StyleKey::new("proposal.gap");
pub(crate) const WORD: StyleKey = StyleKey::new("proposal.word");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct Proposal(pub(crate) usize);

impl Leaf for Proposal {
	const PATH: &'static str = "proposal";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::text(COUNT, self.0.to_string()),
			Span::text(GAP, " "),
			Span::text(WORD, "proposals open"),
		]
	}
}

pub(crate) fn proposal(count: usize) -> Fragment {
	Fragment::from(Proposal(count))
}
