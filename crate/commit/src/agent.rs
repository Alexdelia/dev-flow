use std::ffi::OsString;

const CLAUDE_CODE_VARIABLE: &str = "CLAUDECODE";
const OPENCODE_VARIABLE: &str = "OPENCODE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
	ClaudeCode,
	Opencode,
}

impl Agent {
	#[must_use]
	pub fn from_lookup(lookup: &dyn Fn(&str) -> Option<OsString>) -> Option<Self> {
		let set = |variable: &str| lookup(variable).is_some_and(|value| !value.is_empty());
		if set(CLAUDE_CODE_VARIABLE) {
			Some(Self::ClaudeCode)
		} else if set(OPENCODE_VARIABLE) {
			Some(Self::Opencode)
		} else {
			None
		}
	}

	#[must_use]
	pub const fn name(self) -> &'static str {
		match self {
			Self::ClaudeCode => "Claude Code",
			Self::Opencode => "opencode",
		}
	}

	#[must_use]
	pub const fn binary(self) -> &'static str {
		match self {
			Self::ClaudeCode => "claude-code",
			Self::Opencode => "opencode",
		}
	}

	#[must_use]
	pub const fn email(self) -> &'static str {
		match self {
			Self::ClaudeCode => "noreply@anthropic.com",
			Self::Opencode => "noreply@opencode.ai",
		}
	}
}
