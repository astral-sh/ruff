use std::num::NonZeroUsize;

use crate::session::Session;
use crossbeam::channel::TrySendError;

mod task;
mod thread;

use ruff_db::STACK_SIZE;

use self::thread::ThreadPriority;
use crate::session::client::Client;
pub(super) use task::{BackgroundSchedule, BackgroundWork, Task};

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

    /// Dispatches a `task` by either running it as a blocking function or
    /// executing it on a background thread pool.
    pub(super) fn dispatch(
        &mut self,
        task: task::Task,
        session: &mut Session,
        client: &Client,
    ) -> Result<(), TrySendError<()>> {
        let (job, build) = match task {
            Task::Sync(task) => {
                let Some(follow_up) = (task.func)(session, client) else {
                    return Ok(());
                };
                (self.background_pool.spawn_follow_up()?, follow_up)
            }
            Task::Background(task) => {
                let job = match task.schedule {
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
                (job, task.builder)
            }
        };
        let task = build(session);
        let client = client.clone();
        job.run(move || task(&client))?;
        Ok(())
    }
}
