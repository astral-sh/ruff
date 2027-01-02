use ruff_python_ast::{ExprKind, Parameter, Parameters, SplitVariadic, StmtFunctionDef};

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_semantic::analyze::{function_type, visibility};
use ruff_python_semantic::{Scope, ScopeKind, SemanticModel};
use ruff_text_size::{Ranged, TextRange};

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::registry::Rule;

/// ## What it does
/// Checks for the presence of unused parameters in function definitions.
///
/// ## Why is this bad?
/// A parameter that is defined but not used is likely a mistake, and should
/// be removed to avoid confusion.
///
/// If a variable is intentionally defined-but-not-used, it should be
/// prefixed with an underscore, or some other value that adheres to the
/// [`lint.dummy-variable-rgx`] pattern.
///
/// ## Example
/// ```python
/// def foo(bar, baz):
///     return bar * 2
/// ```
///
/// Use instead:
/// ```python
/// def foo(bar):
///     return bar * 2
/// ```
///
/// ## Options
/// - `lint.dummy-variable-rgx`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.168", category = Category::Pedantic)]
pub(crate) struct UnusedFunctionParameter {
    name: String,
}

impl Violation for UnusedFunctionParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnusedFunctionParameter { name } = self;
        format!("Unused function parameter: `{name}`")
    }
}

/// ## What it does
/// Checks for the presence of unused parameters in instance method definitions.
///
/// ## Why is this bad?
/// A parameter that is defined but not used is likely a mistake, and should
/// be removed to avoid confusion.
///
/// If a variable is intentionally defined-but-not-used, it should be
/// prefixed with an underscore, or some other value that adheres to the
/// [`lint.dummy-variable-rgx`] pattern.
///
/// This rule exempts methods decorated with [`@typing.override`][override].
/// Removing a parameter from a subclass method (or changing a parameter's
/// name) may cause type checkers to complain about a violation of the Liskov
/// Substitution Principle if it means that the method now incompatibly
/// overrides a method defined on a superclass. Explicitly decorating an
/// overriding method with `@override` signals to Ruff that the method is
/// intended to override a superclass method and that a type checker will
/// enforce that it does so; Ruff therefore knows that it should not enforce
/// rules about unused parameters on such methods.
///
/// ## Example
/// ```python
/// class Class:
///     def foo(self, arg1, arg2):
///         print(arg1)
/// ```
///
/// Use instead:
/// ```python
/// class Class:
///     def foo(self, arg1):
///         print(arg1)
/// ```
///
/// ## Options
/// - `lint.dummy-variable-rgx`
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.168", category = Category::Pedantic)]
pub(crate) struct UnusedMethodParameter {
    name: String,
}

impl Violation for UnusedMethodParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnusedMethodParameter { name } = self;
        format!("Unused method parameter: `{name}`")
    }
}

/// ## What it does
/// Checks for the presence of unused parameters in class method definitions.
///
/// ## Why is this bad?
/// A parameter that is defined but not used is likely a mistake, and should
/// be removed to avoid confusion.
///
/// If a variable is intentionally defined-but-not-used, it should be
/// prefixed with an underscore, or some other value that adheres to the
/// [`lint.dummy-variable-rgx`] pattern.
///
/// This rule exempts methods decorated with [`@typing.override`][override].
/// Removing a parameter from a subclass method (or changing a parameter's
/// name) may cause type checkers to complain about a violation of the Liskov
/// Substitution Principle if it means that the method now incompatibly
/// overrides a method defined on a superclass. Explicitly decorating an
/// overriding method with `@override` signals to Ruff that the method is
/// intended to override a superclass method and that a type checker will
/// enforce that it does so; Ruff therefore knows that it should not enforce
/// rules about unused parameters on such methods.
///
/// ## Example
/// ```python
/// class Class:
///     @classmethod
///     def foo(cls, arg1, arg2):
///         print(arg1)
/// ```
///
/// Use instead:
/// ```python
/// class Class:
///     @classmethod
///     def foo(cls, arg1):
///         print(arg1)
/// ```
///
/// ## Options
/// - `lint.dummy-variable-rgx`
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.168", category = Category::Pedantic)]
pub(crate) struct UnusedClassMethodParameter {
    name: String,
}

