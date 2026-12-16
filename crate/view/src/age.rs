use std::time::Duration;

use jiff::civil::Date;
use jiff::tz::TimeZone;

pub(crate) fn updated_age(updated: Option<&str>, now_second: i64) -> Option<Duration> {
	let date = parse_date(updated?)?;
	let start = date
		.to_zoned_datetime(TimeZone::UTC)
		.ok()?
		.timestamp()
		.as_second();
	let elapsed = now_second.checked_sub(start)?.max(0);
	let second = u64::try_from(elapsed).ok()?;
	Some(Duration::from_secs(second))
}

fn parse_date(text: &str) -> Option<Date> {
	let bytes = text.as_bytes();
	if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
		return None;
	}
	if [0, 1, 2, 3, 5, 6, 8, 9]
		.into_iter()
		.any(|index| !bytes[index].is_ascii_digit())
	{
		return None;
	}
	let year = text.get(0..4)?.parse().ok()?;
	let month = text.get(5..7)?.parse().ok()?;
	let day = text.get(8..10)?.parse().ok()?;
	Date::new(year, month, day).ok()
}
