use ui::Span;

use super::phase::{BLOCKED, BUILD, DONE, LAND, PLAN, REVIEW, SPEC, UNKNOWN, phase};

#[test]
fn known_status_words_keep_their_own_style() {
	let table = [
		("spec", SPEC),
		("plan", PLAN),
		("build", BUILD),
		("review", REVIEW),
		("land", LAND),
		("blocked", BLOCKED),
		("done", DONE),
	];
	for (word, key) in table {
		let fragment = phase(word);
		assert_eq!(fragment.path(), "phase");
		assert_eq!(fragment.span_list(), [Span::text(key, word)]);
	}
}

#[test]
fn unknown_status_keeps_its_raw_text_with_default_style() {
	let fragment = phase("paused");
	assert_eq!(fragment.span_list(), [Span::text(UNKNOWN, "paused")]);
}
