use std::cell::RefCell;
use std::io;
use std::path::Path;

use checkout::{Git, GitOutput};

#[derive(Debug, Default)]
pub(crate) struct FakeGit {
	pub(crate) call: RefCell<Vec<Vec<String>>>,
	pub(crate) output: RefCell<Vec<GitOutput>>,
}

impl FakeGit {
	pub(crate) fn new(output: Vec<GitOutput>) -> Self {
		Self {
			call: RefCell::new(Vec::new()),
			output: RefCell::new(output),
		}
	}

	pub(crate) fn passed(stdout: &str) -> GitOutput {
		GitOutput {
			passed: true,
			stdout: stdout.to_owned(),
			stderr: String::new(),
		}
	}

	pub(crate) fn failed(stderr: &str) -> GitOutput {
		GitOutput {
			passed: false,
			stdout: String::new(),
			stderr: stderr.to_owned(),
		}
	}

	pub(crate) fn command_list(&self) -> Vec<Vec<String>> {
		self.call.borrow().clone()
	}
}

impl Git for FakeGit {
	fn run(&self, _directory: &Path, argument: &[&str]) -> io::Result<GitOutput> {
		self.call
			.borrow_mut()
			.push(argument.iter().map(|item| (*item).to_owned()).collect());
		let mut output = self.output.borrow_mut();
		if output.is_empty() {
			return Ok(Self::passed(""));
		}
		Ok(output.remove(0))
	}
}
