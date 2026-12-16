use std::time::Duration;

use super::age::updated_age;

const DECEMBER_SIXTEEN: i64 = 1_797_379_200;

#[test]
fn updated_date_starts_at_midnight_utc() {
	let now = DECEMBER_SIXTEEN + 16_500;
	assert_eq!(
		updated_age(Some("2026-12-16"), now),
		Some(Duration::from_mins(275))
	);
	assert_eq!(
		updated_age(Some("2026-12-11"), now),
		Some(Duration::from_mins(7_475))
	);
}

#[test]
fn missing_or_malformed_updated_has_no_age() {
	for updated in [
		None,
		Some(""),
		Some("2026-12-16T10:00:00Z"),
		Some("2026-2-16"),
		Some("2026-02-30"),
		Some("not-a-date"),
	] {
		assert_eq!(updated_age(updated, DECEMBER_SIXTEEN), None, "{updated:?}");
	}
}

#[test]
fn future_date_clamps_to_zero() {
	let now = DECEMBER_SIXTEEN - 10;
	assert_eq!(
		updated_age(Some("2026-12-16"), now),
		Some(Duration::from_secs(0))
	);
}
