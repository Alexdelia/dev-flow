use std::collections::BTreeMap;

use session::SessionStatus;

use crate::row::Row;

pub(crate) fn fact_map(row: &Row) -> BTreeMap<String, String> {
	let mut facts = BTreeMap::new();
	let _ = facts.insert(
		String::from("plan"),
		String::from(if row.plan_present {
			"present"
		} else {
			"missing"
		}),
	);
	let _ = facts.insert(String::from("session"), session_fact(row));
	for (key, value) in [
		("status", row.status.as_deref().unwrap_or("")),
		("task", row.task.as_deref().unwrap_or("")),
		("wait", row.wait.as_deref().unwrap_or("")),
		("updated", row.updated.as_deref().unwrap_or("")),
		("next", row.next.as_deref().unwrap_or("")),
	] {
		if !value.is_empty() {
			let _ = facts.insert(String::from(key), value.to_owned());
		}
	}
	if !row.goal.is_empty() && row.goal != "none" {
		let _ = facts.insert(String::from("goal"), row.goal.clone());
	}
	let _ = facts.insert(String::from("question"), row.question_count.to_string());
	facts
}

fn session_fact(row: &Row) -> String {
	if row
		.sessions
		.iter()
		.any(|entry| entry.record.status == SessionStatus::Waiting)
	{
		return String::from("waiting");
	}
	if row
		.sessions
		.iter()
		.any(|entry| entry.record.status == SessionStatus::Working)
	{
		return String::from("working");
	}
	String::from("none")
}
