use crate::subject_rule::{MAX_LENGTH, TYPE_LIST};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubjectRefusal {
	Empty,
	MultiLine,
	NotAscii,
	TooLong { length: usize },
	FinalPeriod,
	NotConventional,
}

impl SubjectRefusal {
	#[must_use]
	pub fn reason(&self) -> String {
		match self {
			Self::Empty => "subject is empty".to_owned(),
			Self::MultiLine => "subject holds more than 1 line".to_owned(),
			Self::NotAscii => "subject holds a character outside printable ascii".to_owned(),
			Self::TooLong { length } => {
				format!("subject is {length} chars, at most {MAX_LENGTH}")
			}
			Self::FinalPeriod => "subject ends with a period".to_owned(),
			Self::NotConventional => format!(
				"subject is not `type(scope): subject` with type one of {type_list}, then a-z, 0-9 or a backtick",
				type_list = TYPE_LIST.join(" ")
			),
		}
	}
}
