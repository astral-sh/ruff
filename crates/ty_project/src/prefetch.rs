use std::cmp::Reverse;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::iter::ParallelIterator;
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::File;
use ruff_db::source::source_text;
use ty_module_resolver::{KnownModule, resolve_module_confident};
use ty_python_core::{FileScopeId, ProgramFile, SemanticIndex, semantic_index};
use ty_python_semantic::types::infer_complete_scope_types;

use crate::parallel::{self, ParallelIteratorExt};
use crate::{Db, catch, should_check_semantics};

/// These stubs define built-in types and the types used in signatures
/// and platform guards throughout typeshed.
pub(super) const SHARED_STUBS: [KnownModule; 6] = [
    KnownModule::Builtins,
    KnownModule::Types,
    KnownModule::Typing,
    KnownModule::TypingExtensions,
    KnownModule::Sys,
    KnownModule::Typeshed,
];

/// Indexes a shared stub from the bundled or custom typeshed, leaving type inference
/// to the regular check.
pub(super) fn prefetch_shared_stub(db: &dyn Db, module: KnownModule) {
    // The regular check will retry any query that failed here.
    if let Err(error) = ruff_db::panic::catch_unwind(AssertUnwindSafe(|| {
        let program = db.project().program(db);
        if let Some(resolved) =
            resolve_module_confident(db, program.resolver_environment(db), &module.name())
            && resolved.is_known(db, module)
            && let Some(file) = resolved.file(db)
        {
            semantic_index(db, program.program_file(db, file));
        }
    })) {
        db.unwind_if_revision_cancelled();
        tracing::debug!("Skipping prefetch of {module:?}: {error}");
    }
}

/// The minimum number of independent scopes within the top-level module needed
/// for a file to be eligible for prefetching.
const MIN_INNER_SCOPES: usize = 4;

/// Whether to prefetch scopes for this version of the file.
///
/// A source change resets the flag. Keeping it separate from the semantic index lets us
/// skip prefetching without rebuilding an evicted index. Only read or update the flag
/// outside tracked queries because Salsa doesn't track mutations to it.
#[salsa::tracked(returns(ref), no_eq, heap_size=ruff_memory_usage::heap_size)]
fn scope_prefetch_pending(db: &dyn Db, file: ProgramFile<'_>) -> AtomicBool {
    AtomicBool::new(source_text(db, file.file(db)).read_error().is_none())
}

pub(super) fn prefetch_scopes(db: &dyn Db, file: ProgramFile<'_>) -> Result<(), Diagnostic> {
    if rayon::current_num_threads() == 1 {
        return Ok(());
    }

    let source = file.file(db);
    let prefetch = || {
        if !should_check_semantics(db, source) {
            return Ok(());
        }

        let pending = scope_prefetch_pending(db, file);
        if !pending.load(Ordering::Relaxed) {
            return Ok(());
        }

        let index = semantic_index(db, file);
        // Only perform prefetching if we have a sufficient number of scopes within the module.
        if index.independent_scopes().nth(MIN_INNER_SCOPES).is_some() {
            prefetch_root(db, source, index, FileScopeId::global())?;
        }

        pending.store(false, Ordering::Relaxed);
        Ok(())
    };

    catch(db, source, AssertUnwindSafe(prefetch))?
}

fn prefetch_root(
    db: &dyn Db,
    file: File,
    index: &SemanticIndex<'_>,
    mut root: FileScopeId,
) -> Result<(), Diagnostic> {
    let mut children = loop {
        infer_complete_scope_types(db, index.scope_id(root));

        let children: Vec<_> = index
            .independent_child_scopes(root)
            .map(|id| {
                let places = index.place_table(id);
                (places.symbols().len() + places.members().len(), id)
            })
            .collect();

        match children.as_slice() {
            [] => return Ok(()),
            // If there is a single child scope, we can prefetch it directly on this worker.
            [(_, child)] => root = *child,
            _ => break children,
        }
    };

    // We estimate the "complexity" of a scope based on the number of symbols and members
    // it references, allowing us to prioritize more complex scopes during scheduling.
    children.sort_by_key(|(size, _)| Reverse(*size));

    // Prefetching child scopes recursively after the parent has completed.
    //
    // TODO: In principle, we should be able to schedule any independent scopes in the file in
    // parallel. However, inferring a child scope before its parent can lead to more complex
    // inference cycles, and, in some cases, prevent inference from converging. Note that a child
    // may run before its parent anyways due to user input from the LSP, however, we remain more
    // conservative here to avoid pathological cycles arising from the default scheduling behavior,
    // though sacrificing performance by doing so.
    parallel::schedule_in_order(children)
        .map_with_db(db, |db, (_, child)| {
            let prefetch = || prefetch_root(db, file, index, child);
            catch(db, file, AssertUnwindSafe(prefetch))?
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use ruff_db::files::system_path_to_file;
    use ruff_db::system::{DbWithWritableSystem as _, SystemPathBuf};
    use ruff_db::testing::assert_function_query_was_not_run;
    use ty_python_core::semantic_index;
    use ty_python_semantic::Db as _;

    use super::scope_prefetch_pending;
    use crate::ProjectMetadata;
    use crate::db::testing::TestDb;

    #[test]
    fn scope_prefetch_tracks_direct_edits() -> anyhow::Result<()> {
        // Scope prefetching requires more than one worker.
        let pool = rayon::ThreadPoolBuilder::new().num_threads(2).build()?;
        pool.install(|| {
            let root = SystemPathBuf::from("/project");
            let path = root.join("main.py");
            let library = root.join("library.py");
            let mut db = TestDb::new(ProjectMetadata::new("test", root));
            db.write_file(&library, "value = 1")?;
            db.write_file(&path, "from library import value\nx: int = value")?;
            let file = system_path_to_file(&db, &path)?;
            let pending = |db: &TestDb| {
                scope_prefetch_pending(db, db.program_file(file)).load(Ordering::Relaxed)
            };

            assert!(db.check_file(file).is_empty());
            assert!(!pending(&db));

            // Changing a dependency can invalidate diagnostics without resetting prefetching.
            db.write_file(&library, "value = 'oops'")?;
            assert!(!pending(&db));
            let diagnostics = db.check_file(file);
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].id().as_str(), "invalid-assignment");

            // The scheduler can decide to prefetch again before building the new index.
            db.write_file(&path, "from library import value\nx: str = value")?;
            db.take_salsa_events();
            assert!(pending(&db));
            let events = db.take_salsa_events();
            assert_function_query_was_not_run(&db, semantic_index, db.program_file(file), &events);
            assert!(db.check_file(file).is_empty());
            assert!(!pending(&db));
            Ok(())
        })
    }
}
