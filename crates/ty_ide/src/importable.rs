use ty_module_resolver::{Module, file_to_module};
use ty_python_core::ProgramFile;
use ty_python_core::definition::Definition;

use crate::Db;

/// A definition that can't be imported, so code referring to it from another file can't be
/// generated.
pub(crate) struct NotImportable;

/// Returns the module to import `definition` from, and the name to import, when code in
/// `current` needs an import to refer to it.
///
/// Returns `Ok(None)` when no import is needed or possible, such as when `definition` is in
/// `current` itself or its file isn't part of a resolvable module. Returns `Err` when the
/// definition can never be imported: it's inside a class or function body, so
/// `from <module> import <name>` can't reach it, or its module only exists in stubs.
pub(crate) fn importable_definition<'db>(
    db: &'db dyn Db,
    current: ProgramFile<'db>,
    definition: Definition<'db>,
) -> Result<Option<(Module<'db>, Option<String>)>, NotImportable> {
    if !definition.file_scope(db).is_global() {
        return Err(NotImportable);
    }

    let Some(module) = file_to_module(db, definition.program_file(db).resolver_file(db)) else {
        return Ok(None);
    };

    // Types like `ty_extensions.Unknown` only exist in stubs and cannot be imported at runtime.
    if module.is_known_stub_only(db) {
        return Err(NotImportable);
    }

    if definition.file(db) == current.file(db) {
        return Ok(None);
    }

    Ok(Some((module, definition.name(db))))
}