impl Violation for UnusedClassMethodParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnusedClassMethodParameter { name } = self;
        format!("Unused class method parameter: `{name}`")
    }
}

/// ## What it does
/// Checks for the presence of unused parameters in static method definitions.
///
/// ## Why is this bad?
/// A parameter that is defined but not used is likely a mistake, and should
/// be removed to avoid confusion.
///
/// If a variable is intentionally defined-but-not-used, it should be
/// prefixed with an underscore, or some other value that adheres to the
/// [`lint.dummy-variable-rgx`] pattern.
///
/// This rule exempts methods decorated with [`@typing.override`][override].
/// Removing a parameter from a subclass method (or changing a parameter's
/// name) may cause type checkers to complain about a violation of the Liskov
/// Substitution Principle if it means that the method now incompatibly
/// overrides a method defined on a superclass. Explicitly decorating an
/// overriding method with `@override` signals to Ruff that the method is
/// intended to override a superclass method, and that a type checker will
/// enforce that it does so; Ruff therefore knows that it should not enforce
/// rules about unused parameters on such methods.
///
/// ## Example
/// ```python
/// class Class:
///     @staticmethod
///     def foo(arg1, arg2):
///         print(arg1)
/// ```
///
/// Use instead:
/// ```python
/// class Class:
///     @staticmethod
///     def foo(arg1):
///         print(arg1)
/// ```
///
/// ## Options
/// - `lint.dummy-variable-rgx`
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.168", category = Category::Pedantic)]
pub(crate) struct UnusedStaticMethodParameter {
    name: String,
}

impl Violation for UnusedStaticMethodParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnusedStaticMethodParameter { name } = self;
        format!("Unused static method parameter: `{name}`")
    }
}

/// ## What it does
/// Checks for the presence of unused parameters in lambda expression
/// definitions.
///
/// ## Why is this bad?
/// A parameter that is defined but not used is likely a mistake, and should
/// be removed to avoid confusion.
///
/// If a variable is intentionally defined-but-not-used, it should be
/// prefixed with an underscore, or some other value that adheres to the
/// [`lint.dummy-variable-rgx`] pattern.
///
/// ## Example
/// ```python
/// my_list = [1, 2, 3, 4, 5]
/// squares = map(lambda x, y: x**2, my_list)
/// ```
///
/// Use instead:
/// ```python
/// my_list = [1, 2, 3, 4, 5]
/// squares = map(lambda x: x**2, my_list)
/// ```
///
/// ## Options
/// - `lint.dummy-variable-rgx`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.168", category = Category::Pedantic)]
pub(crate) struct UnusedLambdaParameter {
    name: String,
}

impl Violation for UnusedLambdaParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UnusedLambdaParameter { name } = self;
        format!("Unused lambda parameter: `{name}`")
    }
}

/// The kind of callable whose parameters are checked.
#[derive(Debug, Copy, Clone)]
enum CallableKind {
    Function,
    Method,
    ClassMethod,
    StaticMethod,
    Lambda,
}

impl CallableKind {
    fn check_for(self, checker: &Checker, name: String, range: TextRange) {
        let mut diagnostic = match self {
            Self::Function => checker.report_diagnostic(UnusedFunctionParameter { name }, range),
            Self::Method => checker.report_diagnostic(UnusedMethodParameter { name }, range),
            Self::ClassMethod => {
                checker.report_diagnostic(UnusedClassMethodParameter { name }, range)
            }
            Self::StaticMethod => {
                checker.report_diagnostic(UnusedStaticMethodParameter { name }, range)
            }
            Self::Lambda => checker.report_diagnostic(UnusedLambdaParameter { name }, range),
        };
        diagnostic.add_primary_tag(ruff_db::diagnostic::DiagnosticTag::Unnecessary);
    }

    const fn rule_code(self) -> Rule {
        match self {
            Self::Function => Rule::UnusedFunctionParameter,
            Self::Method => Rule::UnusedMethodParameter,
            Self::ClassMethod => Rule::UnusedClassMethodParameter,
            Self::StaticMethod => Rule::UnusedStaticMethodParameter,
            Self::Lambda => Rule::UnusedLambdaParameter,
        }
    }
}

