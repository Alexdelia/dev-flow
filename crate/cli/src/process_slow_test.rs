use std::cell::RefCell;
use std::io;
use std::path::Path;
use std::time::Duration;

use checkout::{Git, GitOutput, GitStep};
use clock::{Clock as _, SystemClock};
use proc::terminate_pid;
use view::SlowRunner;

use crate::process_slow::ProcessSlow;

#[derive(Default)]
struct FakeGit {
	timeout: RefCell<Option<Duration>>,
	called: RefCell<bool>,
}

impl Git for FakeGit {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		*self.called.borrow_mut() = true;
		*self.timeout.borrow_mut() = step.timeout;
		Ok(GitOutput::default())
	}
}

#[test]
fn bounded_git_step_carries_timeout() {
	let git = FakeGit::default();
	let step = GitStep::bounded(
		Path::new("/"),
		"status",
		&["status", "--porcelain"],
		Duration::from_secs(3),
	);
	let _ = git.run(&step).expect("run");
	assert!(*git.called.borrow());
	assert_eq!(*git.timeout.borrow(), Some(Duration::from_secs(3)));

	let terminate = |pid: u32| terminate_pid(pid);
	let slow = ProcessSlow::new(SystemClock::start(), &terminate);
	let error = slow
		.run(&GitStep::new(Path::new("/"), "status", &["status"]))
		.expect_err("missing timeout");
	assert!(error.to_string().contains("slow git step needs a timeout"));
}

#[test]
fn process_slow_status_returns_stdout_and_stderr() {
	let terminate = |pid: u32| terminate_pid(pid);
	let slow = ProcessSlow::new(SystemClock::start(), &terminate);
	let argv = vec![
		String::from("/bin/sh"),
		String::from("-c"),
		String::from("echo out; echo err >&2"),
	];
	let output = slow.run_status(&argv, Path::new("/"), 5).expect("status");
	assert_eq!(output.stdout, "out\n");
	assert_eq!(output.stderr, "err");

	let argv = vec![
		String::from("/bin/sh"),
		String::from("-c"),
		String::from("echo one >&2; echo two >&2; echo three >&2; echo four >&2"),
	];
	let output = slow.run_status(&argv, Path::new("/"), 5).expect("status");
	assert_eq!(output.stderr, "one");
}

#[test]
fn process_slow_status_timeout_is_error() {
	let clock = SystemClock::start();
	let terminate = |pid: u32| terminate_pid(pid);
	let slow = ProcessSlow::new(clock, &terminate);
	let argv = vec![
		String::from("/bin/sh"),
		String::from("-c"),
		String::from("exec sleep 5"),
	];
	let error = slow
		.run_status(&argv, Path::new("/"), 1)
		.expect_err("timeout");
	assert!(error.to_string().contains("timed out after 1s"));
	assert!(clock.elapsed() < Duration::from_secs(3));
}
