use ty_module_resolver::KnownModule;
use ty_python_core::definition::Definition;
use ty_python_core::use_def_map;

use crate::place::definitions::DefinitionResolution;
use crate::place::known_module_symbol;
use crate::types::{
    FunctionType, KnownClass, StaticClassLiteral, Type, UnionType, may_exist_at_runtime,
};
use crate::{Db, ProgramEnvironment};

mod collection;
mod fixtures;

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "parts of the shared model are reserved for the type-inference consumer"
    )
)]
pub(crate) mod parametrization;

pub use collection::{PytestTest, pytest_tests_in_file};
pub(crate) use fixtures::fixture_parameter_type;
pub use fixtures::{
    FixtureBinding, FixtureExposure, FixtureNameSource, fixture_bindings_for_parameter,
    fixture_exposures_for_definition, pytest_global_plugin_files, pytest_registered_plugin_files,
};

/// Widens `*args` to accept strings for the affected versions of pytest's `LocalPath.join`.
///
/// TODO: Remove this workaround once all supported pytest versions include
/// `str` in the `LocalPath.join` annotation. See <https://github.com/pytest-dev/pytest/pull/15618>.
pub(crate) fn patch_local_path_join<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
    function: FunctionType<'db>,
) -> FunctionType<'db> {
    // Widening one overload could shadow another that already accepts strings, so only
    // patch methods with a single signature.
    let [signature] = function.signature(db).overloads.as_slice() else {
        return function;
    };

    // Restrict the patch to a `join` defined in the class itself.
    if signature
        .definition()
        .is_none_or(|definition| definition.scope(db) != class.body_scope(db))
    {
        return function;
    }

    let env = ProgramEnvironment::from_file(function.program_file(db));

    function.map_signatures(db, |signature| {
        signature.map_variadic_types(|ty| local_path_join_args_type(db, &env, ty))
    })
}

fn local_path_join_args_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    annotated_type: Type<'db>,
) -> Option<Type<'db>> {
    let protocol = annotated_type.as_protocol_instance()?.class_origin(db)?;
    let path_like = known_module_symbol(db, env, KnownModule::Os, "PathLike")
        .ignore_possibly_undefined()?
        .as_class_literal()?;
    let str_ty = KnownClass::Str.to_instance(db, env);

    // Only widen the annotation if it is exactly `os.PathLike[str]`.
    if protocol.class_literal(db) != path_like || protocol.specialization(db)?.types(db) != [str_ty]
    {
        return None;
    }

    Some(UnionType::from_two_elements(
        db,
        env,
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
