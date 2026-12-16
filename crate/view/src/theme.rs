use ui::{Hue, Meaning, Theme, Weight, theme};

use crate::leaf::{
	goal, missing, muted, note, phase, plan_id, progress, proposal, question, section,
};

pub static THEME: Theme = theme![
	ui::THEME,
	(
		section::NEEDS_YOU,
		Hue::Yellow,
		Weight::Regular,
		Meaning::Warning
	),
	(
		section::NEEDS_YOU_COUNT,
		Hue::Yellow,
		Weight::Bold,
		Meaning::Warning
	),
	(
		section::IN_MOTION,
		Hue::Cyan,
		Weight::Regular,
		Meaning::InProgress
	),
	(
		section::IN_MOTION_COUNT,
		Hue::Cyan,
		Weight::Bold,
		Meaning::InProgress
	),
	(section::STALLED, Hue::Default, Weight::Dim, Meaning::Queued),
	(
		section::STALLED_COUNT,
		Hue::Default,
		Weight::BoldDim,
		Meaning::Queued
	),
	(
		section::NO_PLAN_DATA,
		Hue::Default,
		Weight::Dim,
		Meaning::Queued
	),
	(
		section::NO_PLAN_DATA_COUNT,
		Hue::Default,
		Weight::BoldDim,
		Meaning::Queued
	),
	(
		section::ZERO,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(plan_id::NAME, Hue::Magenta, Weight::Bold, Meaning::Name),
	(
		plan_id::SEPARATOR,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		phase::SPEC,
		Hue::True(199, 146, 234),
		Weight::Regular,
		Meaning::PhaseSpec
	),
	(
		phase::PLAN,
		Hue::True(255, 180, 84),
		Weight::Regular,
		Meaning::PhasePlan
	),
	(
		phase::BUILD,
		Hue::True(130, 170, 255),
		Weight::Regular,
		Meaning::PhaseBuild
	),
	(
		phase::REVIEW,
		Hue::True(255, 143, 171),
		Weight::Regular,
		Meaning::PhaseReview
	),
	(
		phase::LAND,
		Hue::True(78, 201, 176),
		Weight::Regular,
		Meaning::PhaseLand
	),
	(
		phase::BLOCKED,
		Hue::True(255, 107, 107),
		Weight::Bold,
		Meaning::PhaseBlocked
	),
	(phase::DONE, Hue::Green, Weight::Dim, Meaning::Done),
	(
		phase::UNKNOWN,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(progress::DONE, Hue::Green, Weight::Bold, Meaning::Passed),
	(
		progress::SEPARATOR,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		progress::TOTAL,
		Hue::Default,
		Weight::Bold,
		Meaning::Neutral
	),
	(
		progress::ZERO,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(question::COUNT, Hue::Yellow, Weight::Bold, Meaning::Warning),
	(goal::REF, Hue::Green, Weight::Regular, Meaning::Goal),
	(note::TEXT, Hue::Default, Weight::Regular, Meaning::Neutral),
	(
		missing::DASH,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		muted::TEXT,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(proposal::COUNT, Hue::Yellow, Weight::Bold, Meaning::Warning),
	(
		proposal::WORD,
		Hue::Yellow,
		Weight::Regular,
		Meaning::Warning
	),
];
