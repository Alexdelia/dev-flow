const MAX_LENGTH: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelId(String);

impl ModelId {
	#[must_use]
	pub fn parsed(text: &str) -> Option<Self> {
		let printable = text
			.chars()
			.all(|character| ('!'..='~').contains(&character));
		(printable && (1..=MAX_LENGTH).contains(&text.len())).then(|| Self(text.to_owned()))
	}

	#[must_use]
	pub fn as_str(&self) -> &str {
		&self.0
	}
}

pub fn model_id(text: &str) -> Result<ModelId, String> {
	ModelId::parsed(text)
		.ok_or_else(|| format!("model id is 1 to {MAX_LENGTH} printable ascii chars without space"))
}
