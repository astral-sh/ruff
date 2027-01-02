// +------------------------------------------------------------+
// | Code adopted from:                                         |
// | Repository: https://github.com/rust-lang/rust-analyzer.git |
// | File: `crates/stdx/src/thread/pool.rs`                     |
// | Commit: 03b3cb6be9f21c082f4206b35c7fe7f291c94eaa           |
// +------------------------------------------------------------+
//! [`Pool`] implements a basic custom thread pool
//! inspired by the [`threadpool` crate](http://docs.rs/threadpool).
//! When you spawn a task you specify a thread priority
//! so the pool can schedule it to run on a thread with that priority.
//! rust-analyzer uses this to prioritize work based on latency requirements.
//!
//! The thread pool is implemented entirely using
//! the threading utilities in [`crate::server::schedule::thread`].

use super::{Builder, JoinHandle, ThreadPriority};
use crate::server::MAX_QUEUED_REQUESTS;
use crossbeam::channel::{Receiver, SendError, Sender, TrySendError};
use ruff_db::STACK_SIZE;
use std::num::NonZeroUsize;
use std::panic::AssertUnwindSafe;

pub(crate) struct Pool {
    // `_handles` is never read: the field is present
    // only for its `Drop` impl.

    // The worker threads exit once the channel closes;
    // make sure to keep `job_sender` above `handles`
    // so that the channel is actually closed
    // before we join the worker threads!
    job_sender: Sender<Job>,
    capacity_available: Receiver<()>,
    _handles: Vec<JoinHandle>,
}

struct Job {
    requested_priority: ThreadPriority,
    f: Box<dyn FnOnce() + Send + 'static>,
}

impl Pool {
    /// Returns a wakeup when the queue is full. A wakeup can be stale, so
    /// the caller must check for space again before building a task.
    pub(crate) fn capacity_wakeup(&self) -> Option<Receiver<()>> {
        self.job_sender
            .is_full()
            .then(|| self.capacity_available.clone())
    }

    /// Reserves space for one job, returning `Full` before the caller builds the work.
    pub(crate) fn spawn(
        &mut self,
        priority: ThreadPriority,
    ) -> Result<PendingJob<'_>, TrySendError<()>> {
        if self.job_sender.is_full() {
            return Err(TrySendError::Full(()));
        }
        Ok(PendingJob {
            sender: &mut self.job_sender,
            priority,
        })
    }

    pub(crate) fn new(threads: NonZeroUsize) -> Pool {
        const INITIAL_PRIORITY: ThreadPriority = ThreadPriority::Worker;

        let threads = usize::from(threads);

        let (job_sender, job_receiver) = crossbeam::channel::bounded(MAX_QUEUED_REQUESTS);
        let (notify, capacity_available) = crossbeam::channel::bounded(1);

        let mut handles = Vec::with_capacity(threads);
        for i in 0..threads {
            let handle = Builder::new(INITIAL_PRIORITY)
                .stack_size(STACK_SIZE)
                .name(format!("ty:worker:{i}"))
                .spawn({
                    let job_receiver: Receiver<Job> = job_receiver.clone();
                    let notify = notify.clone();
                    move || {
                        let mut current_priority = INITIAL_PRIORITY;
                        for job in job_receiver {
                            // Even a cancelled job that sends no response frees a slot.
                            let _ = notify.try_send(());
                            if job.requested_priority != current_priority {
                                job.requested_priority.apply_to_current_thread();
                                current_priority = job.requested_priority;
                            }

                            // SAFETY: it's safe to assume that `job.f` is unwind safe because we always
                            // abort the process if it panics.
                            // Panicking here ensures that we don't swallow errors and is the same as
                            // what rayon does.
                            // Any recovery should be implemented outside the thread pool (e.g. when
                            // dispatching requests/notifications etc).
                            if let Err(error) = std::panic::catch_unwind(AssertUnwindSafe(job.f)) {
                                if let Some(msg) = error.downcast_ref::<String>() {
                                    tracing::error!("Worker thread panicked with: {msg}; aborting");
                                } else if let Some(msg) = error.downcast_ref::<&str>() {
                                    tracing::error!("Worker thread panicked with: {msg}; aborting");
                                } else if let Some(cancelled) =
                                    error.downcast_ref::<salsa::Cancelled>()
                                {
                                    tracing::error!(
                                        "Worker thread got cancelled: {cancelled}; aborting"
                                    );
                                } else {
                                    tracing::error!(
                                        "Worker thread panicked with: {error:?}; aborting"
                                    );
                                }

                                std::process::abort();
                            }
                        }
                    }
                })
                .expect("failed to spawn thread");

            handles.push(handle);
        }

        Pool {
            _handles: handles,
            job_sender,
            capacity_available,
        }
    }
}

/// Holds a place in the job queue until submitted or dropped. The exclusive borrow
/// of the pool's only sender ensures no other submission can take that place.
pub(crate) struct PendingJob<'pool> {
    sender: &'pool mut Sender<Job>,
    priority: ThreadPriority,
}

impl PendingJob<'_> {
    /// Submits the work to run on a worker thread.
    pub(crate) fn run<F>(self, f: F) -> Result<(), SendError<()>>
    where
        F: FnOnce() + Send + 'static,
    {
        let Self { sender, priority } = self;
        let f = Box::new(move || {
            if cfg!(debug_assertions) {
                priority.assert_is_used_on_current_thread();
            }
            f();
        });

        let job = Job {
            requested_priority: priority,
            f,
        };
        sender.send(job).map_err(|_| SendError(()))?;
        let queued = sender.len();
        if queued != 0 && queued.is_multiple_of(256) {
            tracing::info!(
                "{queued} requests are waiting for a worker. The queue can hold up to {MAX_QUEUED_REQUESTS}."
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;
    use std::time::Duration;

    use anyhow::Context;
    use crossbeam::channel::bounded;

    use super::{MAX_QUEUED_REQUESTS, Pool, ThreadPriority};

    #[test]
    fn full_queue_wakes_the_main_loop_on_the_next_dequeue() -> anyhow::Result<()> {
        let mut pool = Pool::new(NonZeroUsize::MIN);
        let (release, wait) = bounded::<()>(0);
        let (started, ready) = bounded(0);
        pool.spawn(ThreadPriority::Worker)?.run(move || {
            let _ = started.send(());
            let _ = wait.recv();
        })?;
        ready.recv()?;

        // Block the next job too, so only its dequeue can wake the main loop.
        let (finish, wait) = bounded::<()>(0);
        pool.spawn(ThreadPriority::Worker)?.run(move || {
            let _ = wait.recv();
        })?;
        for _ in 1..MAX_QUEUED_REQUESTS {
            pool.spawn(ThreadPriority::Worker)?.run(|| {})?;
        }

        let wakeup = pool.capacity_wakeup().context("expected a full queue")?;
        let _ = wakeup.try_recv(); // Discard the wakeup from the first job.
        drop(release);
        wakeup.recv_timeout(Duration::from_secs(5))?;
        assert!(pool.capacity_wakeup().is_none());
        drop(finish);
        Ok(())
    }
}
