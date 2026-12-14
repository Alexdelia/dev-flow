mod add;
mod background;
mod cwd_file;
mod delete;
mod jump;
mod link;
mod link_record;
mod link_state;
mod observer;
mod path;
mod recent_branch;
mod seed;
mod seed_cargo;
mod seed_copy;
mod seed_lock;
mod seed_plain;
mod seed_prune;

pub use add::{
	AddError, AddRequest, Existing, FetchMode, add, fetch_step, step_list as add_step_list,
};
pub use background::{NoSpawner, SeedMode, SeedSpawner, seed_in_mode};
pub use checkout::{Git, GitError, GitOutput};
pub use delete::{
	DeleteError, DeleteRequest, branch_step, check_step_list, delete, removal_step,
	step_list as delete_step_list, verdict,
};
pub use jump::{JumpError, JumpRequest, Picker, jump};
pub use link::{LinkItem, LinkRecordError, LinkReport, Placement, link_into};
pub use link_record::{
	LEGACY_RECORD_FILE, RECORD_FILE, legacy_record_path, read_record, read_recorded, record_path,
	write_record,
};
pub use link_state::{
	LinkState, declared_file_list, default_link_dir, link_state_list, points_into,
};
pub use observer::{Observer, SILENT, SeedOutcome, Silent};
pub use path::{PathError, path};
pub use recent_branch::{RECENT_SECOND, recent_branch_list, recent_branch_step};
pub use seed::{SeedReport, SeedRequest, seed};

#[cfg(test)]
mod add_test;
#[cfg(test)]
mod background_test;
#[cfg(test)]
mod delete_test;
#[cfg(test)]
mod jump_test;
#[cfg(test)]
mod link_record_test;
#[cfg(test)]
mod link_state_test;
#[cfg(test)]
mod link_test;
#[cfg(test)]
mod path_test;
#[cfg(test)]
mod recent_branch_test;
#[cfg(test)]
mod seed_copy_test;
#[cfg(test)]
mod seed_prune_test;
#[cfg(test)]
mod seed_test;
#[cfg(test)]
mod test_git;
#[cfg(test)]
mod test_support;
