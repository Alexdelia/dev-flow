use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

pub(crate) const ATTENTION: StyleKey = StyleKey::new("section.attention");
pub(crate) const ATTENTION_COUNT: StyleKey = StyleKey::new("section.attention_count");
pub(crate) const ACTIVE: StyleKey = StyleKey::new("section.active");
pub(crate) const ACTIVE_COUNT: StyleKey = StyleKey::new("section.active_count");
pub(crate) const MUTED: StyleKey = StyleKey::new("section.muted");
pub(crate) const MUTED_COUNT: StyleKey = StyleKey::new("section.muted_count");
pub(crate) const GOOD: StyleKey = StyleKey::new("section.good");
pub(crate) const GOOD_COUNT: StyleKey = StyleKey::new("section.good_count");
pub(crate) const BAD: StyleKey = StyleKey::new("section.bad");
pub(crate) const BAD_COUNT: StyleKey = StyleKey::new("section.bad_count");
pub(crate) const ZERO: StyleKey = StyleKey::new("section.zero");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SectionTone {
	Attention,
	Active,
	Muted,
	Good,
	Bad,
}

impl From<repo_list::SectionTone> for SectionTone {
	fn from(tone: repo_list::SectionTone) -> Self {
		match tone {
			repo_list::SectionTone::Attention => Self::Attention,
			repo_list::SectionTone::Active => Self::Active,
			repo_list::SectionTone::Muted => Self::Muted,
			repo_list::SectionTone::Good => Self::Good,
			repo_list::SectionTone::Bad => Self::Bad,
		}
	}
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct SectionHeading {
	pub(crate) count: usize,
	pub(crate) name: String,
	pub(crate) tone: SectionTone,
}

impl SectionTone {
	const fn count_key(self) -> StyleKey {
		match self {
			Self::Attention => ATTENTION_COUNT,
			Self::Active => ACTIVE_COUNT,
			Self::Muted => MUTED_COUNT,
			Self::Good => GOOD_COUNT,
			Self::Bad => BAD_COUNT,
		}
	}

	const fn word_key(self) -> StyleKey {
		match self {
			Self::Attention => ATTENTION,
			Self::Active => ACTIVE,
			Self::Muted => MUTED,
			Self::Good => GOOD,
			Self::Bad => BAD,
		}
	}
}

impl Leaf for SectionHeading {
	const PATH: &'static str = "section";

	fn span_list(&self) -> Vec<Span> {
		let count_key = if self.count == 0 {
			ZERO
		} else {
			self.tone.count_key()
		};
		vec![
			Span::text(self.tone.word_key(), format!("{} ", self.name)),
			Span::text(count_key, self.count.to_string()),
		]
	}
}

pub(crate) fn section_heading(name: &str, tone: SectionTone, count: usize) -> Fragment {
	Fragment::from(SectionHeading {
		count,
		name: name.to_owned(),
		tone,
	})
}
