use ui::Span;

use super::section::{
	ACTIVE, ACTIVE_COUNT, ATTENTION, ATTENTION_COUNT, BAD, BAD_COUNT, GOOD, GOOD_COUNT, MUTED,
	MUTED_COUNT, SectionTone, ZERO, section_heading,
};

#[test]
fn nonzero_heading_styles_word_and_count_separately() {
	let table = [
		(
			"needs you",
			SectionTone::Attention,
			"needs you ",
			ATTENTION,
			ATTENTION_COUNT,
		),
		(
			"in motion",
			SectionTone::Active,
			"in motion ",
			ACTIVE,
			ACTIVE_COUNT,
		),
		(
			"stalled",
			SectionTone::Muted,
			"stalled ",
			MUTED,
			MUTED_COUNT,
		),
		("done", SectionTone::Good, "done ", GOOD, GOOD_COUNT),
		("blocked", SectionTone::Bad, "blocked ", BAD, BAD_COUNT),
	];
	for (name, tone, word, word_key, count_key) in table {
		let fragment = section_heading(name, tone, 3);
		assert_eq!(fragment.path(), "section");
		assert_eq!(
			fragment.span_list(),
			[Span::text(word_key, word), Span::text(count_key, "3"),]
		);
	}
}

#[test]
fn zero_count_is_dim_for_every_tone() {
	let tone_list = [
		SectionTone::Attention,
		SectionTone::Active,
		SectionTone::Muted,
		SectionTone::Good,
		SectionTone::Bad,
	];
	for tone in tone_list {
		let fragment = section_heading("custom", tone, 0);
		let span_list = fragment.span_list();
		assert_eq!(span_list.len(), 2);
		assert_eq!(span_list[1], Span::text(ZERO, "0"), "{tone:?}");
	}
}
