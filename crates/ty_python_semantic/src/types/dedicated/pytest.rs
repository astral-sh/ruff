use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::use_def_map;

use crate::place::definitions::DefinitionResolution;
use crate::types::context::InferContext;
use crate::types::diagnostic::PYTEST_FIXTURE_TYPE_MISMATCH;
use crate::types::function::OverloadLiteral;
use crate::types::{Signature, may_exist_at_runtime};
use crate::{Db, DisplaySettings};

mod collection;
mod fixtures;

pub use collection::{PytestTest, pytest_tests_in_file};
pub(crate) use fixtures::fixture_parameter_type;
pub use fixtures::{
    FixtureBinding, FixtureExposure, FixtureNameSource, fixture_bindings_for_parameter,
    fixture_exposures_for_definition, pytest_global_plugin_files, pytest_registered_plugin_files,
};

/// Checks whether annotated parameters can accept the values pytest injects into them.
pub(crate) fn check_fixture_parameter_types<'db>(
    context: &InferContext<'db, '_>,
    function: OverloadLiteral<'db>,
    signature: &Signature<'db>,
) {
    if context.in_stub() || !context.is_lint_enabled(&PYTEST_FIXTURE_TYPE_MISMATCH) {
        return;
    }

    let db = context.db();
    let node = function.node(db, context.file(), context.module());
    // Only tests and decorated fixture functions can request fixtures.
    if node.decorator_list.is_empty() && !node.name.starts_with("test") {
        return;
    }

    let env = context.program_environment();
    for parameter in signature.parameters() {
        let (Some(name), Some(definition)) = (parameter.keyword_name(), parameter.definition())
        else {
            continue;
        };
        let DefinitionKind::Parameter(node) = definition.kind(db) else {
            continue;
        };
        let Some(annotation) = node.annotation(context.module()) else {
            continue;
        };
        let Some(injected) = fixture_parameter_type(db, definition) else {
            continue;
        };
        let declared = parameter.annotated_type();
        if injected.is_assignable_to(db, env, declared) {
            continue;
        }

        if let Some(builder) = context.report_lint(&PYTEST_FIXTURE_TYPE_MISMATCH, annotation) {
            let settings =
                DisplaySettings::from_possibly_ambiguous_types(db, env, [injected, declared]);
            builder.into_diagnostic(format_args!(
                "Fixture `{name}` provides `{}`, which is not assignable to the annotated type `{}`",
                injected.display_with(db, env, settings.clone()),
                declared.display_with(db, env, settings),
            ));
        }
    }
}

/// Returns whether `definition` remains bound in its defining scope and may exist at runtime.
fn is_available_definition<'db>(db: &'db dyn Db, definition: Definition<'db>) -> bool {
    let resolution = DefinitionResolution::from_bindings(
        db,
        use_def_map(db, definition.scope(db)).end_of_scope_bindings(definition.place(db)),
    );
    resolution.definitions().contains(&definition) && may_exist_at_runtime(db, definition)
}
