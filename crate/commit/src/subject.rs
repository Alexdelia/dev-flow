use crate::subject_refusal::SubjectRefusal;
use crate::subject_rule::{MAX_LENGTH, TYPE_LIST};

pub fn checked_subject(subject: &str) -> Result<(), SubjectRefusal> {
	if subject.is_empty() {
		return Err(SubjectRefusal::Empty);
	}
	if subject.contains(['\n', '\r']) {
		return Err(SubjectRefusal::MultiLine);
	}
	if !subject
		.chars()
		.all(|character| (' '..='~').contains(&character))
	{
		return Err(SubjectRefusal::NotAscii);
	}
	if subject.len() > MAX_LENGTH {
		return Err(SubjectRefusal::TooLong {
			length: subject.len(),
		});
	}
	if subject.ends_with('.') {
		return Err(SubjectRefusal::FinalPeriod);
	}
	if conventional(subject) {
		Ok(())
	} else {
		Err(SubjectRefusal::NotConventional)
	}
}

fn conventional(subject: &str) -> bool {
	let Some((head, description)) = subject.split_once(": ") else {
		return false;
	};
	let kind = match head.split_once('(') {
		Some((kind, scope)) => {
			let Some(scope) = scope.strip_suffix(')') else {
				return false;
			};
			if scope.is_empty() || scope.contains(['(', ')']) {
				return false;
			}
			kind
		}
		None => head,
	};
	TYPE_LIST.contains(&kind) && description.starts_with(description_start)
}

const fn description_start(character: char) -> bool {
	character.is_ascii_lowercase() || character.is_ascii_digit() || character == '`'
}
