use ui::Span;

use super::failed::{MARK, failed};

#[test]
fn failed_is_a_red_mark_leaf() {
	let fragment = failed();
	assert_eq!(fragment.path(), "failed");
	assert_eq!(fragment.span_list(), [Span::Mark { style: MARK }]);
}
