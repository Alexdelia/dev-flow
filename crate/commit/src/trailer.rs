use crate::agent::Agent;
use crate::detected::TrailerFlag;

#[must_use]
pub fn trailer(agent: Agent, flag: &TrailerFlag) -> String {
	let binary = agent.binary();
	let email = agent.email();
	match (&flag.model, &flag.effort) {
		(Some(model), Some(effort)) => format!(
			"Assisted-by: {binary}:{model}@{effort} <{email}>",
			model = model.as_str(),
			effort = effort.as_str()
		),
		(Some(model), None) => {
			format!(
				"Assisted-by: {binary}:{model} <{email}>",
				model = model.as_str()
			)
		}
		(None, _) => format!("Assisted-by: {binary} <{email}>"),
	}
}
