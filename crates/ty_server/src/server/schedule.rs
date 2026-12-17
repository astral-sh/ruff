use std::collections::VecDeque;
use std::num::NonZeroUsize;

use crate::session::Session;
use crossbeam::channel::{Receiver, TrySendError};

mod task;
mod thread;

use ruff_db::STACK_SIZE;

use self::{
    task::{BackgroundTaskBuilder, SyncTask},
    thread::ThreadPriority,
};
use crate::session::client::Client;
pub(super) use task::{BackgroundSchedule, Task};

/// The event loop thread is actually a secondary thread that we spawn from the
/// _actual_ main thread. This secondary thread has a larger stack size
/// than some OS defaults (Windows, for example) and is also designated as
/// high-priority.
pub(crate) fn spawn_main_loop(
    func: impl FnOnce() -> crate::Result<()> + Send + 'static,
) -> crate::Result<thread::JoinHandle<crate::Result<()>>> {
    const MAIN_THREAD_NAME: &str = "ty:main";
    Ok(
        thread::Builder::new(thread::ThreadPriority::LatencySensitive)
            .name(MAIN_THREAD_NAME.into())
            .stack_size(STACK_SIZE)
            .spawn(func)?,
    )
}

/// Follow-up work requested by handlers on the main loop.
#[derive(Default)]
pub(crate) struct PendingTasks {
    queue: VecDeque<fn(&mut Session) -> Option<Task>>,
}

impl PendingTasks {
    /// Schedules a worker task once there is space for it. A function pointer
    /// can't capture a database snapshot that would block a later edit.
    /// Return `None` if the work is no longer needed at dispatch time.
    pub(super) fn push(&mut self, build: fn(&mut Session) -> Option<Task>) {
        self.queue.push_back(build);
    }
}

pub(crate) struct Scheduler {
    fmt_pool: thread::Pool,
    background_pool: thread::Pool,
}

impl Scheduler {
    pub(super) fn new(worker_threads: NonZeroUsize) -> Self {
        const FMT_THREADS: usize = 1;
        Self {
            fmt_pool: thread::Pool::new(NonZeroUsize::try_from(FMT_THREADS).unwrap()),
            background_pool: thread::Pool::new(worker_threads),
        }
    }

    /// Dispatches pending tasks in order, returning a wakeup if the worker queue fills.
    pub(super) fn dispatch_pending(
        &mut self,
        session: &mut Session,
        client: &Client,
    ) -> Result<Option<Receiver<()>>, TrySendError<()>> {
        if session.is_shutdown_requested() {
            return Ok(None);
        }

        while let Some(&build) = session.pending_tasks.queue.front() {
            // Only the main loop submits work, so the slot stays free while we build the task.
            if let Some(wakeup) = self.background_pool.capacity_wakeup() {
                return Ok(Some(wakeup));
            }
            session.pending_tasks.queue.pop_front();
            if let Some(task) = build(session) {
                self.dispatch(task, session, client)?;
            }
        }
        Ok(None)
    }

    /// Dispatches a `task` by either running it as a blocking function or
    /// executing it on a background thread pool.
    pub(super) fn dispatch(
        &mut self,
        task: task::Task,
        session: &mut Session,
        client: &Client,
    ) -> Result<(), TrySendError<()>> {
        match task {
            Task::Sync(SyncTask { func }) => {
                func(session, client);
            }
            Task::Background(BackgroundTaskBuilder {
                schedule,
                builder: func,
                ..
            }) => {
                let job = match schedule {
                    BackgroundSchedule::Worker => {
                        self.background_pool.spawn(ThreadPriority::Worker)
                    }
                    BackgroundSchedule::LatencySensitive => {
                        self.background_pool.spawn(ThreadPriority::LatencySensitive)
                    }
                    BackgroundSchedule::Fmt => {
                        self.fmt_pool.spawn(ThreadPriority::LatencySensitive)
                    }
                }?;
                let task = func(session);
                let client = client.clone();
                job.run(move || task(&client))?;
            }
        }
        Ok(())
    }
}
