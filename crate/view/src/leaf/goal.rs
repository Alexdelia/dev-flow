use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const REF: StyleKey = StyleKey::new("goal.ref");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct GoalReference(pub(crate) String);

impl Leaf for GoalReference {
	const PATH: &'static str = "goal";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(REF, format!("g{}", self.0))]
	}
}

pub(crate) fn goal(reference: &str) -> Fragment {
	Fragment::from(GoalReference(reference.to_owned()))
}
