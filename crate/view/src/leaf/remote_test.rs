use ui::Span;

use super::remote::{ACTIVE, ATTENTION, BAD, DEFAULT, GOOD, MUTED, remote};
use crate::leaf::section::SectionTone;

#[test]
fn remote_tone_picks_its_key() {
	let table = [
		(None, DEFAULT),
		(Some(SectionTone::Attention), ATTENTION),
		(Some(SectionTone::Active), ACTIVE),
		(Some(SectionTone::Muted), MUTED),
		(Some(SectionTone::Good), GOOD),
		(Some(SectionTone::Bad), BAD),
	];
	for (tone, key) in table {
		let fragment = remote("ok", tone);
		assert_eq!(fragment.path(), "remote");
		assert_eq!(fragment.span_list(), [Span::text(key, "ok")], "{tone:?}");
	}
}