/// Check a plain function for unused parameters.
fn function(
    callable_kind: CallableKind,
    parameters: Parameters<'_>,
    scope: &Scope,
    checker: &Checker,
) {
    call(callable_kind, parameters.split_variadic(), scope, checker);
}

/// Check a method for unused parameters.
fn method(
    callable_kind: CallableKind,
    parameters: Parameters<'_>,
    scope: &Scope,
    checker: &Checker,
) {
    let mut params = parameters.split_variadic();
    // Skip the first non-variadic parameter (`self` or `cls`).
    params.next();
    call(callable_kind, params, scope, checker);
}

/// Check a function, method, or lambda for unused parameters.
fn call(
    callable_kind: CallableKind,
    mut parameters: SplitVariadic<'_>,
    scope: &Scope,
    checker: &Checker,
) {
    let semantic = checker.semantic();
    let dummy_variable_rgx = &checker.settings().dummy_variable_rgx;
    let check_argument = |parameter: Parameter<'_>| {
        let Some(binding) = scope
            .get(parameter.name().as_str())
            .map(|binding_id| semantic.binding(binding_id))
        else {
            return;
        };
        if binding.kind.is_argument()
            && binding.is_unused()
            && !dummy_variable_rgx.is_match(parameter.name().as_str())
        {
            callable_kind.check_for(checker, parameter.name().to_string(), binding.range());
        }
    };

    for parameter in &mut parameters {
        check_argument(parameter);
    }
    if !checker
        .settings()
        .flake8_unused_arguments
        .ignore_variadic_names
    {
        let (vararg, kwarg) = parameters.into_variadics();
        vararg.into_iter().chain(kwarg).for_each(check_argument);
    }
}

/// Returns `true` if a function appears to be a base class stub. In other
/// words, if it matches the following syntax:
///
/// ```text
/// variable = <string | f-string>
/// raise NotImplementedError(variable)
/// ```
///
/// See also [`is_stub`]. We're a bit more generous in what is considered a
/// stub in this rule to avoid clashing with [`EM101`].
///
/// [`is_stub`]: function_type::is_stub
/// [`EM101`]: https://docs.astral.sh/ruff/rules/string-literal-in-exception/
pub(crate) fn is_not_implemented_stub_with_variable(
    function_def: StmtFunctionDef<'_>,
    semantic: &SemanticModel,
) -> bool {
    // Ignore doc-strings.
    let statements = match function_def.body() {
        body if let Some((stmt, rest)) = body.split_first()
            && let Some(expr) = stmt.as_expr_stmt()
            && expr.value().is_string_literal_expr() =>
        {
            rest
        }
        _ => function_def.body(),
    };

    let Some([assign, raise]) = statements.as_array() else {
        return false;
    };
    let (Some(assign), Some(raise)) = (assign.as_assign_stmt(), raise.as_raise_stmt()) else {
        return false;
    };
    let Some(exception) = raise.exc() else {
        return false;
    };

    if !matches!(
        assign.value().classify(),
        ExprKind::StringLiteral(_) | ExprKind::FString(_)
    ) {
        return false;
    }

    let ExprKind::Call(call_node) = exception.classify() else {
        return false;
    };
    let func = call_node.func();
    let arguments = call_node.arguments();

    if !semantic.match_builtin_expr(func, "NotImplementedError") {
        return false;
    }

    let Some([argument]) = arguments.args().as_array() else {
        return false;
    };

    let Some([target]) = assign.targets().as_array() else {
        return false;
    };

    argument.as_name_expr().map(ruff_python_ast::ExprName::id)
        == target.as_name_expr().map(ruff_python_ast::ExprName::id)
}

