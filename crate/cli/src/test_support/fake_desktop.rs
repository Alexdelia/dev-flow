use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use crate::desktop::Desktop;

pub(crate) type FakeRename = (String, String);
pub(crate) type FakeOpen = (String, PathBuf, Vec<String>);

#[derive(Debug, Default)]
pub(crate) struct FakeDesktop {
	pub(crate) activity: RefCell<Option<String>>,
	pub(crate) current_failure: RefCell<bool>,
	pub(crate) current_call: RefCell<usize>,
	pub(crate) rename_call: RefCell<Vec<FakeRename>>,
	pub(crate) rename_failure: RefCell<bool>,
	pub(crate) activate_call: RefCell<Vec<String>>,
	pub(crate) open_call: RefCell<Vec<FakeOpen>>,
	pub(crate) operation_failure: RefCell<Option<String>>,
}

impl Desktop for FakeDesktop {
	fn current_activity(&self) -> io::Result<Option<String>> {
		*self.current_call.borrow_mut() += 1;
		if *self.current_failure.borrow() {
			return Err(io::Error::other("no desktop"));
		}
		Ok(self.activity.borrow().clone())
	}

	fn rename_activity(&self, old: &str, new: &str) -> io::Result<()> {
		self.rename_call
			.borrow_mut()
			.push((old.to_owned(), new.to_owned()));
		if *self.rename_failure.borrow() {
			return Err(io::Error::other("rename failed"));
		}
		Ok(())
	}

	fn activate_activity(&self, name: &str) -> io::Result<()> {
		self.activate_call.borrow_mut().push(name.to_owned());
		self.fail_operation()
	}

	fn open_activity(
		&self,
		name: &str,
		directory: &Path,
		claude_argument_list: &[String],
	) -> io::Result<()> {
		self.open_call.borrow_mut().push((
			name.to_owned(),
			directory.to_path_buf(),
			claude_argument_list.to_vec(),
		));
		self.fail_operation()
	}
}

impl FakeDesktop {
	fn fail_operation(&self) -> io::Result<()> {
		match self.operation_failure.borrow().as_deref() {
			Some(message) => Err(io::Error::other(message)),
			None => Ok(()),
		}
	}
}
