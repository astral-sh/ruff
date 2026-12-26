use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::traversal;
use ruff_python_ast::types::Node;
use ruff_python_ast::visitor;
use ruff_python_ast::visitor::Visitor;
use ruff_python_ast::{self as ast, Comprehension, Expr, ExprContext, Stmt};
use ruff_python_semantic::SemanticModel;
use ruff_text_size::{Ranged, TextRange};

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for function definitions that use a loop variable.
///
/// ## Why is this bad?
/// The loop variable is not bound in the function definition, so it will always
/// have the value it had in the last iteration when the function is called.
///
/// Instead, consider using a default argument to bind the loop variable at
/// function definition time. Or, use `functools.partial`.
///
/// Functions that are only called in the loop iteration that defines them are
/// ignored, since those calls can't observe values from later iterations.
///
/// ## Example
/// ```python
/// adders = [lambda x: x + i for i in range(3)]
/// values = [adder(1) for adder in adders]  # [3, 3, 3]
/// ```
///
/// Use instead:
/// ```python
/// adders = [lambda x, i=i: x + i for i in range(3)]
/// values = [adder(1) for adder in adders]  # [1, 2, 3]
/// ```
///
/// Or:
/// ```python
/// from functools import partial
///
/// adders = [partial(lambda x, i: x + i, i=i) for i in range(3)]
/// values = [adder(1) for adder in adders]  # [1, 2, 3]
/// ```
///
/// ## References
/// - [The Hitchhiker's Guide to Python: Late Binding Closures](https://docs.python-guide.org/writing/gotchas/#late-binding-closures)
/// - [Python documentation: `functools.partial`](https://docs.python.org/3/library/functools.html#functools.partial)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.139", category = Category::Suspicious)]
pub(crate) struct FunctionUsesLoopVariable {
    name: String,
}

impl Violation for FunctionUsesLoopVariable {
    #[derive_message_formats]
    fn message(&self) -> String {
        let FunctionUsesLoopVariable { name } = self;
        format!("Function definition does not bind loop variable `{name}`")
    }
}

#[derive(Default)]
struct LoadedNamesVisitor<'a> {
    loaded: Vec<&'a ast::ExprName>,
    stored: Vec<&'a ast::ExprName>,
}

/// `Visitor` to collect all used identifiers in a statement.
impl<'a> Visitor<'a> for LoadedNamesVisitor<'a> {
    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Name(name) => match &name.ctx {
                ExprContext::Load => self.loaded.push(name),
                ExprContext::Store => self.stored.push(name),
                _ => {}
            },
            _ => visitor::walk_expr(self, expr),
        }
    }
}

/// Return `true` if every use of `function` is a direct call in the loop iteration that defines it.
///
/// In that case, a call can't observe the value of a loop variable from a later iteration. Any other
/// use, such as storing or returning the function, could defer the call until a later iteration.
fn is_only_called_in_same_iteration(
    function: &ast::StmtFunctionDef,
    semantic: &SemanticModel,
) -> bool {
    // A decorator can store the function, and calling a coroutine function doesn't run its body.
    if function.is_async || !function.decorator_list.is_empty() {
        return false;
    }

    // If the name is bound more than once, a use may refer to a function from another iteration.
    let scope = semantic.current_scope();
    let mut binding_ids = scope.get_all(&function.name);
    let (Some(binding_id), None) = (binding_ids.next(), binding_ids.next()) else {
        return false;
    };
    let binding = semantic.binding(binding_id);
    if binding.range != function.name.range() || binding.is_unused() {
        return false;
    }

    // Statements that follow the function in the same suite only run after it has been redefined
    // in the current iteration.
    let Some(suite) = binding
        .source
        .and_then(|source| semantic.parent_statement(source))
        .and_then(|parent| traversal::suite(function, parent))
    else {
        return false;
    };
    let Some(last) = suite.next_siblings().last() else {
        return false;
    };
    let following_statements = TextRange::new(function.end(), last.end());

    let only_called = binding.references().all(|reference_id| {
        let reference = semantic.reference(reference_id);

        let is_callee = reference.expression_id().is_some_and(|expression_id| {
            semantic
                .expressions(expression_id)
                .nth(1)
                .and_then(Expr::as_call_expr)
                .is_some_and(|call| call.func.range() == reference.range())
        });
        if !is_callee {
            return false;
        }

        // Allow recursive calls, along with calls that run as part of the following statements.
        function.range().contains_range(reference.range())
            || (reference.scope_id() == binding.scope
                && following_statements.contains_range(reference.range()))
    });

    only_called && {
        let mut visitor = DeferredExecutionVisitor::default();
        visitor.visit_body(&function.body);
        !visitor.found
    }
}

