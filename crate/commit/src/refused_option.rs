use crate::option_value::{SEPARATE_VALUE_SHORT_OPTION_LIST, STUCK_VALUE_SHORT_OPTION_LIST};

const REFUSED_LONG_NAME_LIST: [&str; 7] = [
	"message",
	"file",
	"template",
	"reedit-message",
	"reuse-message",
	"trailer",
	"edit",
];
const REFUSED_SHORT_OPTION_LIST: [char; 6] = ['m', 'F', 't', 'c', 'C', 'e'];
const FIXUP_NAME: &str = "fixup";
const REFUSED_FIXUP_PREFIX_LIST: [&str; 2] = ["amend:", "reword:"];
const MIN_PREFIX_LENGTH: usize = 3;

#[must_use]
pub fn refused_option(argument: &str, next: Option<&str>) -> bool {
	if let Some(long) = argument.strip_prefix("--") {
		return refused_long(long, next);
	}
	argument.strip_prefix('-').is_some_and(refused_cluster)
}

fn refused_long(long: &str, next: Option<&str>) -> bool {
	let (name, value) = match long.split_once('=') {
		Some((name, value)) => (name, Some(value)),
		None => (long, next),
	};
	if name.len() < MIN_PREFIX_LENGTH {
		return false;
	}
	let abbreviates = |option: &str| option.starts_with(name);
	REFUSED_LONG_NAME_LIST.into_iter().any(abbreviates)
		|| (abbreviates(FIXUP_NAME) && value.is_some_and(refused_fixup_value))
}

fn refused_fixup_value(value: &str) -> bool {
	REFUSED_FIXUP_PREFIX_LIST
		.iter()
		.any(|prefix| value.starts_with(prefix))
}

fn refused_cluster(cluster: &str) -> bool {
	cluster
		.chars()
		.find(|flag| {
			REFUSED_SHORT_OPTION_LIST.contains(flag)
				|| SEPARATE_VALUE_SHORT_OPTION_LIST.contains(flag)
				|| STUCK_VALUE_SHORT_OPTION_LIST.contains(flag)
		})
		.is_some_and(|flag| REFUSED_SHORT_OPTION_LIST.contains(&flag))
}
