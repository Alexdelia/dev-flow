const LONG_PREFIX: &str = "--";
const SHORT_PREFIX: char = '-';
const SEPARATE_VALUE_LONG_OPTION_LIST: [&str; 14] = [
	"--file",
	"--author",
	"--date",
	"--message",
	"--reedit-message",
	"--reuse-message",
	"--fixup",
	"--squash",
	"--trailer",
	"--template",
	"--cleanup",
	"--unified",
	"--inter-hunk-context",
	"--pathspec-from-file",
];
pub(crate) const SEPARATE_VALUE_SHORT_OPTION_LIST: [char; 6] = ['F', 'm', 'c', 'C', 't', 'U'];
pub(crate) const STUCK_VALUE_SHORT_OPTION_LIST: [char; 2] = ['S', 'u'];

#[must_use]
pub fn takes_separate_value(option: &str) -> bool {
	if option.starts_with(LONG_PREFIX) {
		return SEPARATE_VALUE_LONG_OPTION_LIST.contains(&option);
	}
	let Some(cluster) = option.strip_prefix(SHORT_PREFIX) else {
		return false;
	};
	cluster
		.char_indices()
		.find(|(_, flag)| {
			SEPARATE_VALUE_SHORT_OPTION_LIST.contains(flag)
				|| STUCK_VALUE_SHORT_OPTION_LIST.contains(flag)
		})
		.is_some_and(|(index, flag)| {
			SEPARATE_VALUE_SHORT_OPTION_LIST.contains(&flag)
				&& index + flag.len_utf8() == cluster.len()
		})
}
