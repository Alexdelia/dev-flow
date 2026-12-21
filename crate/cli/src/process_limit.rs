use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use exec::BareEnd;
use proc::{Program, Runner};
use tokio::runtime::Builder;

#[derive(Debug)]
pub(crate) struct BoundedEnd {
	pub(crate) end: BareEnd,
	pub(crate) timed_out: bool,
}

pub(crate) fn bounded_run(
	runner: &dyn Runner,
	program: &Program,
	clock: &dyn clock::Clock,
	terminate: &(dyn Fn(u32) -> io::Result<()> + Sync),
	timeout: Duration,
) -> io::Result<BoundedEnd> {
	let runtime = Builder::new_current_thread().enable_all().build()?;
	let child = {
		let _guard = runtime.enter();
		runner
			.spawn(program, None, clock)
			.map_err(|error| error.source)?
	};
	let pid = child.pid();
	let done = Arc::new(AtomicBool::new(false));
	let timer_done = Arc::clone(&done);
	let timer_clock = clock.detached();
	let timer = runtime.spawn(async move {
		timer_clock.sleep(timeout).await;
		!timer_done.load(Ordering::SeqCst)
	});
	let (end, timed_out) = runtime.block_on(async move {
		let mut timer = timer;
		let mut end_future = exec::bare_end(child);
		tokio::select! {
			end = &mut end_future => {
				done.store(true, Ordering::SeqCst);
				timer.abort();
				(end, false)
			}
			expired = &mut timer => {
				let expired = expired.unwrap_or(false);
				if expired
					&& let Some(pid) = pid
				{
					let _ = terminate(pid);
					let _ = proc::kill_group(pid);
				}
				let end = end_future.await;
				(end, expired)
			}
		}
	});
	Ok(BoundedEnd { end, timed_out })
}
