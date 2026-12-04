use ty_module_resolver::{KnownModule, file_to_module};
use ty_python_core::definition::Definition;
use ty_python_core::use_def_map;

use crate::lexical_name_path::lexical_name_path_for_definition;
use crate::place::definitions::DefinitionResolution;
use crate::types::{KnownClass, Type, UnionType, may_exist_at_runtime};
use crate::{Db, ProgramEnvironment};

mod collection;
mod fixtures;

pub use collection::{PytestTest, pytest_tests_in_file};
pub(crate) use fixtures::fixture_parameter_type;
pub use fixtures::{
    FixtureBinding, FixtureExposure, FixtureNameSource, fixture_bindings_for_parameter,
    fixture_exposures_for_definition, pytest_global_plugin_files, pytest_registered_plugin_files,
};

/// Pytest [passes each path component to `os.fspath`], which accepts strings as well as
/// path-like objects. Widen `*args` only for the affected `LocalPath.join` annotation.
///
/// TODO: Remove this workaround once all supported pytest versions include
/// `str` in the `LocalPath.join` annotation. See <https://github.com/pytest-dev/pytest/pull/15618>.
///
/// [passes each path component to `os.fspath`]: https://github.com/pytest-dev/pytest/blob/ae1d0ff57b8bd4252da9ade7353523ac0ac73281/src/_pytest/_py/path.py#L719-L725
pub(crate) fn local_path_join_args_type<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    annotated_type: Type<'db>,
) -> Option<Type<'db>> {
    let file = definition.program_file(db);
    if !file_to_module(db, file.resolver_file(db))?.is_known(db, KnownModule::PytestPyPath)
        || lexical_name_path_for_definition(db, definition)? != ["LocalPath", "join"]
    {
        return None;
    }

    // Match the protocol itself. A type variable bounded by `PathLike[str]` can be
    // shared with other parts of the signature.
    let protocol = annotated_type.as_protocol_instance()?.class_origin(db)?;
    let class = protocol.static_class_literal(db)?;
    if class.name(db) != "PathLike"
        || !file_to_module(db, class.program_file(db).resolver_file(db))?
            .is_known(db, KnownModule::Os)
    {
        return None;
    }

    let env = ProgramEnvironment::from_file(file);
    let str_ty = KnownClass::Str.to_instance(db, &env);
    if protocol.specialization(db)?.types(db) != [str_ty] {
        return None;
    }

    Some(UnionType::from_two_elements(
        db,
        &env,
        str_ty,
        annotated_type,
    ))
}

/// Returns whether `definition` remains bound in its defining scope and may exist at runtime.
fn is_available_definition<'db>(db: &'db dyn Db, definition: Definition<'db>) -> bool {
    let resolution = DefinitionResolution::from_bindings(
        db,
        use_def_map(db, definition.scope(db)).end_of_scope_bindings(definition.place(db)),
    );
    resolution.definitions().contains(&definition) && may_exist_at_runtime(db, definition)
}
