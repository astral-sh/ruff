use ruff_python_ast as ast;
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{Expr, Stmt};
use ruff_python_semantic::SemanticModel;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for unnecessary direct calls to lambda expressions.
///
/// ## Why is this bad?
/// Calling a lambda expression directly is unnecessary. The expression can be
/// executed inline instead to improve readability.
///
/// ## Example
/// ```python
/// area = (lambda r: 3.14 * r**2)(radius)
/// ```
///
/// Use instead:
/// ```python
/// area = 3.14 * radius**2
/// ```
///
/// ## References
/// - [Python documentation: Lambdas](https://docs.python.org/3/reference/expressions.html#lambda)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.153", category = Category::Complexity)]
pub(crate) struct UnnecessaryDirectLambdaCall;

impl Violation for UnnecessaryDirectLambdaCall {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Lambda expression called directly. Execute the expression inline instead.".to_string()
    }
}

/// PLC3002
pub(crate) fn unnecessary_direct_lambda_call(checker: &Checker, call: &ast::ExprCall) {
    let Expr::Lambda(lambda) = call.func.as_ref() else {
        return;
    };

    // Inside a class body, class-scope names are not visible inside comprehensions (except the
    // outermost `for` iterable) or nested scopes, so an immediately-invoked lambda may be used
    // to capture them.
    if checker.semantic().current_scope().kind.is_class()
        && is_necessary_class_scope_lambda(checker.semantic(), lambda, &call.arguments)
    {
        return;
    }

    checker.report_diagnostic(UnnecessaryDirectLambdaCall, call.range());
}

/// Return `true` if `lambda` captures at least one class-scope (or unresolved) expression into a
/// parameter that is referenced inside a nested scope within `lambda.body`.
fn is_necessary_class_scope_lambda(
    semantic: &SemanticModel,
    lambda: &ast::ExprLambda,
    arguments: &ast::Arguments,
) -> bool {
    let Some(parameters) = lambda.parameters.as_deref() else {
        return false;
    };

    let captured_params = collect_class_scoped_parameters(semantic, parameters, arguments);
    if captured_params.is_empty() {
        return false;
    }

    let mut visitor = ClassScopeCaptureVisitor {
        params: &captured_params,
        shadowed: Vec::new(),
        nested_scope_depth: 0,
        found: false,
    };
    visitor.visit_expr(&lambda.body);
    visitor.found
}

