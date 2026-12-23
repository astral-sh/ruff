#![allow(
    clippy::disallowed_methods,
    reason = "This implementation is specific to real file systems."
)]

use notify::event::{CreateKind, MetadataKind, ModifyKind, RemoveKind, RenameMode};
use notify::{Config, EventKind, EventKindMask, PathOp, RecommendedWatcher, Watcher as _};

use ruff_db::system::SystemPathBuf;

use crate::watch::{ChangeEvent, ChangedKind, CreatedKind, DeletedKind, ExistingPathKind};

/// Creates a new watcher observing file system changes.
///
/// The watcher debounces events, but guarantees to send all changes eventually (even if the file system keeps changing).
pub fn directory_watcher<H>(handler: H) -> notify::Result<Watcher>
where
    H: EventHandler,
{
    let (sender, receiver) = crossbeam::channel::bounded(20);

    let debouncer = std::thread::Builder::new()
        .name("watcher::debouncer".to_string())
        .spawn(move || {
            // Wait for the next set of changes
            for message in &receiver {
                let event = match message {
                    DebouncerMessage::Event(event) => event,
                    DebouncerMessage::Flush => {
                        continue;
                    }
                };

                let mut debouncer = Debouncer::default();

                debouncer.add_result(event);

                // Debounce any new incoming changes:
                // * Take any new incoming change events and merge them with the previous change events
                // * If there are no new incoming change events after 10 ms, flush the changes and wait for the next notify event.
                // * Flush no later than after 3s.
                let batch_start = std::time::Instant::now();

                loop {
                    crossbeam::select! {
                        recv(receiver) -> message => {
                            match message {
                                Ok(DebouncerMessage::Event(event)) => {
                                    debouncer.add_result(event);

                                    // Ensure that we flush the changes eventually.
                                    if batch_start.elapsed() > std::time::Duration::from_secs(3) {
                                        break;
                                    }
                                }
                                Ok(DebouncerMessage::Flush) => {
                                    break;
                                }

                                Err(_) => {
                                    // There are no more senders. That means `stop` was called.
                                    // Drop all events and exit immediately.
                                    return;
                                }
                            }
                        },
                        default(std::time::Duration::from_millis(10)) => {
                            break;
                        }
                    }
                }

                // No more file changes after 10 ms, send the changes and schedule a new analysis
                let events = debouncer.into_events();

                if !events.is_empty() {
                    handler.handle(events);
                }
            }
        })
        .unwrap();

    let debouncer_sender = sender.clone();
    // Avoid filling the debouncer's channel with access events as we walk the project.
    let watcher = RecommendedWatcher::new(
        move |event| sender.send(DebouncerMessage::Event(event)).unwrap(),
        Config::default().with_event_kinds(EventKindMask::CORE),
    )?;

    Ok(Watcher {
        inner: Some(WatcherInner {
            watcher,
            debouncer_sender,
            debouncer_thread: debouncer,
        }),
    })
}

#[derive(Debug)]
enum DebouncerMessage {
    /// A new file system event.
    Event(notify::Result<notify::Event>),

    Flush,
}

pub struct Watcher {
    inner: Option<WatcherInner>,
}

struct WatcherInner {
    watcher: RecommendedWatcher,
    debouncer_sender: crossbeam::channel::Sender<DebouncerMessage>,
    debouncer_thread: std::thread::JoinHandle<()>,
}

/// The paths registered by a batch and whether any registration failed.
#[derive(Default)]
pub(super) struct WatchUpdate {
    pub(super) added: Vec<SystemPathBuf>,
    pub(super) has_errors: bool,
}

