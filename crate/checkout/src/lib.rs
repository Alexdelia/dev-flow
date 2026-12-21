mod branch_dir;
mod checkout;
mod git;
mod git_dir;
mod git_dir_of;
mod ref_store;
mod upstream;
mod worktree;

pub use branch_dir::dir_name;
pub use checkout::Checkout;
pub use git::{Git, GitError, GitOutput, GitStep, step};
pub use git_dir_of::git_dir_of;
pub use worktree::Worktree;

#[cfg(test)]
mod test_support;

#[cfg(test)]
mod checkout_test;
#[cfg(test)]
mod git_dir_of_test;
#[cfg(test)]
mod git_dir_test;
#[cfg(test)]
mod git_test;
#[cfg(test)]
mod ref_store_test;
#[cfg(test)]
mod upstream_test;