/// Collect parameter names whose bound argument (or default) references a class-scope or
/// unresolved name.
fn collect_class_scoped_parameters<'a>(
    semantic: &SemanticModel,
    parameters: &'a ast::Parameters,
    arguments: &'a ast::Arguments,
) -> Vec<&'a str> {
    let mut captured = Vec::new();

    let starred_args_reference_class = arguments
        .args
        .iter()
        .skip_while(|arg| !arg.is_starred_expr())
        .any(|arg| references_class_scope_name(semantic, arg));
    let double_starred_kwargs_reference_class = arguments
        .keywords
        .iter()
        .any(|kw| kw.arg.is_none() && references_class_scope_name(semantic, &kw.value));

    let posonly_len = parameters.posonlyargs.len();
    for (index, param) in parameters.posonlyargs.iter().enumerate() {
        let is_class_scoped = match arguments.find_positional(index) {
            Some(arg) => references_class_scope_name(semantic, arg),
            None => {
                starred_args_reference_class
                    || param
                        .default
                        .as_deref()
                        .is_some_and(|default| references_class_scope_name(semantic, default))
            }
        };
        if is_class_scoped {
            captured.push(param.name().as_str());
        }
    }

    for (index, param) in parameters.args.iter().enumerate() {
        let is_class_scoped = match arguments.find_argument_value(param.name(), posonly_len + index)
        {
            Some(arg) => references_class_scope_name(semantic, arg),
            None => {
                starred_args_reference_class
                    || double_starred_kwargs_reference_class
                    || param
                        .default
                        .as_deref()
                        .is_some_and(|default| references_class_scope_name(semantic, default))
            }
        };
        if is_class_scoped {
            captured.push(param.name().as_str());
        }
    }

    for param in &parameters.kwonlyargs {
        let is_class_scoped = match arguments.find_keyword(param.name()) {
            Some(kw) => references_class_scope_name(semantic, &kw.value),
            None => {
                double_starred_kwargs_reference_class
                    || param
                        .default
                        .as_deref()
                        .is_some_and(|default| references_class_scope_name(semantic, default))
            }
        };
        if is_class_scoped {
            captured.push(param.name().as_str());
        }
    }

    if let Some(vararg) = &parameters.vararg {
        let pos_param_count = posonly_len + parameters.args.len();
        let has_class_vararg = starred_args_reference_class
            || arguments
                .args
                .iter()
                .take_while(|arg| !arg.is_starred_expr())
                .skip(pos_param_count)
                .any(|arg| references_class_scope_name(semantic, arg));
        if has_class_vararg {
            captured.push(vararg.name().as_str());
        }
    }

    if let Some(kwarg) = &parameters.kwarg {
        let has_class_kwarg = arguments.keywords.iter().any(|kw| {
            let is_extra_kw = kw.arg.as_ref().is_none_or(|name| {
                !parameters
                    .args
                    .iter()
                    .chain(&parameters.kwonlyargs)
                    .any(|param| param.name() == name.as_str())
            });
            is_extra_kw && references_class_scope_name(semantic, &kw.value)
        });
        if has_class_kwarg {
            captured.push(kwarg.name().as_str());
        }
    }

    captured
}

/// Return `true` if `expr` references a name bound in the current (class) scope, an unresolved
/// name, or an assignment expression (`:=`) that cannot be inlined into a nested scope.
fn references_class_scope_name(semantic: &SemanticModel, expr: &Expr) -> bool {
    struct ClassScopeRefVisitor<'a, 'b> {
        semantic: &'a SemanticModel<'b>,
        found: bool,
    }

    impl<'a> Visitor<'a> for ClassScopeRefVisitor<'a, '_> {
        fn visit_stmt(&mut self, _stmt: &'a Stmt) {}

        fn visit_expr(&mut self, expr: &'a Expr) {
            if self.found {
                return;
            }
            match expr {
                Expr::Name(name) if name.ctx.is_load() => {
                    if self.semantic.resolve_name(name).is_none_or(|binding_id| {
                        self.semantic
                            .is_current_scope(self.semantic.binding(binding_id).scope)
                    }) {
                        self.found = true;
                    }
                }
                Expr::Named(_) => {
                    self.found = true;
                }
                Expr::Lambda(ast::ExprLambda { parameters, .. }) => {
                    // Only parameter defaults are evaluated in the enclosing class scope;
                    // the lambda body is deferred and skips the class scope anyway.
                    if let Some(parameters) = parameters {
                        for default in parameters
                            .iter_non_variadic_params()
                            .filter_map(|param| param.default.as_deref())
                        {
                            self.visit_expr(default);
                        }
                    }
                }
                Expr::ListComp(ast::ExprListComp { generators, .. })
                | Expr::SetComp(ast::ExprSetComp { generators, .. })
                | Expr::Generator(ast::ExprGenerator { generators, .. }) => {
                    // Only the outermost `for` iterable is evaluated in the enclosing class scope.
                    if let Some(first) = generators.first() {
                        self.visit_expr(&first.iter);
                    }
                }
                Expr::DictComp(ast::ExprDictComp { generators, .. }) => {
                    if let Some(first) = generators.first() {
                        self.visit_expr(&first.iter);
                    }
                }
                _ => visitor::walk_expr(self, expr),
            }
        }

        fn visit_body(&mut self, _body: &'a [Stmt]) {}
    }

    let mut visitor = ClassScopeRefVisitor {
        semantic,
        found: false,
    };
    visitor.visit_expr(expr);
    visitor.found
}

struct ClassScopeCaptureVisitor<'a> {
    params: &'a [&'a str],
    shadowed: Vec<&'a str>,
    nested_scope_depth: usize,
    found: bool,
}