/// ARG001, ARG002, ARG003, ARG004, ARG005
pub(crate) fn unused_parameters(checker: &Checker, scope: &Scope) {
    if scope.uses_locals() {
        return;
    }

    let Some(parent) = checker.semantic().first_non_type_parent_scope(scope) else {
        return;
    };

    match &scope.kind {
        ScopeKind::Function(function_def @ stmt_function_def) => {
            let name = stmt_function_def.name();
            let parameters = stmt_function_def.parameters();
            let decorator_list = stmt_function_def.decorator_list();
            match function_type::classify(
                name.as_str(),
                decorator_list,
                parent,
                checker.semantic(),
                &checker.settings().pep8_naming.classmethod_decorators,
                &checker.settings().pep8_naming.staticmethod_decorators,
            ) {
                function_type::FunctionType::Function => {
                    if checker.is_rule_enabled(CallableKind::Function.rule_code())
                        && !function_type::is_stub(*function_def, checker.semantic())
                        && !is_not_implemented_stub_with_variable(*function_def, checker.semantic())
                        && !visibility::is_overload(decorator_list, checker.semantic())
                    {
                        function(CallableKind::Function, parameters, scope, checker);
                    }
                }
                function_type::FunctionType::Method => {
                    if checker.is_rule_enabled(CallableKind::Method.rule_code())
                        && !function_type::is_stub(*function_def, checker.semantic())
                        && !is_not_implemented_stub_with_variable(*function_def, checker.semantic())
                        && (!visibility::is_magic(name.as_str())
                            || visibility::is_init(name.as_str())
                            || visibility::is_call(name.as_str()))
                        && !visibility::is_abstract(decorator_list, checker.semantic())
                        && !visibility::is_override(decorator_list, checker.semantic())
                        && !visibility::is_overload(decorator_list, checker.semantic())
                    {
                        method(CallableKind::Method, parameters, scope, checker);
                    }
                }
                function_type::FunctionType::ClassMethod => {
                    if checker.is_rule_enabled(CallableKind::ClassMethod.rule_code())
                        && !function_type::is_stub(*function_def, checker.semantic())
                        && !is_not_implemented_stub_with_variable(*function_def, checker.semantic())
                        && (!visibility::is_magic(name.as_str())
                            || visibility::is_init(name.as_str())
                            || visibility::is_call(name.as_str()))
                        && !visibility::is_abstract(decorator_list, checker.semantic())
                        && !visibility::is_override(decorator_list, checker.semantic())
                        && !visibility::is_overload(decorator_list, checker.semantic())
                    {
                        method(CallableKind::ClassMethod, parameters, scope, checker);
                    }
                }
                function_type::FunctionType::StaticMethod => {
                    if checker.is_rule_enabled(CallableKind::StaticMethod.rule_code())
                        && !function_type::is_stub(*function_def, checker.semantic())
                        && !is_not_implemented_stub_with_variable(*function_def, checker.semantic())
                        && (!visibility::is_magic(name.as_str())
                            || visibility::is_init(name.as_str())
                            || visibility::is_call(name.as_str()))
                        && !visibility::is_abstract(decorator_list, checker.semantic())
                        && !visibility::is_override(decorator_list, checker.semantic())
                        && !visibility::is_overload(decorator_list, checker.semantic())
                    {
                        function(CallableKind::StaticMethod, parameters, scope, checker);
                    }
                }
                function_type::FunctionType::NewMethod => {
                    if checker.is_rule_enabled(CallableKind::StaticMethod.rule_code())
                        && !function_type::is_stub(*function_def, checker.semantic())
                        && !is_not_implemented_stub_with_variable(*function_def, checker.semantic())
                        && !visibility::is_abstract(decorator_list, checker.semantic())
                        && !visibility::is_override(decorator_list, checker.semantic())
                        && !visibility::is_overload(decorator_list, checker.semantic())
                    {
                        // we use `method()` here rather than `function()`, as although `__new__` is
                        // an implicit staticmethod, `__new__` methods must always have at least one parameter
                        method(CallableKind::StaticMethod, parameters, scope, checker);
                    }
                }
            }
        }
        ScopeKind::Lambda(expr_lambda) => {
            let parameters = expr_lambda.parameters();
            if let Some(parameters) = parameters {
                if checker.is_rule_enabled(CallableKind::Lambda.rule_code()) {
                    function(CallableKind::Lambda, parameters, scope, checker);
                }
            }
        }
        _ => panic!("Expected ScopeKind::Function | ScopeKind::Lambda"),
    }
}
