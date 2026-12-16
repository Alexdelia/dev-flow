use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const NAME: StyleKey = StyleKey::new("plan_id.name");
pub(crate) const SEPARATOR: StyleKey = StyleKey::new("plan_id.separator");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct PlanId {
	pub(crate) folder: String,
	pub(crate) repo: String,
}

impl Leaf for PlanId {
	const PATH: &'static str = "plan_id";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::text(NAME, self.repo.clone()),
			Span::text(SEPARATOR, "/"),
			Span::text(NAME, self.folder.clone()),
		]
	}
}

pub(crate) fn plan_id(repo: &str, folder: &str) -> Fragment {
	Fragment::from(PlanId {
		folder: folder.to_owned(),
		repo: repo.to_owned(),
	})
}
