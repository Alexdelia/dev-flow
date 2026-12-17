use ui::Span;

use super::muted::{TEXT, muted};

#[test]
fn muted_text_keeps_its_word() {
	let fragment = muted("none");
	assert_eq!(fragment.path(), "muted");
	assert_eq!(fragment.span_list(), [Span::text(TEXT, "none")]);
}
