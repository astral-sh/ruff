use std::cmp::Reverse;
use std::panic::AssertUnwindSafe;

use rayon::iter::ParallelIterator;
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::File;
use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_db::source::source_text;
use ty_python_core::{FileScopeId, ProgramFile, SemanticIndex, semantic_index};
use ty_python_semantic::types::check_independent_scope;

use crate::parallel::{self, ParallelIteratorExt};
use crate::{Db, catch, should_check_semantics};

/// The minimum number of independent scopes within the top-level module needed
/// for a file to be eligible for prefetching.
const MIN_INNER_SCOPES: usize = 4;

pub(super) fn prefetch_scopes(db: &dyn Db, file: ProgramFile<'_>) -> Result<(), Diagnostic> {
    if rayon::current_num_threads() == 1 {
        return Ok(());
    }

    let source = file.file(db);
    let prefetch = || {
        if !should_check_semantics(db, source) || source_text(db, source).read_error().is_some() {
            return Ok(());
        }

        let index = semantic_index(db, file);
        if index.prefetching_completed() {
            // Prefetching has already completed.
            return Ok(());
        }

        // Only perform prefetching if we have a sufficient number of scopes within the module.
        if index.independent_scopes().nth(MIN_INNER_SCOPES).is_some() {
            let module = parsed_module(db, index.python_file).load(db);
            prefetch_root(db, source, index, &module, FileScopeId::global())?;
        }

        index.set_prefetching_completed();
        Ok(())
    };

    catch(db, source, AssertUnwindSafe(prefetch))?
}

fn prefetch_root(
    db: &dyn Db,
    file: File,
    index: &SemanticIndex<'_>,
    module: &ParsedModuleRef,
    mut root: FileScopeId,
) -> Result<(), Diagnostic> {
    let mut children = loop {
        check_independent_scope(db, index, root, module);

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
            let prefetch = || prefetch_root(db, file, index, module, child);
            catch(db, file, AssertUnwindSafe(prefetch))?
        })
        .collect()
}
