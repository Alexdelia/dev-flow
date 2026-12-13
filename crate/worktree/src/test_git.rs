use std::cell::RefCell;
use std::io;
use std::path::PathBuf;

use checkout::GitStep;

use crate::{Git, GitOutput};

#[derive(Debug, Default)]
pub(crate) struct FakeGit {
	pub(crate) call: RefCell<Vec<Vec<String>>>,
	pub(crate) directory: RefCell<Vec<PathBuf>>,
	pub(crate) name: RefCell<Vec<&'static str>>,
	pub(crate) output: RefCell<Vec<GitOutput>>,
}

impl FakeGit {
	pub(crate) fn new(output: Vec<GitOutput>) -> Self {
		Self {
			call: RefCell::new(Vec::new()),
			directory: RefCell::new(Vec::new()),
			name: RefCell::new(Vec::new()),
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

	pub(crate) fn directory_list(&self) -> Vec<PathBuf> {
		self.directory.borrow().clone()
	}

	pub(crate) fn name_list(&self) -> Vec<&'static str> {
		self.name.borrow().clone()
	}
}

impl Git for FakeGit {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		self.call.borrow_mut().push(step.argument.clone());
		self.directory.borrow_mut().push(step.directory.clone());
		self.name.borrow_mut().push(step.name);
		let mut output = self.output.borrow_mut();
		if output.is_empty() {
			return Ok(Self::passed(""));
		}
		Ok(output.remove(0))
	}
}
