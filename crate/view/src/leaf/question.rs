use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const COUNT: StyleKey = StyleKey::new("question.count");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct Question(pub(crate) usize);

impl Leaf for Question {
	const PATH: &'static str = "question";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(COUNT, format!("q{}", self.0))]
	}
}

pub(crate) fn question(count: usize) -> Fragment {
	Fragment::from(Question(count))
}
