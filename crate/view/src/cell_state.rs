#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CellState {
	#[default]
	Fresh,
	Fetching,
	Failed,
}

impl CellState {
	pub(crate) const fn is_matchable(self) -> bool {
		matches!(self, Self::Fresh)
	}
}
