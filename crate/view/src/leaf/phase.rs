use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const BLOCKED: StyleKey = StyleKey::new("phase.blocked");
pub(crate) const BUILD: StyleKey = StyleKey::new("phase.build");
pub(crate) const DONE: StyleKey = StyleKey::new("phase.done");
pub(crate) const LAND: StyleKey = StyleKey::new("phase.land");
pub(crate) const PLAN: StyleKey = StyleKey::new("phase.plan");
pub(crate) const REVIEW: StyleKey = StyleKey::new("phase.review");
pub(crate) const SPEC: StyleKey = StyleKey::new("phase.spec");
pub(crate) const UNKNOWN: StyleKey = StyleKey::new("phase.unknown");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct PhaseWord(pub(crate) String);

impl Leaf for PhaseWord {
	const PATH: &'static str = "phase";

	fn span_list(&self) -> Vec<Span> {
		let key = match self.0.as_str() {
			"blocked" => BLOCKED,
			"build" => BUILD,
			"done" => DONE,
			"land" => LAND,
			"plan" => PLAN,
			"review" => REVIEW,
			"spec" => SPEC,
			_ => UNKNOWN,
		};
		vec![Span::text(key, self.0.clone())]
	}
}

pub(crate) fn phase(word: &str) -> Fragment {
	Fragment::from(PhaseWord(word.to_owned()))
}
