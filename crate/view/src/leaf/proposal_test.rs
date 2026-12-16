use ui::Span;

use super::proposal::{COUNT, GAP, WORD, proposal};

#[test]
fn proposal_footer_spans_count_gap_and_words() {
	let fragment = proposal(45);
	assert_eq!(fragment.path(), "proposal");
	assert_eq!(
		fragment.span_list(),
		[
			Span::text(COUNT, "45"),
			Span::text(GAP, " "),
			Span::text(WORD, "proposals open"),
		]
	);
}
