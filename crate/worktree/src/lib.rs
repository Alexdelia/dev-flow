mod link;
mod link_record;
mod link_state;
mod seed;

pub use link::{LinkItem, LinkReport, Placement, link_into};
pub use link_record::{
	LEGACY_RECORD_FILE, RECORD_FILE, legacy_record_path, read_record, read_recorded, record_path,
	write_record,
};
pub use link_state::{
	LinkState, declared_file_list, default_link_dir, link_state_list, points_into,
};
pub use seed::{SeedReport, SeedRequest, seed};

#[cfg(test)]
mod link_record_test;
#[cfg(test)]
mod link_state_test;
#[cfg(test)]
mod link_test;
#[cfg(test)]
mod seed_test;
#[cfg(test)]
mod test_support;
