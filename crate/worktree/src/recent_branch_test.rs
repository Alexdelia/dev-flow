use crate::recent_branch::recent_branch_list;

#[test]
fn recent_branch_list_keeps_recent_unchecked_out_branches_in_order() {
	let stdout = "300 origin/feature/new\n250 origin\n200 origin/release\n100 origin/old\nnope origin/odd\nlonely\n";
	let checked_out = vec![String::from("release")];
	assert_eq!(
		recent_branch_list(stdout, 150, &checked_out),
		[String::from("feature/new")]
	);
}

#[test]
fn recent_branch_list_drops_old_branches_and_head() {
	let stdout = "200 origin/feature/new\n100 origin/old\n";
	assert_eq!(
		recent_branch_list(stdout, 150, &[]),
		[String::from("feature/new")]
	);
}

#[test]
fn recent_branch_list_accepts_exactly_the_cutoff() {
	let stdout = "150 origin/feature/new\n149 origin/old\n";
	assert_eq!(
		recent_branch_list(stdout, 150, &[]),
		[String::from("feature/new")]
	);
}
