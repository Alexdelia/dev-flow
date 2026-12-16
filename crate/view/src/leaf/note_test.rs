use ui::Span;

use super::note::{TEXT, note};

#[test]
fn note_keeps_its_text_under_the_note_leaf() {
	let fragment = note("review Task 4");
	assert_eq!(fragment.path(), "note");
	assert_eq!(fragment.span_list(), [Span::text(TEXT, "review Task 4")]);
}
