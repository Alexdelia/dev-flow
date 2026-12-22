const MAX_LENGTH: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effort(String);

impl Effort {
	#[must_use]
	pub fn parsed(text: &str) -> Option<Self> {
		let lowercase = text.chars().all(|character| character.is_ascii_lowercase());
		(lowercase && (1..=MAX_LENGTH).contains(&text.len())).then(|| Self(text.to_owned()))
	}

	#[must_use]
	pub fn as_str(&self) -> &str {
		&self.0
	}
}

pub fn effort(text: &str) -> Result<Effort, String> {
	Effort::parsed(text).ok_or_else(|| format!("effort is 1 to {MAX_LENGTH} chars of a-z"))
}
