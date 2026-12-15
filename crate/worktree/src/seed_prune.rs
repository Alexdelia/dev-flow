use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub(crate) fn entry_pruned(entry: &Path, pattern_list: &[String]) -> bool {
	let name = entry.file_name().unwrap_or(entry.as_os_str());
	is_pruned(name, pattern_list)
		|| pattern_list
			.iter()
			.any(|pattern| entry.starts_with(pattern))
}

pub(crate) fn is_pruned(name: &OsStr, pattern_list: &[String]) -> bool {
	pattern_list
		.iter()
		.any(|pattern| matches(pattern.as_bytes(), name.as_bytes()))
}

fn matches(pattern: &[u8], name: &[u8]) -> bool {
	match (pattern.split_first(), name.split_first()) {
		(None, _) => name.is_empty(),
		(Some((b'*', rest)), _) => {
			matches(rest, name)
				|| name
					.split_first()
					.is_some_and(|(_, tail)| matches(pattern, tail))
		}
		(Some((b'[', rest)), Some((byte, tail))) => {
			rest.iter().position(|item| *item == b']').map_or_else(
				|| *byte == b'[' && matches(rest, tail),
				|end| in_class(&rest[..end], *byte) && matches(&rest[end + 1..], tail),
			)
		}
		(Some((expected, rest)), Some((byte, tail))) => expected == byte && matches(rest, tail),
		(Some(_), None) => false,
	}
}

fn in_class(class: &[u8], byte: u8) -> bool {
	match class {
		[low, b'-', high, rest @ ..] => (*low..=*high).contains(&byte) || in_class(rest, byte),
		[single, rest @ ..] => *single == byte || in_class(rest, byte),
		[] => false,
	}
}