impl Watcher {
    /// Removes old watches and registers new ones in a single batch so `FSEvents` only
    /// needs to restart its stream once.
    pub(super) fn update_paths<'a>(
        &mut self,
        remove: impl IntoIterator<Item = &'a SystemPathBuf>,
        add: impl IntoIterator<Item = &'a SystemPathBuf>,
    ) -> WatchUpdate {
        let mut ops = Vec::new();
        for path in remove {
            tracing::debug!("Unwatching path: `{path}`");
            ops.push(PathOp::unwatch(path.as_std_path()));
        }
        let mut update = WatchUpdate::default();
        for path in add {
            tracing::debug!("Watching path: `{path}`");
            ops.push(PathOp::watch_recursive(path.as_std_path()));
            update.added.push(path.clone());
        }

        // notify stops at the first error. Keep the successful prefix and try the
        // unattempted operations so one missing path doesn't disable later watches.
        while !ops.is_empty()
            && let Err(error) = self.inner_mut().watcher.update_paths(ops)
        {
            let source = error.source;
            match error.origin {
                Some(PathOp::Unwatch(path)) => {
                    tracing::info!(
                        "Failed to remove the file watcher for path `{}`: {source}",
                        path.display()
                    );
                }
                Some(PathOp::Watch(path, _)) => {
                    // TODO: Log a user-facing warning.
                    tracing::warn!(
                        "Failed to set up watcher for path `{}`: {source}. You have to restart ty after making changes to files under this path or you might see stale results.",
                        path.display()
                    );
                    update.has_errors = true;
                    update.added.retain(|added| added.as_std_path() != path);
                }
                _ => {
                    // A backend failure can return the entire batch unchanged.
                    tracing::warn!(
                        "Failed to apply file watcher updates: {source}. You have to restart ty after making changes to watched files or you might see stale results."
                    );
                    update.has_errors = true;
                    // All additions follow the removals, so any unattempted additions are last.
                    update
                        .added
                        .truncate(update.added.len().saturating_sub(error.remaining.len()));
                    break;
                }
            }
            ops = error.remaining;
        }
        update
    }

    /// Stops the file watcher.
    ///
    /// Pending events will be discarded.
    ///
    /// The call blocks until the watcher has stopped.
    pub(crate) fn stop(mut self) {
        tracing::debug!("Stop file watcher");
        self.set_stop();
    }

    /// Flushes any pending events.
    pub(crate) fn flush(&self) {
        self.inner()
            .debouncer_sender
            .send(DebouncerMessage::Flush)
            .unwrap();
    }

    fn set_stop(&mut self) {
        if let Some(inner) = self.inner.take() {
            // drop the watcher to ensure there will be no more events.
            // and to drop the sender used by the notify callback.
            drop(inner.watcher);

            // Drop "our" sender to ensure the sender count goes down to 0.
            // The debouncer thread will end as soon as the sender count is 0.
            drop(inner.debouncer_sender);

            // Wait for the debouncer to finish, propagate any panics
            inner.debouncer_thread.join().unwrap();
        }
    }

    fn inner(&self) -> &WatcherInner {
        self.inner.as_ref().expect("Watcher to be running")
    }

    fn inner_mut(&mut self) -> &mut WatcherInner {
        self.inner.as_mut().expect("Watcher to be running")
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.set_stop();
    }
}

#[derive(Default)]
struct Debouncer {
    events: Vec<ChangeEvent>,
    rescan_event: Option<ChangeEvent>,
}

impl Debouncer {
    fn add_result(&mut self, result: notify::Result<notify::Event>) {
        tracing::trace!("Handling file watcher event: {result:?}");
        match result {
            Ok(event) => self.add_event(event),
            Err(error) => self.add_error(error),
        }
    }

    #[expect(clippy::unused_self, clippy::needless_pass_by_value)]
    fn add_error(&mut self, error: notify::Error) {
        // A recursive watch can report errors for individual children while continuing
        // to deliver events for the rest of the tree.
        tracing::warn!("File watcher error: {error:?}");
    }

