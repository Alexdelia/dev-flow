use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const IN_MOTION: StyleKey = StyleKey::new("section.in_motion");
pub(crate) const IN_MOTION_COUNT: StyleKey = StyleKey::new("section.in_motion_count");
pub(crate) const NEEDS_YOU: StyleKey = StyleKey::new("section.needs_you");
pub(crate) const NEEDS_YOU_COUNT: StyleKey = StyleKey::new("section.needs_you_count");
pub(crate) const NO_PLAN_DATA: StyleKey = StyleKey::new("section.no_plan_data");
pub(crate) const NO_PLAN_DATA_COUNT: StyleKey = StyleKey::new("section.no_plan_data_count");
pub(crate) const STALLED: StyleKey = StyleKey::new("section.stalled");
pub(crate) const STALLED_COUNT: StyleKey = StyleKey::new("section.stalled_count");
pub(crate) const ZERO: StyleKey = StyleKey::new("section.zero");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Section {
	InMotion,
	NeedsYou,
	NoPlanData,
	Stalled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct SectionHeading {
	pub(crate) count: usize,
	pub(crate) section: Section,
}

pub(crate) const DISPLAY_ORDER: [Section; 4] = [
	Section::NeedsYou,
	Section::InMotion,
	Section::Stalled,
	Section::NoPlanData,
];

impl Section {
	const fn count_key(self) -> StyleKey {
		match self {
			Self::InMotion => IN_MOTION_COUNT,
			Self::NeedsYou => NEEDS_YOU_COUNT,
			Self::NoPlanData => NO_PLAN_DATA_COUNT,
			Self::Stalled => STALLED_COUNT,
		}
	}

	pub(crate) const fn word(self) -> &'static str {
		match self {
			Self::InMotion => "in motion",
			Self::NeedsYou => "needs you",
			Self::NoPlanData => "no plan data",
			Self::Stalled => "stalled",
		}
	}

	const fn word_key(self) -> StyleKey {
		match self {
			Self::InMotion => IN_MOTION,
			Self::NeedsYou => NEEDS_YOU,
			Self::NoPlanData => NO_PLAN_DATA,
			Self::Stalled => STALLED,
		}
	}
}

impl Leaf for SectionHeading {
	const PATH: &'static str = "section";

	fn span_list(&self) -> Vec<Span> {
		let count_key = if self.count == 0 {
			ZERO
		} else {
			self.section.count_key()
		};
		vec![
			Span::text(self.section.word_key(), format!("{} ", self.section.word())),
			Span::text(count_key, self.count.to_string()),
		]
	}
}

pub(crate) fn section_heading(section: Section, count: usize) -> Fragment {
	Fragment::from(SectionHeading { count, section })
}
