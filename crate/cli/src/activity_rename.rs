use crate::dispatch::Session;
use crate::repo_selection::Selected;

pub(crate) fn rename_planless_activity(
	session: &mut Session<'_>,
	selected: &Selected,
	branch: &str,
) {
	let activity = match session.desktop.current_activity() {
		Ok(Some(activity)) => activity,
		Ok(None) => return,
		Err(error) => {
			let _ = session.warned(&format!("cannot read the current activity: {error}"));
			return;
		}
	};
	if !is_planless_activity(&activity) {
		return;
	}
	let target = format!("{}/{}", selected.name, checkout::dir_name(branch));
	if let Err(error) = session.desktop.rename_activity(&activity, &target) {
		let _ = session.warned(&format!(
			"cannot rename activity {activity} to {target}: {error}"
		));
	}
}

fn is_planless_activity(activity: &str) -> bool {
	activity
		.strip_prefix("branch-")
		.is_some_and(|rest| rest.len() == 6 && rest.bytes().all(|byte| byte.is_ascii_digit()))
}
