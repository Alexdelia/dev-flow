use ui::Span;

use super::git::{COUNT, DIM, GONE, LABEL, ZERO, count, upstream};

#[test]
fn nonzero_count_styles_value_and_label() {
	let fragment = count("3", "dirty");
	assert_eq!(fragment.path(), "git");
	assert_eq!(
		fragment.span_list(),
		[Span::text(COUNT, "3"), Span::text(LABEL, " dirty")]
	);
}

#[test]
fn zero_and_missing_count_are_dim() {
	let zero = count("0", "to push");
	assert_eq!(zero.path(), "git");
	assert_eq!(zero.span_list(), [Span::text(ZERO, "0 to push")]);
	let dash = count("-", "to push");
	assert_eq!(dash.span_list(), [Span::text(ZERO, "- to push")]);
}

#[test]
fn upstream_gone_is_red_and_other_values_are_dim() {
	let gone = upstream("gone");
	assert_eq!(gone.path(), "git");
	assert_eq!(gone.span_list(), [Span::text(GONE, "gone")]);
	for word in ["present", "none"] {
		let fragment = upstream(word);
		assert_eq!(fragment.span_list(), [Span::text(DIM, word)]);
	}
}
