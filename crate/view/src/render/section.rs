use repo_list::SectionConfig;

use crate::flow;
use crate::leaf::section::SectionTone;
use crate::row::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SectionGroup {
	pub(crate) hint: Option<String>,
	pub(crate) name: String,
	pub(crate) row_index_list: Vec<usize>,
	pub(crate) tone: SectionTone,
}

pub(crate) fn group_rows(row_list: &[Row], section_list: &[SectionConfig]) -> Vec<SectionGroup> {
	let mut group_list: Vec<SectionGroup> = section_list
		.iter()
		.map(|section| SectionGroup {
			hint: section.hint.clone(),
			name: section.name.clone(),
			row_index_list: Vec::new(),
			tone: flow::heading_tone(section.tone),
		})
		.collect();
	let mut other_row_index_list = Vec::new();
	for (row_index, row) in row_list.iter().enumerate() {
		let resolved = flow::resolve_section(section_list, &row.fact_map, &row.cell_state_map);
		if let Some(section_index) = resolved.index {
			if let Some(group) = group_list.get_mut(section_index) {
				group.row_index_list.push(row_index);
			}
		} else {
			other_row_index_list.push(row_index);
		}
	}
	if !other_row_index_list.is_empty() {
		group_list.push(SectionGroup {
			hint: None,
			name: String::from("other"),
			row_index_list: other_row_index_list,
			tone: SectionTone::Muted,
		});
	}
	group_list
}
