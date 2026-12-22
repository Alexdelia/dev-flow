use super::subject::checked_subject;
use super::subject_refusal::SubjectRefusal;

fn refusal(subject: &str) -> SubjectRefusal {
	checked_subject(subject).expect_err(subject)
}

#[test]
fn conventional_subjects_pass() {
	let eighty = format!("fix: {tail}", tail = "a".repeat(75));
	for subject in [
		"fix: a",
		"feat(x): `y`",
		"doc: 1st",
		"ci(nix): bump",
		eighty.as_str(),
	] {
		assert_eq!(checked_subject(subject), Ok(()), "{subject}");
	}
}

#[test]
fn every_listed_type_passes() {
	for kind in [
		"feat", "fix", "refactor", "test", "doc", "docs", "chore", "dep", "perf", "build", "ci",
		"style",
	] {
		let subject = format!("{kind}: a");
		assert_eq!(checked_subject(&subject), Ok(()), "{subject}");
	}
}

#[test]
fn empty_subject_is_refused() {
	assert_eq!(refusal(""), SubjectRefusal::Empty);
}

#[test]
fn multi_line_subject_is_refused() {
	assert_eq!(refusal("fix: a\n\nbody"), SubjectRefusal::MultiLine);
	assert_eq!(refusal("fix: a\r"), SubjectRefusal::MultiLine);
}

#[test]
fn non_ascii_subject_is_refused() {
	assert_eq!(refusal("fix: a\u{e9}"), SubjectRefusal::NotAscii);
	assert_eq!(refusal("fix:\ta"), SubjectRefusal::NotAscii);
}

#[test]
fn subject_over_80_chars_is_refused() {
	let subject = format!("fix: {tail}", tail = "a".repeat(76));
	assert_eq!(refusal(&subject), SubjectRefusal::TooLong { length: 81 });
}

#[test]
fn subject_with_final_period_is_refused() {
	assert_eq!(refusal("fix: a."), SubjectRefusal::FinalPeriod);
}

#[test]
fn non_conventional_subject_is_refused() {
	for subject in [
		"msg", "fixed: a", "fix:a", "fix: A", "fix: ", "fix(): a", "fix(x: a", "Fix: a", "fix: -a",
	] {
		assert_eq!(
			refusal(subject),
			SubjectRefusal::NotConventional,
			"{subject}"
		);
	}
}

#[test]
fn checks_run_in_order() {
	assert_eq!(refusal("\u{e9}\nx."), SubjectRefusal::MultiLine);
	assert_eq!(refusal("\u{e9}."), SubjectRefusal::NotAscii);
	let long = format!("{tail}.", tail = "a".repeat(80));
	assert_eq!(refusal(&long), SubjectRefusal::TooLong { length: 81 });
	assert_eq!(refusal("msg."), SubjectRefusal::FinalPeriod);
}

#[test]
fn each_refusal_names_its_rule() {
	let reason_list = [
		SubjectRefusal::Empty,
		SubjectRefusal::MultiLine,
		SubjectRefusal::NotAscii,
		SubjectRefusal::TooLong { length: 81 },
		SubjectRefusal::FinalPeriod,
		SubjectRefusal::NotConventional,
	]
	.map(|refusal| refusal.reason());
	assert_eq!(
		reason_list,
		[
			"subject is empty",
			"subject holds more than 1 line",
			"subject holds a character outside printable ascii",
			"subject is 81 chars, at most 80",
			"subject ends with a period",
			"subject is not `type(scope): subject` with type one of feat fix refactor test doc docs chore dep perf build ci style, then a-z, 0-9 or a backtick",
		]
	);
}
