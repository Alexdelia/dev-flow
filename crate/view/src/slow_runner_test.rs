use std::io;
use std::path::Path;
use std::sync::Mutex;

use checkout::{Git, GitOutput, GitStep};

use crate::slow_runner::{SlowRunner, StatusOutput};

#[derive(Default)]
struct FakeSlow {
	call_list: Mutex<Vec<(Vec<String>, String, u64)>>,
}

impl Git for FakeSlow {
	fn run(&self, _step: &GitStep) -> io::Result<GitOutput> {
		Ok(GitOutput::default())
	}
}

impl SlowRunner for FakeSlow {
	fn run_status(
		&self,
		argv: &[String],
		cwd: &Path,
		timeout_second: u64,
	) -> io::Result<StatusOutput> {
		self.call_list.lock().expect("lock").push((
			argv.to_vec(),
			cwd.display().to_string(),
			timeout_second,
		));
		Ok(StatusOutput {
			stdout: String::from("{}"),
			stderr: String::new(),
		})
	}
}

#[test]
fn trait_is_object_safe_and_usable_from_a_worker_thread() {
	let fake = FakeSlow::default();
	let slow: &dyn SlowRunner = &fake;
	let argv = vec![String::from("provider"), String::from("--json")];
	let output = std::thread::scope(|scope| {
		scope
			.spawn(|| slow.run_status(&argv, Path::new("/work"), 7))
			.join()
			.expect("join")
	})
	.expect("status");
	assert_eq!(
		output,
		StatusOutput {
			stdout: String::from("{}"),
			stderr: String::new(),
		}
	);
	assert_eq!(
		*fake.call_list.lock().expect("lock"),
		[(
			vec![String::from("provider"), String::from("--json")],
			String::from("/work"),
			7,
		)]
	);
}
