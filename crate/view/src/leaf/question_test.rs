use ui::Span;

use super::question::{COUNT, question};

#[test]
fn question_count_renders_as_one_yellow_word() {
	let fragment = question(3);
	assert_eq!(fragment.path(), "question");
	assert_eq!(fragment.span_list(), [Span::text(COUNT, "q3")]);
}
