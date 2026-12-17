use ui::Span;

use super::plan_id::{NAME, SEPARATOR, plan_id};

#[test]
fn plan_id_spans_repo_separator_and_folder() {
	let fragment = plan_id("dev-flow", "view-output");
	assert_eq!(fragment.path(), "plan_id");
	assert_eq!(
		fragment.span_list(),
		[
			Span::text(NAME, "dev-flow"),
			Span::text(SEPARATOR, "/"),
			Span::text(NAME, "view-output"),
		]
	);
}
