use ruff_python_ast::ExceptHandlerExceptHandler;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::registry::Rule;
use crate::rules::{
    flake8_bandit, flake8_blind_except, flake8_bugbear, flake8_builtins, pycodestyle, pylint,
};

/// Run lint rules over an exception handler.
pub(crate) fn except_handler(handler: ExceptHandlerExceptHandler<'_>, checker: &Checker) {
    let type_ = handler.type_();
    let name = handler.name();
    let body = handler.body();

    if checker.is_rule_enabled(Rule::BareExcept) {
        pycodestyle::rules::bare_except(checker, type_, body, handler.into());
    }
    if checker.is_rule_enabled(Rule::RaiseWithoutFromInsideExcept) {
        flake8_bugbear::rules::raise_without_from_inside_except(
            checker,
            name.map(ruff_python_ast::Identifier::as_str),
            body,
        );
    }
    if checker.is_rule_enabled(Rule::CatchExceptionOrBaseException) {
        flake8_blind_except::rules::catch_exception_or_base_exception(
            checker,
            type_,
            name.map(ruff_python_ast::Identifier::as_str),
            body,
        );
    }
    if checker.is_rule_enabled(Rule::TryExceptPass) {
        flake8_bandit::rules::try_except_pass(
            checker,
            handler.into(),
            type_,
            body,
            checker.settings().flake8_bandit.check_typed_exception,
        );
    }
    if checker.is_rule_enabled(Rule::TryExceptContinue) {
        flake8_bandit::rules::try_except_continue(
            checker,
            handler.into(),
            type_,
            body,
            checker.settings().flake8_bandit.check_typed_exception,
        );
    }
    if checker.is_rule_enabled(Rule::ExceptWithEmptyTuple) {
        flake8_bugbear::rules::except_with_empty_tuple(checker, handler.into());
    }
    if checker.is_rule_enabled(Rule::ExceptWithNonExceptionClasses) {
        flake8_bugbear::rules::except_with_non_exception_classes(checker, handler.into());
    }
    if checker.is_rule_enabled(Rule::BinaryOpException) {
        pylint::rules::binary_op_exception(checker, handler.into());
    }
    if let Some(name) = name {
        if checker.is_rule_enabled(Rule::AmbiguousVariableName) {
            pycodestyle::rules::ambiguous_variable_name(checker, name.as_str(), name.range());
        }
        if checker.is_rule_enabled(Rule::BuiltinVariableShadowing) {
            flake8_builtins::rules::builtin_variable_shadowing(
                checker,
                name.as_str(),
                name.range(),
            );
        }
    }
}
