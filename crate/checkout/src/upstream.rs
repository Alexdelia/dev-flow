const MERGE_KEY: &str = "merge";
const REMOTE_KEY: &str = "remote";

pub(crate) fn merge_ref(config: &str, branch: &str) -> Option<String> {
	branch_value(config, branch, MERGE_KEY)
}

pub(crate) fn remote(config: &str, branch: &str) -> Option<String> {
	branch_value(config, branch, REMOTE_KEY)
}

fn branch_value(config: &str, branch: &str, wanted: &str) -> Option<String> {
	config
		.lines()
		.map(str::trim)
		.skip_while(|line| branch_section(line) != Some(branch))
		.skip(1)
		.take_while(|line| !line.starts_with('['))
		.filter_map(|line| line.split_once('='))
		.find(|(key, _)| key.trim().eq_ignore_ascii_case(wanted))
		.map(|(_, value)| value.trim().to_owned())
}

fn branch_section(line: &str) -> Option<&str> {
	line.strip_prefix('[')
		.and_then(|rest| rest.strip_suffix(']'))
		.and_then(|inner| inner.trim().split_once(char::is_whitespace))
		.filter(|(kind, _)| kind.eq_ignore_ascii_case("branch"))
		.and_then(|(_, name)| name.trim().strip_prefix('"'))
		.and_then(|name| name.strip_suffix('"'))
}