    fn add_event(&mut self, event: notify::Event) {
        if self.rescan_event.is_some() {
            // We're already in a rescan state, ignore all other events
            return;
        }

        // If the file watcher is out of sync or we observed too many changes, trigger a full rescan
        if event.need_rescan() || self.events.len() > 10000 {
            self.events = Vec::new();
            self.rescan_event = Some(ChangeEvent::Rescan);

            return;
        }

        let kind = event.kind;

        // There are cases where paths can be empty.
        // https://github.com/astral-sh/ruff/issues/14222
        let Some(path) = event.paths.into_iter().next() else {
            tracing::debug!("Ignoring change event with kind '{kind:?}' without a path",);
            return;
        };

        let path = match SystemPathBuf::from_path_buf(path) {
            Ok(path) => path,
            Err(path) => {
                tracing::debug!(
                    "Ignore change to non-UTF8 path `{path}`: {kind:?}",
                    path = path.display()
                );

                // Ignore non-UTF8 paths because they aren't handled by the rest of the system.
                return;
            }
        };

        let event = match kind {
            EventKind::Create(create) => {
                let kind = match create {
                    CreateKind::File => CreatedKind::File,
                    CreateKind::Folder => CreatedKind::Directory,
                    CreateKind::Any | CreateKind::Other => CreatedKind::from(
                        ExistingPathKind::from_io_metadata(&path.as_std_path().metadata()),
                    ),
                };

                ChangeEvent::Created { path, kind }
            }

            EventKind::Modify(modify) => match modify {
                ModifyKind::Metadata(metadata) => {
                    if ExistingPathKind::from_io_metadata(&path.as_std_path().metadata())
                        != ExistingPathKind::File
                    {
                        // Only interested in file metadata events.
                        return;
                    }

                    match metadata {
                        MetadataKind::Any | MetadataKind::Permissions | MetadataKind::Other => {
                            ChangeEvent::Changed {
                                path,
                                kind: ChangedKind::FileMetadata,
                            }
                        }

                        MetadataKind::AccessTime
                        | MetadataKind::WriteTime
                        | MetadataKind::Ownership
                        | MetadataKind::Extended => {
                            // We're not interested in these metadata changes
                            return;
                        }
                    }
                }

                ModifyKind::Data(_) => ChangeEvent::Changed {
                    kind: ChangedKind::FileContent,
                    path,
                },

                ModifyKind::Name(rename) => match rename {
                    RenameMode::From => {
                        // TODO: notify_debouncer_full matches the `RenameMode::From` and `RenameMode::To` events.
                        //  Matching the from and to event would have the added advantage that we know the
                        //  type of the path that was renamed, allowing `apply_changes` to avoid traversing the
                        //  entire package.
                        //   https://github.com/notify-rs/notify/blob/128bf6230c03d39dbb7f301ff7b20e594e34c3a2/notify-debouncer-full/src/lib.rs#L293-L297
                        ChangeEvent::Deleted {
                            kind: DeletedKind::Any,
                            path,
                        }
                    }

                    RenameMode::To => ChangeEvent::Created {
                        kind: CreatedKind::from(ExistingPathKind::from_io_metadata(
                            &path.as_std_path().metadata(),
                        )),
                        path,
                    },

                    RenameMode::Both => {
                        // Both is only emitted when moving a path from within a watched directory
                        // to another watched directory. The event is not emitted if the `to` or `from` path
                        // lay outside the watched directory. However, the `To` and `From` events are always emitted.
                        // That's why we ignore `Both` and instead rely on `To` and `From`.
                        return;
                    }

                    RenameMode::Other => {
                        // Skip over any other rename events
                        return;
                    }

                    RenameMode::Any => {
                        // Guess the action based on the current file system state
                        if path.as_std_path().exists() {
                            let file_type =
                                ExistingPathKind::from_io_metadata(&path.as_std_path().metadata());

                            ChangeEvent::Created {
                                kind: file_type.into(),
                                path,
                            }
                        } else {
                            ChangeEvent::Deleted {
                                kind: DeletedKind::Any,
                                path,
                            }
                        }
                    }
                },
                ModifyKind::Other => {
                    // Skip other modification events that are not content or metadata related
                    return;
                }
                ModifyKind::Any => {
                    if !ExistingPathKind::from_io_metadata(&path.as_std_path().metadata()).is_file()
                    {
                        return;
                    }

                    ChangeEvent::Changed {
                        path,
                        kind: ChangedKind::Any,
                    }
                }
            },

            EventKind::Remove(kind) => {
                let kind = match kind {
                    RemoveKind::File => DeletedKind::File,
                    RemoveKind::Folder => DeletedKind::Directory,
                    RemoveKind::Any | RemoveKind::Other => DeletedKind::Any,
                };

                ChangeEvent::Deleted { path, kind }
            }

            EventKind::Access(_) | EventKind::Other => return,

            EventKind::Any => {
                tracing::debug!("Skipping any FS event for `{path}`");
                return;
            }
        };

        self.events.push(event);
    }

    fn into_events(self) -> Vec<ChangeEvent> {
        if let Some(rescan_event) = self.rescan_event {
            vec![rescan_event]
        } else {
            self.events
        }
    }
}

pub trait EventHandler: Send + 'static {
    fn handle(&self, changes: Vec<ChangeEvent>);
}

impl<F> EventHandler for F
where
    F: Fn(Vec<ChangeEvent>) + Send + 'static,
{
    fn handle(&self, changes: Vec<ChangeEvent>) {
        let f = self;
        f(changes);
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Context;
    use notify::Watcher as _;
    use ruff_db::system::SystemPath;

    use super::directory_watcher;

    #[test]
    fn failed_path_does_not_skip_later_watches() -> anyhow::Result<()> {
        let temp = tempfile::tempdir()?;
        let root = SystemPath::from_std_path(temp.path()).context("non-UTF-8 temporary path")?;
        let first = root.join("first");
        let last = root.join("last");
        std::fs::create_dir(&first)?;
        std::fs::create_dir(&last)?;

        let mut watcher = directory_watcher(|_| {})?;
        let update = watcher.update_paths(
            &[root.join("already-removed")],
            &[first.clone(), root.join("missing"), last.clone()],
        );
        assert!(update.has_errors);
        assert_eq!(update.added, [first, last]);
        assert_eq!(watcher.inner().watcher.watched_paths()?.len(), 2);
        Ok(())
    }
}
