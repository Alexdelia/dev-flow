use ui::Span;

use super::section::{
	DISPLAY_ORDER, IN_MOTION, IN_MOTION_COUNT, NEEDS_YOU, NEEDS_YOU_COUNT, NO_PLAN_DATA,
	NO_PLAN_DATA_COUNT, STALLED, STALLED_COUNT, Section, ZERO, section_heading,
};

#[test]
fn section_order_is_triage_order() {
	assert_eq!(
		DISPLAY_ORDER,
		[
			Section::NeedsYou,
			Section::InMotion,
			Section::Stalled,
			Section::NoPlanData,
		]
	);
}

#[test]
fn nonzero_heading_styles_word_and_count_separately() {
	let table = [
		(Section::NeedsYou, "needs you ", NEEDS_YOU, NEEDS_YOU_COUNT),
		(Section::InMotion, "in motion ", IN_MOTION, IN_MOTION_COUNT),
		(Section::Stalled, "stalled ", STALLED, STALLED_COUNT),
		(
			Section::NoPlanData,
			"no plan data ",
			NO_PLAN_DATA,
			NO_PLAN_DATA_COUNT,
		),
	];
	for (section, word, word_key, count_key) in table {
		let fragment = section_heading(section, 3);
		assert_eq!(fragment.path(), "section");
		assert_eq!(
			fragment.span_list(),
			[Span::text(word_key, word), Span::text(count_key, "3"),]
		);
	}
}

#[test]
fn zero_count_is_dim_for_every_section() {
	for section in DISPLAY_ORDER {
		let fragment = section_heading(section, 0);
		let span_list = fragment.span_list();
		assert_eq!(span_list.len(), 2);
		assert_eq!(span_list[1], Span::text(ZERO, "0"), "{section:?}");
	}
}
