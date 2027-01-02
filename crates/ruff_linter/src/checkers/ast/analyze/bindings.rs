use ruff_python_semantic::{BindingKind, Modules};
use ruff_text_size::Ranged;

use crate::Fix;
use crate::checkers::ast::Checker;
use crate::codes::Rule;
use crate::rules::{
    airflow, flake8_import_conventions, flake8_pyi, flake8_pytest_style, flake8_return,
    flake8_type_checking, pyflakes, pylint, pyupgrade, refurb, ruff,
};

/// Run lint rules over the [`Binding`]s.
pub(crate) fn bindings(checker: &Checker) {
    let check_airflow = checker.is_rule_enabled(Rule::Airflow3Removal)
        && checker.semantic().seen_module(Modules::AIRFLOW);
    let check_bindings = checker.any_rule_enabled(&[
        Rule::AssignmentInAssert,
        Rule::InvalidAllFormat,
        Rule::InvalidAllObject,
        Rule::NonAsciiName,
        Rule::UnaliasedCollectionsAbcSetImport,
        Rule::UnconventionalImportAlias,
        Rule::UnsortedDunderSlots,
        Rule::UnusedVariable,
        Rule::UnquotedTypeAlias,
        Rule::UsedDummyVariable,
        Rule::PytestUnittestRaisesAssertion,
        Rule::ForLoopWrites,
        Rule::CustomTypeVarForSelf,
        Rule::PrivateTypeParameter,
        Rule::UnnecessaryAssign,
        Rule::UnnecessaryAssignBeforeYield,
    ]);
    if !check_airflow && !check_bindings {
        return;
    }

    for (binding_id, binding) in checker.semantic.bindings.iter_enumerated() {
        if check_airflow && let BindingKind::FunctionDefinition(scope_id) = binding.kind {
            airflow::rules::airflow_3_removal_python_callable(checker, binding, scope_id);
        }
        if checker.is_rule_enabled(Rule::UnnecessaryAssign) {
            if binding.kind.is_function_definition() {
                flake8_return::rules::unnecessary_assign(
                    checker,
                    binding.statement(checker.semantic()).unwrap(),
                );
            }
        }
        if checker.is_rule_enabled(Rule::UnnecessaryAssignBeforeYield) {
            if binding.kind.is_function_definition() {
                ruff::rules::unnecessary_assign_before_yield(
                    checker,
                    binding.statement(checker.semantic()).unwrap(),
                );
            }
        }
        if checker.is_rule_enabled(Rule::UnusedVariable) {
            if binding.kind.is_bound_exception()
                && binding.is_unused()
                && !checker
                    .settings()
                    .dummy_variable_rgx
                    .is_match(binding.name(checker.source()))
            {
                checker
                    .report_diagnostic(
                        pyflakes::rules::UnusedVariable {
                            name: binding.name(checker.source()).to_string(),
                        },
                        binding.range(),
                    )
                    .try_set_fix(|| {
                        pyflakes::fixes::remove_exception_handler_assignment(
                            binding,
                            checker.source_tokens(),
                        )
                        .map(Fix::safe_edit)
                    });
            }
        }
        if checker.is_rule_enabled(Rule::InvalidAllFormat) {
            pylint::rules::invalid_all_format(checker, binding);
        }
        if checker.is_rule_enabled(Rule::InvalidAllObject) {
            pylint::rules::invalid_all_object(checker, binding);
        }
        if checker.is_rule_enabled(Rule::NonAsciiName) {
            pylint::rules::non_ascii_name(checker, binding);
        }
        if checker.is_rule_enabled(Rule::UnconventionalImportAlias) {
            flake8_import_conventions::rules::unconventional_import_alias(
                checker,
                binding,
                &checker.settings().flake8_import_conventions.aliases,
            );
        }
        if checker.is_rule_enabled(Rule::UnaliasedCollectionsAbcSetImport) {
            flake8_pyi::rules::unaliased_collections_abc_set_import(checker, binding);
        }
        if !checker.source_type.is_stub() && checker.is_rule_enabled(Rule::UnquotedTypeAlias) {
            flake8_type_checking::rules::unquoted_type_alias(checker, binding);
        }
        if checker.is_rule_enabled(Rule::UnsortedDunderSlots) {
            ruff::rules::sort_dunder_slots(checker, binding);
        }
        if checker.is_rule_enabled(Rule::UsedDummyVariable) {
            ruff::rules::used_dummy_variable(checker, binding, binding_id);
        }
        if checker.is_rule_enabled(Rule::AssignmentInAssert) {
            ruff::rules::assignment_in_assert(checker, binding);
        }
        if checker.is_rule_enabled(Rule::PytestUnittestRaisesAssertion) {
            flake8_pytest_style::rules::unittest_raises_assertion_binding(checker, binding);
        }
        if checker.is_rule_enabled(Rule::ForLoopWrites) {
            refurb::rules::for_loop_writes_binding(checker, binding);
        }
        if checker.is_rule_enabled(Rule::CustomTypeVarForSelf) {
            flake8_pyi::rules::custom_type_var_instead_of_self(checker, binding);
        }
        if checker.is_rule_enabled(Rule::PrivateTypeParameter) {
            pyupgrade::rules::private_type_parameter(checker, binding);
        }
    }
}