/// `Visitor` to detect code in a function body that can run after a call to the function returns.
#[derive(Default)]
struct DeferredExecutionVisitor {
    found: bool,
}

impl<'a> Visitor<'a> for DeferredExecutionVisitor {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if stmt.is_function_def_stmt() {
            self.found = true;
        }
        if !self.found {
            visitor::walk_stmt(self, stmt);
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if matches!(
            expr,
            Expr::Lambda(_) | Expr::Generator(_) | Expr::Yield(_) | Expr::YieldFrom(_)
        ) {
            self.found = true;
        }
        if !self.found {
            visitor::walk_expr(self, expr);
        }
    }
}

struct SuspiciousVariablesVisitor<'a, 'b> {
    semantic: &'b SemanticModel<'a>,
    names: Vec<&'a ast::ExprName>,
    safe_functions: Vec<&'a Expr>,
}

/// `Visitor` to collect all suspicious variables (those referenced in
/// functions, but not bound as arguments).
impl<'a> Visitor<'a> for SuspiciousVariablesVisitor<'a, '_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(function) => {
                if is_only_called_in_same_iteration(function, self.semantic) {
                    return;
                }

                let ast::StmtFunctionDef {
                    parameters, body, ..
                } = function;

                // Collect all loaded variable names.
                let mut visitor = LoadedNamesVisitor::default();
                visitor.visit_body(body);

                // Treat any non-arguments as "suspicious".
                self.names
                    .extend(visitor.loaded.into_iter().filter(|loaded| {
                        if visitor.stored.iter().any(|stored| stored.id == loaded.id) {
                            return false;
                        }

                        if parameters.find(&loaded.id).is_some() {
                            return false;
                        }

                        true
                    }));

