//! Helpers for parallel operations that need an independent Salsa database on each Rayon job.

use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;
use ruff_db::files::File;

use crate::{Db, ProjectDatabase};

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

/// Checks a few files first to reduce contention on shared queries in a cold Salsa database.
pub(super) fn check_files(
    db: &ProjectDatabase,
    files: Vec<File>,
    check: impl Fn(&ProjectDatabase, File) + Send + Sync,
) {
    const FILES_PER_JOB: usize = 2;

    let threads = rayon::current_num_threads();
    if !db.is_frozen() || files.len() < 1024 || threads < 4 {
        files.into_par_iter().for_each_with_project_db(db, check);
        return;
    }

    let initial_jobs = (threads / 2).min(4);
    let (initial, rest) = files.split_at(initial_jobs * FILES_PER_JOB);
    let started_rest = AtomicBool::new(false);

    // Let the first job to finish start the rest of the check. Waiting for all the
    // initial files could leave workers idle for the duration of one expensive check.
    initial
        .par_chunks(FILES_PER_JOB)
        .for_each_with(db.clone(), |db, chunk| {
            for &file in chunk {
                salsa::attach_allow_change(db, || check(db, file));
            }
            if !started_rest.swap(true, Ordering::Relaxed) {
                rest.par_iter()
                    .copied()
                    .for_each_with_project_db(db, &check);
            }
        });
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
        self.for_each_with(db.clone(), move |db, item| {
            salsa::attach_allow_change(db, || op(db, item));
        });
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
    use std::time::Duration;

    use parking_lot::Mutex;
    use ruff_db::Db as _;
    use ruff_db::files::File;
    use ruff_db::system::{SystemPathBuf, SystemVirtualPath, TestSystem};
    use rustc_hash::FxHashSet;

    use super::check_files;
    use crate::{ProjectDatabase, ProjectMetadata};

    fn frozen_project() -> anyhow::Result<(ProjectDatabase, Vec<File>)> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        system.memory_file_system().create_directory_all(&root)?;
        let metadata = ProjectMetadata::new("app", root);
        let mut db = ProjectDatabase::fallible(metadata, system)?;
        db.freeze();
        let files: Vec<_> = (0..1025)
            .map(|i| {
                let path = format!("untitled:{i}.py");
                db.files()
                    .virtual_file(&db, SystemVirtualPath::new(&path))
                    .file()
            })
            .collect();

        Ok((db, files))
    }

    #[test]
    fn checks_each_file_once_across_scheduling_thresholds() -> anyhow::Result<()> {
        let (db, files) = frozen_project()?;
        for threads in [1, 3, 4, 8] {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()?;
            for count in [1023, 1024, 1025] {
                let files = &files[..count];
                let db = db.clone();
                pool.install(move || {
                    let remaining = Mutex::new(files.iter().copied().collect::<FxHashSet<_>>());
                    check_files(&db, files.to_vec(), |_, file| {
                        assert!(remaining.lock().remove(&file));
                    });
                    assert!(remaining.into_inner().is_empty());
                });
            }
        }

        Ok(())
    }

    #[test]
    fn slow_initial_file_does_not_delay_the_rest_of_the_check() -> anyhow::Result<()> {
        let (db, files) = frozen_project()?;
        // On four threads the second pair must be able to release the rest of the
        // files while the first pair is still running.
        let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build()?;
        pool.install(move || {
            let slow = files[0];
            let fast = files[3];
            let tail = files[4];
            let (sender, receiver) = crossbeam::channel::bounded(1);
            let fast_finished = Mutex::new(false);
            check_files(&db, files, |_, file| {
                if file == slow {
                    assert!(receiver.recv_timeout(Duration::from_secs(30)).is_ok());
                } else if file == fast {
                    *fast_finished.lock() = true;
                } else if file == tail {
                    assert!(*fast_finished.lock());
                    assert!(sender.send(()).is_ok());
                }
            });
        });
        Ok(())
    }
}
