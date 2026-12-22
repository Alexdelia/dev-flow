use super::fold::folded;

#[test]
fn incident_message_folds_to_its_subject() {
	assert_eq!(
		folded("subject\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"),
		"subject"
	);
}

#[test]
fn trailer_lines_fold_whatever_their_case_and_indent() {
	assert_eq!(folded("fix: a\n  ASSISTED-BY: x\n"), "fix: a");
	assert_eq!(folded("fix: a\n\tco-authored-by: y \n\n"), "fix: a");
}

#[test]
fn human_co_author_folds_too() {
	assert_eq!(
		folded("fix: a\n\nCo-authored-by: Jane Doe <jane@example.com>"),
		"fix: a"
	);
}

#[test]
fn generated_line_folds_with_its_emoji() {
	assert_eq!(
		folded(
			"fix: a\n\n\u{1f916} Generated with [Claude Code](https://claude.com/claude-code)\n\nCo-Authored-By: Claude <noreply@anthropic.com>"
		),
		"fix: a"
	);
}

#[test]
fn body_line_stays_for_the_subject_check() {
	assert_eq!(
		folded("fix: a\n\nbody\nCo-Authored-By: x"),
		"fix: a\n\nbody"
	);
}

#[test]
fn trailing_whitespace_is_trimmed() {
	assert_eq!(folded("fix: a  \n \n"), "fix: a");
}
