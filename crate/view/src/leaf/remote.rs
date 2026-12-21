use serde::Serialize;
use ui::{Fragment, Leaf, Span, StyleKey};

use crate::leaf::section::SectionTone;

pub(crate) const DEFAULT: StyleKey = StyleKey::new("remote.default");
pub(crate) const ATTENTION: StyleKey = StyleKey::new("remote.attention");
pub(crate) const ACTIVE: StyleKey = StyleKey::new("remote.active");
pub(crate) const MUTED: StyleKey = StyleKey::new("remote.muted");
pub(crate) const GOOD: StyleKey = StyleKey::new("remote.good");
pub(crate) const BAD: StyleKey = StyleKey::new("remote.bad");

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct RemoteText {
	pub(crate) text: String,
	pub(crate) tone: Option<SectionTone>,
}

impl RemoteText {
	const fn style_key(&self) -> StyleKey {
		match self.tone {
			None => DEFAULT,
			Some(SectionTone::Attention) => ATTENTION,
			Some(SectionTone::Active) => ACTIVE,
			Some(SectionTone::Muted) => MUTED,
			Some(SectionTone::Good) => GOOD,
			Some(SectionTone::Bad) => BAD,
		}
	}
}

impl Leaf for RemoteText {
	const PATH: &'static str = "remote";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(self.style_key(), self.text.clone())]
	}
}

pub(crate) fn remote(text: &str, tone: Option<SectionTone>) -> Fragment {
	Fragment::from(RemoteText {
		text: text.to_owned(),
		tone,
	})
}
