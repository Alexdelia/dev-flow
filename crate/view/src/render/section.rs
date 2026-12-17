use session::SessionStatus;

use crate::leaf::section::{DISPLAY_ORDER, Section};
use crate::row::Row;

pub(crate) fn section_of(row: &Row) -> Section {
	if row.state_folder.is_none() {
		return Section::NoPlanData;
	}
	if row.wait.as_deref() == Some("user")
		|| row
			.sessions
			.iter()
			.any(|entry| entry.record.status == SessionStatus::Waiting)
	{
		return Section::NeedsYou;
	}
	if row
		.sessions
		.iter()
		.any(|entry| entry.record.status == SessionStatus::Working)
	{
		return Section::InMotion;
	}
	Section::Stalled
}

pub(crate) fn group_rows(row_list: &[Row]) -> Vec<(Section, Vec<usize>)> {
	let mut group_list: Vec<(Section, Vec<usize>)> = DISPLAY_ORDER
		.into_iter()
		.map(|section| (section, Vec::new()))
		.collect();
	for (index, row) in row_list.iter().enumerate() {
		let section = section_of(row);
		if let Some((_, row_index_list)) = group_list
			.iter_mut()
			.find(|(candidate, _)| *candidate == section)
		{
			row_index_list.push(index);
		}
	}
	group_list
}
