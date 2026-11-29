use crate::server::{Action, MAX_QUEUED_REQUESTS};
use std::collections::VecDeque;
use std::num::NonZeroUsize;

use crate::session::Session;
use crossbeam::channel::TrySendError;

mod task;
mod thread;

use ruff_db::STACK_SIZE;

use self::{
    task::{BackgroundTaskBuilder, SyncTask},
    thread::ThreadPriority,
};
use crate::session::client::Client;
pub(super) use task::{BackgroundFn, BackgroundSchedule, QueuedFn, Task};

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
    fmt_pool: Queue,
    background_pool: Queue,
}

impl Scheduler {
    pub(super) fn new(worker_threads: NonZeroUsize) -> Self {
        Self {
            fmt_pool: Queue::new(NonZeroUsize::MIN),
            background_pool: Queue::new(worker_threads),
        }
    }

    fn queue(&mut self, schedule: BackgroundSchedule) -> &mut Queue {
        match schedule {
            BackgroundSchedule::Fmt => &mut self.fmt_pool,
            BackgroundSchedule::Worker | BackgroundSchedule::LatencySensitive => {
                &mut self.background_pool
            }
        }
    }

    pub(super) fn dispatch(
        &mut self,
        task: Task,
        session: &mut Session,
        client: &Client,
    ) -> Result<(), TrySendError<()>> {
        match task {
            Task::Sync(SyncTask { func }) => {
                func(session, client);
                if session.is_shutdown_requested() {
                    // Shutdown has already cancelled running work. Finish queued requests
                    // according to their method's cancellation policy without taking snapshots.
                    self.background_pool.drain(session, client)?;
                    self.fmt_pool.drain(session, client)?;
                }
            }
            Task::Background(BackgroundTaskBuilder {
                schedule, builder, ..
            }) => {
                let queue = self.queue(schedule);
                if queue.pending.len() >= MAX_QUEUED_REQUESTS {
                    return Err(TrySendError::Full(()));
                }
                let intent = builder(session);
                queue.pending.push_back((schedule, intent));
                queue.drain(session, client)?;
            }
        }
        Ok(())
    }

    pub(super) fn worker_finished(
        &mut self,
        schedule: BackgroundSchedule,
        session: &Session,
        client: &Client,
    ) -> Result<(), TrySendError<()>> {
        let queue = self.queue(schedule);
        queue.available += 1;
        queue.drain(session, client)
    }
}

/// Only the main loop touches this FIFO. Workers signal after dropping the snapshot,
/// and never wait for the main loop (it may be waiting for a Salsa write).
struct Queue {
    workers: thread::Pool,
    available: usize,
    pending: VecDeque<(BackgroundSchedule, QueuedFn)>,
}

impl Queue {
    fn new(count: NonZeroUsize) -> Self {
        Self {
            workers: thread::Pool::new(count),
            available: count.get(),
            pending: VecDeque::new(),
        }
    }

    fn drain(&mut self, session: &Session, client: &Client) -> Result<(), TrySendError<()>> {
        while self.available != 0 || session.is_shutdown_requested() {
            let Some((schedule, intent)) = self.pending.pop_front() else {
                break;
            };
            let Some(task) = intent(session, client) else {
                continue;
            };
            if session.is_shutdown_requested() {
                // Only notifications (which have no response) can reach this path.
                continue;
            }
            let priority = match schedule {
                BackgroundSchedule::Worker => ThreadPriority::Worker,
                BackgroundSchedule::LatencySensitive | BackgroundSchedule::Fmt => {
                    ThreadPriority::LatencySensitive
                }
            };
            let client = client.clone();
            self.workers.spawn(priority)?.run(move || {
                task(&client);
                client.queue_action(Action::WorkerFinished(schedule));
            })?;
            self.available -= 1;
        }
        Ok(())
    }
}
