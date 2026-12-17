use lsp_server::RequestId;
use serde::Serialize;

use crate::session::Session;
use crate::session::client::Client;

type LocalFn = Box<dyn FnOnce(&mut Session, &Client) -> Option<BackgroundWork>>;

type BackgroundFn = Box<dyn FnOnce(&Client) + Send + 'static>;

pub(in crate::server) type BackgroundWork = Box<dyn FnOnce(&Session) -> BackgroundFn>;

/// Describes how the task should be run.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::server) enum BackgroundSchedule {
    /// The task should be run on the background thread designated
    /// for formatting actions. This is a high priority thread.
    #[expect(dead_code)]
    Fmt,
    /// The task should be run on the general high-priority background
    /// thread. Reserved for actions caused by the user typing (e.g.syntax highlighting).
    LatencySensitive,
    /// The task should be run on a regular-priority background thread.
    /// The default for any request that isn't in the critical path of the user typing.
    #[default]
    Worker,
}

/// A [`Task`] is a future that has not yet started, and it is the job of
/// the [`super::Scheduler`] to make that happen, via [`super::Scheduler::dispatch`].
/// A task can either run on the main thread (in other words, the same thread as the
/// scheduler) or it can run in a background thread. The main difference between
/// the two is that background threads only have a read-only snapshot of the session,
/// while local tasks have exclusive access and can modify it as they please. Keep in mind that
/// local tasks will **block** the main event loop, so only use local tasks if you **need**
/// mutable state access or you need the absolute lowest latency possible.
#[must_use]
pub(in crate::server) enum Task {
    Background(BackgroundTaskBuilder),
    Sync(SyncTask),
}

// The reason why this isn't just a 'static background closure
// is because we need to take a snapshot of the session before sending
// this task to the background, and the inner closure can't take the session
// as an immutable reference since it's used mutably elsewhere. So instead,
// a background task is built using an outer closure that borrows the session to take a snapshot,
// that the inner closure can capture. This builder closure has a lifetime linked to the scheduler.
// When the task is dispatched, the scheduler runs the synchronous builder, which takes the session
// as a reference, to create the inner 'static closure. That closure is then moved to a background task pool.
pub(in crate::server) struct BackgroundTaskBuilder {
    pub(super) schedule: BackgroundSchedule,
    /// A database modification can cause Salsa to cancel a running request. If the handler
    /// enables `RetriableRequestHandler::RETRY_ON_CANCELLATION`, the main loop automatically
    /// retries the request while it is still pending. There is no limit on the number of retries.
    /// If the worker queue is full or shutdown has started when a retry is due, the main loop
    /// replies with this error.
    pub(in crate::server) cancellation_error: fn() -> lsp_server::ResponseError,
    pub(super) builder: BackgroundWork,
}

pub(in crate::server) struct SyncTask {
    pub(super) func: LocalFn,
}

impl Task {
    /// Creates a background request.
    pub(crate) fn background<F>(
        schedule: BackgroundSchedule,
        cancellation_error: fn() -> lsp_server::ResponseError,
        func: F,
    ) -> Self
    where
        F: FnOnce(&Session) -> Box<dyn FnOnce(&Client) + Send + 'static> + 'static,
    {
        Self::Background(BackgroundTaskBuilder {
            schedule,
            cancellation_error,
            builder: Box::new(func),
        })
    }
    /// Creates a new local task.
    pub(crate) fn sync<F>(func: F) -> Self
    where
        F: FnOnce(&mut Session, &Client) + 'static,
    {
        Self::sync_with_follow_up(move |session, client| {
            func(session, client);
            None
        })
    }

    /// Runs the session mutation first, then schedules any work it returned.
    pub(in crate::server) fn sync_with_follow_up(
        func: impl FnOnce(&mut Session, &Client) -> Option<BackgroundWork> + 'static,
    ) -> Self {
        Self::Sync(SyncTask {
            func: Box::new(func),
        })
    }
    /// Creates a local task that immediately
    /// responds with the provided `request`.
    pub(crate) fn immediate<R>(id: RequestId, result: crate::server::Result<R>) -> Self
    where
        R: Serialize + Send + 'static,
    {
        Self::sync(move |_, client| {
            client.respond(&id, result);
        })
    }

    /// Creates a local task that does nothing.
    pub(crate) fn nothing() -> Self {
        Self::sync(move |_, _| {})
    }
}
