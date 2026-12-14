mod add;
mod git_file;
mod object_format;
mod refspec;

pub use add::{AddError, AddRequest, add};

#[cfg(test)]
mod add_test;
#[cfg(test)]
mod test_git;
