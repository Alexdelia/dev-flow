use std::io;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use proc::{Program, Real, UninheritedEnv, terminate_pid};

use crate::process_limit::bounded_run;

#[test]
fn bounded_command_finishes_and_keeps_stdout() {
	let clock = SystemClock::start();
	let runner = Real::new(UninheritedEnv::NONE);
	let program = Program::new("/bin/sh", "/")
		.arg("-c")
		.arg("echo hello")
		.capture_stdout()
		.capture_stderr_apart();
	let terminate = |pid: u32| terminate_pid(pid);
	let ended = bounded_run(
		&runner,
		&program,
		&clock,
		&terminate,
		Duration::from_secs(5),
	)
	.expect("bounded run");
	assert!(!ended.timed_out);
	assert!(ended.end.passed());
	assert_eq!(ended.end.stdout, "hello\n");
	assert_eq!(ended.end.stderr_tail, Vec::<String>::new());
}

#[test]
fn bounded_command_past_timeout_is_terminated_with_captured_pid() {
	let clock = SystemClock::start();
	let runner = Real::new(UninheritedEnv::NONE);
	let program = Program::new("/bin/sh", "/")
		.arg("-c")
		.arg("exec sleep 5")
		.capture_stdout()
		.capture_stderr_apart();
	let terminate = |pid: u32| terminate_pid(pid);
	let ended = bounded_run(
		&runner,
		&program,
		&clock,
		&terminate,
		Duration::from_millis(200),
	)
	.expect("bounded run");
	assert!(ended.timed_out);
	assert!(clock.elapsed() < Duration::from_secs(1));
}

#[test]
fn bounded_command_ignoring_term_and_child_are_force_killed() {
	let clock = SystemClock::start();
	let runner = Real::new(UninheritedEnv::NONE);
	let program = Program::new("/bin/sh", "/")
		.arg("-c")
		.arg("trap '' TERM; sleep 5")
		.capture_stdout()
		.capture_stderr_apart();
	let terminate = |pid: u32| terminate_pid(pid);
	let ended = bounded_run(
		&runner,
		&program,
		&clock,
		&terminate,
		Duration::from_millis(200),
	)
	.expect("bounded run");
	assert!(ended.timed_out);
	assert!(clock.elapsed() < Duration::from_secs(1));
}

#[test]
fn spawn_failure_is_io_error() {
	let clock = SystemClock::start();
	let runner = Real::new(UninheritedEnv::NONE);
	let program = Program::new("/nonexistent/dev-flow-command", "/").capture_stdout();
	let terminate = |pid: u32| terminate_pid(pid);
	let error = bounded_run(
		&runner,
		&program,
		&clock,
		&terminate,
		Duration::from_secs(1),
	)
	.expect_err("spawn error");
	assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
