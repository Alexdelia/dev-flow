use ui::{Hue, Meaning, Theme, Weight, theme};

use crate::leaf::{
	failed, fetching, git, goal, missing, muted, note, phase, plan_id, progress, proposal,
	question, remote, section,
};

pub static THEME: Theme = theme![
	ui::THEME,
	(
		section::ATTENTION,
		Hue::Yellow,
		Weight::Regular,
		Meaning::Warning
	),
	(
		section::ATTENTION_COUNT,
		Hue::Yellow,
		Weight::Bold,
		Meaning::Warning
	),
	(
		section::ACTIVE,
		Hue::Cyan,
		Weight::Regular,
		Meaning::InProgress
	),
	(
		section::ACTIVE_COUNT,
		Hue::Cyan,
		Weight::Bold,
		Meaning::InProgress
	),
	(section::MUTED, Hue::Default, Weight::Dim, Meaning::Queued),
	(
		section::MUTED_COUNT,
		Hue::Default,
		Weight::BoldDim,
		Meaning::Queued
	),
	(section::GOOD, Hue::Green, Weight::Regular, Meaning::Passed),
	(
		section::GOOD_COUNT,
		Hue::Green,
		Weight::Bold,
		Meaning::Passed
	),
	(section::BAD, Hue::Red, Weight::Regular, Meaning::Failed),
	(section::BAD_COUNT, Hue::Red, Weight::Bold, Meaning::Failed),
	(
		section::ZERO,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(git::COUNT, Hue::Yellow, Weight::Bold, Meaning::Warning),
	(git::LABEL, Hue::Default, Weight::Regular, Meaning::Neutral),
	(
		git::ZERO,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		git::DIM,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(git::GONE, Hue::Red, Weight::Regular, Meaning::Failed),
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
	(
		fetching::MARK,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail,
		ui::Mark::new("\u{f252}", "..")
	),
	(
		failed::MARK,
		Hue::Red,
		Weight::Regular,
		Meaning::Failed,
		ui::Mark::new("!", "!")
	),
	(
		remote::DEFAULT,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(
		remote::ATTENTION,
		Hue::Yellow,
		Weight::Regular,
		Meaning::Warning
	),
	(
		remote::ACTIVE,
		Hue::Cyan,
		Weight::Regular,
		Meaning::InProgress
	),
	(
		remote::MUTED,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(remote::GOOD, Hue::Green, Weight::Regular, Meaning::Passed),
	(remote::BAD, Hue::Red, Weight::Regular, Meaning::Failed),
];