impl<'a> ClassScopeCaptureVisitor<'a> {
    fn visit_comprehension(
        &mut self,
        generators: &'a [ast::Comprehension],
        elt_or_key: Option<&'a Expr>,
        value: Option<&'a Expr>,
    ) {
        let Some((first, rest)) = generators.split_first() else {
            return;
        };

        // The outermost `for` iterable is evaluated in the enclosing scope.
        self.visit_expr(&first.iter);
        if self.found {
            return;
        }

        let prev_shadowed_len = self.shadowed.len();
        self.nested_scope_depth += 1;

        for generator in generators {
            self.visit_comprehension_target(&generator.target);
        }
        for expr in &first.ifs {
            self.visit_expr(expr);
        }
        for generator in rest {
            self.visit_expr(&generator.iter);
            for expr in &generator.ifs {
                self.visit_expr(expr);
            }
        }
        if let Some(expr) = elt_or_key {
            self.visit_expr(expr);
        }
        if let Some(expr) = value {
            self.visit_expr(expr);
        }

        self.nested_scope_depth -= 1;
        self.shadowed.truncate(prev_shadowed_len);
    }

    fn visit_comprehension_target(&mut self, target: &'a Expr) {
        match target {
            Expr::Name(name) if name.ctx.is_store() => {
                self.shadowed.push(name.id.as_str());
            }
            Expr::Tuple(ast::ExprTuple { elts, .. }) | Expr::List(ast::ExprList { elts, .. }) => {
                for elt in elts {
                    self.visit_comprehension_target(elt);
                }
            }
            Expr::Starred(ast::ExprStarred { value, .. }) => {
                self.visit_comprehension_target(value);
            }
            _ => self.visit_expr(target),
        }
    }
}

impl<'a> Visitor<'a> for ClassScopeCaptureVisitor<'a> {
    fn visit_stmt(&mut self, _stmt: &'a Stmt) {}

    fn visit_expr(&mut self, expr: &'a Expr) {
        if self.found {
            return;
        }
        match expr {
            Expr::Name(name) if name.ctx.is_load() => {
                if self.nested_scope_depth > 0
                    && self.params.contains(&name.id.as_str())
                    && !self.shadowed.contains(&name.id.as_str())
                {
                    self.found = true;
                }
            }
            Expr::Lambda(ast::ExprLambda {
                parameters, body, ..
            }) => {
                if let Some(parameters) = parameters {
                    for default in parameters
                        .iter_non_variadic_params()
                        .filter_map(|param| param.default.as_deref())
                    {
                        self.visit_expr(default);
                    }
                }
                let prev_shadowed_len = self.shadowed.len();
                if let Some(parameters) = parameters {
                    self.shadowed
                        .extend(parameters.iter().map(|param| param.name().as_str()));
                }
                self.nested_scope_depth += 1;
                self.visit_expr(body);
                self.nested_scope_depth -= 1;
                self.shadowed.truncate(prev_shadowed_len);
            }
            Expr::ListComp(ast::ExprListComp {
                elt, generators, ..
            })
            | Expr::SetComp(ast::ExprSetComp {
                elt, generators, ..
            })
            | Expr::Generator(ast::ExprGenerator {
                elt, generators, ..
            }) => {
                self.visit_comprehension(generators, Some(elt), None);
            }
            Expr::DictComp(ast::ExprDictComp {
                key,
                value,
                generators,
                ..
            }) => {
                self.visit_comprehension(generators, key.as_deref(), Some(value));
            }
            _ => visitor::walk_expr(self, expr),
        }
    }

    fn visit_body(&mut self, _body: &'a [Stmt]) {}
}
