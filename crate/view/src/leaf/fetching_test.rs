use ui::Span;

use super::fetching::{MARK, fetching};

#[test]
fn fetching_is_a_dim_mark_leaf() {
	let fragment = fetching();
	assert_eq!(fragment.path(), "fetching");
	assert_eq!(fragment.span_list(), [Span::Mark { style: MARK }]);
}
