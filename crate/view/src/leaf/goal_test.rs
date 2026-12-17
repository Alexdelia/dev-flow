use ui::Span;

use super::goal::{REF, goal};

#[test]
fn goal_reference_gets_the_g_prefix() {
	let fragment = goal("7");
	assert_eq!(fragment.path(), "goal");
	assert_eq!(fragment.span_list(), [Span::text(REF, "g7")]);
}
