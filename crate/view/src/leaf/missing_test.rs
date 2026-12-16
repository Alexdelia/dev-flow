use ui::Span;

use super::missing::{DASH, missing};

#[test]
fn missing_value_is_a_single_dim_dash() {
	let fragment = missing();
	assert_eq!(fragment.path(), "missing");
	assert_eq!(fragment.span_list(), [Span::text(DASH, "-")]);
}
