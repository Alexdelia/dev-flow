const TRAILER_PREFIX_LIST: [&str; 2] = ["co-authored-by:", "assisted-by:"];
const HARNESS_ATTRIBUTION: &str = "Generated with [Claude Code]";

#[must_use]
pub fn folded(message: &str) -> String {
	message
		.lines()
		.filter(|line| !attribution(line))
		.collect::<Vec<_>>()
		.join("\n")
		.trim_end()
		.to_owned()
}

fn attribution(line: &str) -> bool {
	let text = line.trim_start();
	line.contains(HARNESS_ATTRIBUTION)
		|| TRAILER_PREFIX_LIST.iter().any(|prefix| {
			text.get(..prefix.len())
				.is_some_and(|head| head.eq_ignore_ascii_case(prefix))
		})
}
