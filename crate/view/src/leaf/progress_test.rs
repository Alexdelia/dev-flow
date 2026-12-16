use ui::Span;

use super::progress::{DONE, Progress, SEPARATOR, TOTAL, ZERO, progress};

#[test]
fn nonzero_progress_styles_done_separator_and_total() {
	let fragment = progress(Some("11/16")).expect("progress");
	assert_eq!(fragment.path(), "progress");
	assert_eq!(
		fragment.span_list(),
		[
			Span::text(DONE, "11"),
			Span::text(SEPARATOR, "/"),
			Span::text(TOTAL, "16"),
		]
	);
}

#[test]
fn zero_progress_is_one_dim_span() {
	for task in ["0/0", "0/23"] {
		let fragment = progress(Some(task)).expect("progress");
		assert_eq!(fragment.span_list(), [Span::text(ZERO, task)]);
	}
}

#[test]
fn malformed_or_missing_task_is_not_a_progress_value() {
	for task in [
		None,
		Some(""),
		Some("3"),
		Some("3/"),
		Some("/5"),
		Some("a/b"),
	] {
		assert_eq!(Progress::parse(task), None, "{task:?}");
	}
}
