use super::option_value::takes_separate_value;

#[test]
fn long_option_takes_a_separate_value_only_without_equal() {
	assert!(takes_separate_value("--author"));
	assert!(takes_separate_value("--fixup"));
	assert!(!takes_separate_value("--author=A <a@b>"));
	assert!(!takes_separate_value("--no-verify"));
	assert!(!takes_separate_value("--no-author"));
}

#[test]
fn short_cluster_takes_a_separate_value_when_it_ends_on_a_value_flag() {
	assert!(takes_separate_value("-m"));
	assert!(takes_separate_value("-am"));
	assert!(!takes_separate_value("-mfix"));
	assert!(!takes_separate_value("-a"));
	assert!(!takes_separate_value("-"));
	assert!(!takes_separate_value("fix"));
}

#[test]
fn short_stuck_value_hides_the_flag_after_it() {
	assert!(!takes_separate_value("-SkeyC"));
	assert!(!takes_separate_value("-uno"));
	assert!(!takes_separate_value("-S"));
}
