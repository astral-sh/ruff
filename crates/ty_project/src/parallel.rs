//! Helpers for parallel operations that need an independent Salsa database on each Rayon job.

use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{Db, ProjectDatabase};

/// Assigns items to Rayon workers in the order they appear in `items`.
///
/// Unlike `par_bridge`, this method uses an indexed range to prevent Rayon from creating jobs
/// after the items have been exhausted.
pub(super) fn schedule_in_order<T: Copy + Send + Sync>(
    items: Vec<T>,
) -> impl ParallelIterator<Item = T> {
    let next = AtomicUsize::new(0);
    (0..items.len())
        .into_par_iter()
        .map(move |_| items[next.fetch_add(1, Ordering::Relaxed)])
}

/// Chooses a minimum Rayon job length without starving the worker pool on smaller inputs.
///
/// The maximum should be an empirically chosen upper bound for the operation's minimum job length.
/// Larger inputs use that minimum, while smaller inputs lower it to retain enough jobs for work
/// stealing.
pub fn minimum_parallel_job_len(item_count: usize, maximum: usize) -> usize {
    const TARGET_JOBS_PER_THREAD: usize = 4;

    let target_jobs = rayon::current_num_threads().saturating_mul(TARGET_JOBS_PER_THREAD);
    item_count.div_ceil(target_jobs).clamp(1, maximum.max(1))
}

/// Extension methods for Rayon parallel iterators that need a Salsa database.
pub trait ParallelIteratorExt: ParallelIterator + Sized {
    /// Maps items in parallel with a separate Salsa database for each Rayon job.
    ///
    /// Rayon's standard scheduling adapters can be applied before this method. For example, an
    /// indexed iterator can use [`rayon::iter::IndexedParallelIterator::with_min_len`] to reduce
    /// task and database-cloning overhead.
    ///
    /// # Warning
    ///
    /// This method uses [`salsa::attach_allow_change`] and must never be called from within a Salsa
    /// query. It is intended for top-level request and command handlers that are outside the Salsa
    /// query stack.
    fn map_with_db<Output>(
        self,
        db: &dyn Db,
        map: impl Fn(&dyn Db, Self::Item) -> Output + Send + Sync,
    ) -> impl ParallelIterator<Item = Output>
    where
        Output: Send,
    {
        self.map_with(ParallelDb(Db::dyn_clone(db)), move |db, item| {
            salsa::attach_allow_change(&*db.0, || map(&*db.0, item))
        })
    }

    /// Runs an operation in parallel with a cloned [`ProjectDatabase`] for each Rayon job.
    ///
    /// Rayon's standard scheduling adapters can be applied before this method. For example, an
    /// indexed iterator can use [`rayon::iter::IndexedParallelIterator::with_min_len`] to reduce
    /// task and database-cloning overhead.
    ///
    /// If `op` unwinds with a Salsa cancellation, the remaining items are skipped and the
    /// cancellation resumes on the calling thread once the items already running have finished.
    ///
    /// # Warning
    ///
    /// This method uses [`salsa::attach_allow_change`] and must never be called from within a Salsa
    /// query. It is intended for top-level request and command handlers that are outside the Salsa
    /// query stack.
    fn for_each_with_project_db(
        self,
        db: &ProjectDatabase,
        op: impl Fn(&ProjectDatabase, Self::Item) + Send + Sync,
    ) {
        // Stop scheduling items after a cancellation instead of letting every remaining item
        // unwind. Idle workers otherwise keep stealing and splitting the unchecked items into
        // single-item jobs, and unwinding each of them can delay a pending write for seconds.
        let result = self.try_for_each_with(db.clone(), move |db, item| {
            salsa::Cancelled::catch(AssertUnwindSafe(|| {
                salsa::attach_allow_change(db, || op(db, item));
            }))
        });

        if let Err(cancelled) = result {
            std::panic::resume_unwind(Box::new(cancelled));
        }
    }
}

impl<Iter> ParallelIteratorExt for Iter where Iter: ParallelIterator {}

/// An owned Salsa snapshot that Rayon can clone whenever it splits a parallel iterator.
struct ParallelDb(Box<dyn Db>);

impl Clone for ParallelDb {
    fn clone(&self) -> Self {
        Self(Db::dyn_clone(&*self.0))
    }
}

#[cfg(test)]
mod tests {
    use std::panic::AssertUnwindSafe;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::thread;

    use rayon::iter::IntoParallelIterator;
    use ruff_db::system::{SystemPathBuf, TestSystem};
    use salsa::Database as _;

    use super::ParallelIteratorExt;
    use crate::{ProjectDatabase, ProjectMetadata};

    /// A cancellation skips the items that haven't started. Unwinding each of them separately
    /// can delay the pending write for seconds when checking a large project.
    #[test]
    fn for_each_with_project_db_skips_remaining_items_after_cancellation() -> anyhow::Result<()> {
        const ITEMS: usize = 10_000;

        let system = TestSystem::default();
        system
            .memory_file_system()
            .create_directory_all("/project")?;
        let metadata = ProjectMetadata::new("test", SystemPathBuf::from("/project"));
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        let snapshot = db.clone();
        let (started_sender, started) = mpsc::channel();
        let worker = thread::spawn(move || {
            let visited = AtomicUsize::new(0);
            let result = salsa::Cancelled::catch(AssertUnwindSafe(|| {
                (0..ITEMS)
                    .into_par_iter()
                    .for_each_with_project_db(&snapshot, |db, _| {
                        if visited.fetch_add(1, Ordering::Relaxed) == 0 {
                            let _ = started_sender.send(());
                        }
                        // Run like a long query until the pending write cancels it.
                        loop {
                            db.unwind_if_revision_cancelled();
                            thread::yield_now();
                        }
                    });
            }));
            (result.is_err(), visited.into_inner())
        });
        started.recv()?;

        db.trigger_cancellation();

        let (cancelled, visited) = worker
            .join()
            .map_err(|_| anyhow::anyhow!("the parallel loop panicked"))?;
        assert!(
            cancelled,
            "the cancellation didn't resume on the calling thread"
        );
        assert!(
            visited < ITEMS / 2,
            "visited {visited} of {ITEMS} items despite the cancellation"
        );

        Ok(())
    }
}