                return;
            }
            // Mark `return lambda: x` as safe.
            Stmt::Return(ast::StmtReturn {
                value: Some(value),
                range: _,
                node_index: _,
            }) if value.is_lambda_expr() => {
                self.safe_functions.push(value);
            }
            _ => {}
        }
        visitor::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Call(ast::ExprCall {
                func,
                arguments,
                range_start: _,
                node_index: _,
            }) => {
                // Mark immediately-invoked lambdas as safe — the closure
                // is consumed right away, so late-binding is not a concern.
                if func.is_lambda_expr() {
                    self.safe_functions.push(func);
                }

                match func.as_ref() {
                    Expr::Name(ast::ExprName { id, .. }) => {
                        if matches!(id.as_str(), "filter" | "reduce" | "map") {
                            for arg in &*arguments.args {
                                if arg.is_lambda_expr() {
                                    self.safe_functions.push(arg);
                                }
                            }
                        }
                    }
                    Expr::Attribute(ast::ExprAttribute { value, attr, .. }) if attr == "reduce" => {
                        if let Expr::Name(ast::ExprName { id, .. }) = value.as_ref() {
                            if id == "functools" {
                                for arg in &*arguments.args {
                                    if arg.is_lambda_expr() {
                                        self.safe_functions.push(arg);
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }

                for keyword in &*arguments.keywords {
                    if keyword.arg.as_ref().is_some_and(|arg| arg == "key")
                        && keyword.value.is_lambda_expr()
                    {
                        self.safe_functions.push(&keyword.value);
                    }
                }
            }
            Expr::Lambda(ast::ExprLambda {
                parameters,
                body,
                range: _,
                node_index: _,
            }) if !self.safe_functions.contains(&expr) => {
                // Collect all loaded variable names.
                let mut visitor = LoadedNamesVisitor::default();
                visitor.visit_expr(body);

                // Treat any non-arguments as "suspicious".
                self.names
                    .extend(visitor.loaded.into_iter().filter(|loaded| {
                        if visitor.stored.iter().any(|stored| stored.id == loaded.id) {
                            return false;
                        }

                        if parameters
                            .as_ref()
                            .is_some_and(|parameters| parameters.find(&loaded.id).is_some())
                        {
                            return false;
                        }

                        true
                    }));

                return;
            }
            _ => {}
        }
        visitor::walk_expr(self, expr);
    }
}

#[derive(Default)]
struct NamesFromAssignmentsVisitor<'a> {
    names: Vec<&'a str>,
}

/// `Visitor` to collect all names used in an assignment expression.
impl<'a> Visitor<'a> for NamesFromAssignmentsVisitor<'a> {
    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Name(ast::ExprName { id, .. }) => {
                self.names.push(id.as_str());
            }
            Expr::Starred(ast::ExprStarred { value, .. }) => {
                self.visit_expr(value);
            }
            Expr::List(ast::ExprList { elts, .. }) | Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                for expr in elts {
                    self.visit_expr(expr);
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct AssignedNamesVisitor<'a> {
    names: Vec<&'a str>,
}

/// `Visitor` to collect all used identifiers in a statement.
impl<'a> Visitor<'a> for AssignedNamesVisitor<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if stmt.is_function_def_stmt() {
            // Don't recurse.
            return;
        }

        match stmt {
            Stmt::Assign(ast::StmtAssign { targets, .. }) => {
                let mut visitor = NamesFromAssignmentsVisitor::default();
                for expr in targets {
                    visitor.visit_expr(expr);
                }
                self.names.extend(visitor.names);
            }
            Stmt::AugAssign(ast::StmtAugAssign { target, .. })
            | Stmt::AnnAssign(ast::StmtAnnAssign { target, .. })
            | Stmt::For(ast::StmtFor { target, .. }) => {
                let mut visitor = NamesFromAssignmentsVisitor::default();
                visitor.visit_expr(target);
                self.names.extend(visitor.names);
            }
            _ => {}
        }

        visitor::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if expr.is_lambda_expr() {
            // Don't recurse.
            return;
        }

        visitor::walk_expr(self, expr);
    }

    fn visit_comprehension(&mut self, comprehension: &'a Comprehension) {
        let mut visitor = NamesFromAssignmentsVisitor::default();
        visitor.visit_expr(&comprehension.target);
        self.names.extend(visitor.names);

        visitor::walk_comprehension(self, comprehension);
    }
}

/// B023
pub(crate) fn function_uses_loop_variable(checker: &Checker, node: &Node) {
    // Identify any "suspicious" variables. These are defined as variables that are
    // referenced in a function or lambda body, but aren't bound as arguments.
    let suspicious_variables = {
        let mut visitor = SuspiciousVariablesVisitor {
            semantic: checker.semantic(),
            names: Vec::new(),
            safe_functions: Vec::new(),
        };
        match node {
            Node::Stmt(stmt) => visitor.visit_stmt(stmt),
            Node::Expr(expr) => visitor.visit_expr(expr),
        }
        visitor.names
    };

    if !suspicious_variables.is_empty() {
        // Identify any variables that are assigned in the loop (ignoring functions).
        let reassigned_in_loop = {
            let mut visitor = AssignedNamesVisitor::default();
            match node {
                Node::Stmt(stmt) => visitor.visit_stmt(stmt),
                Node::Expr(expr) => visitor.visit_expr(expr),
            }
            visitor.names
        };

        // If a variable was used in a function or lambda body, and assigned in the
        // loop, flag it.
        for name in suspicious_variables {
            if reassigned_in_loop.contains(&name.id.as_str()) {
                if checker.insert_flake8_bugbear_range(name.range()) {
                    checker.report_diagnostic(
                        FunctionUsesLoopVariable {
                            name: name.id.to_string(),
                        },
                        name.range(),
                    );
                }
            }
        }
    }
}
