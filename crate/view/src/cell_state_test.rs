use crate::cell_state::CellState;

#[test]
fn only_fresh_facts_are_matchable() {
	assert!(CellState::Fresh.is_matchable());
	assert!(!CellState::Fetching.is_matchable());
	assert!(!CellState::Failed.is_matchable());
	assert_eq!(CellState::default(), CellState::Fresh);
}
