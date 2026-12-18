//! Typed callbacks for rules that inspect the source AST.

use ruff_python_ast as ast;
use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor, TraversalSignal};
use ty_python_semantic::SemanticModel;
use ty_python_semantic::lint::LintMetadata;

use crate::{FileContext, Handler, Lint, Registration, SemanticContext, SyntaxContext};

type SyntaxCheck<N> = fn(&SyntaxContext<'_>, &N);
type SemanticCheck<'db, N> = Box<dyn Fn(&SemanticContext<'_>, &N) + 'db>;

struct Handlers<'db, N> {
    syntax: Vec<Handler<SyntaxCheck<N>>>,
    semantic: Vec<Handler<SemanticCheck<'db, N>>>,
}

impl<N> Default for Handlers<'_, N> {
    fn default() -> Self {
        Self {
            syntax: Vec::new(),
            semantic: Vec::new(),
        }
    }
}

/// Registers a rule for one AST node type.
pub struct NodeRegistration<'a, 'db, N> {
    lint: &'static LintMetadata,
    model: &'db SemanticModel<'db>,
    ast: &'a mut Option<Box<AstChecks<'db>>>,
    handlers: for<'s> fn(&'s mut AstChecks<'db>) -> &'s mut Handlers<'db, N>,
}

impl<'db, N> NodeRegistration<'_, 'db, N> {
    pub fn syntax(self, check: SyntaxCheck<N>) {
        let handlers = (self.handlers)(self.ast.get_or_insert_default());
        handlers.syntax.push(Handler {
            lint: self.lint,
            check,
        });
    }

    pub fn semantic(self, check: impl Fn(&SemanticContext<'_>, &N) + 'db) {
        let handlers = (self.handlers)(self.ast.get_or_insert_default());
        handlers.semantic.push(Handler {
            lint: self.lint,
            check: Box::new(check),
        });
    }

    pub fn prepare<L: Lint<'db, Node = N> + 'db>(self) {
        if let Some(rule) = L::prepare(self.model) {
            self.semantic(move |ctx, node| rule.check(ctx, node));
        }
    }
}

// Generate the registration method and dispatch arm together so each check
// receives the concrete node type it registered for.
macro_rules! ast_checks {
    ($($method:ident => $node:ident),* $(,)?) => {
        #[derive(Default)]
        pub(super) struct AstChecks<'db> {
            $($method: Handlers<'db, ast::$node>,)*
        }

        impl<'db> Registration<'_, 'db> {
            $(pub fn $method(&mut self) -> NodeRegistration<'_, 'db, ast::$node> {
                NodeRegistration {
                    lint: self.lint,
                    model: self.model,
                    ast: &mut self.checks.ast,
                    handlers: |checks| &mut checks.$method,
                }
            })*
        }

        impl Visitor<'_> {
            fn dispatch(&self, node: ast::AnyNodeRef<'_>) {
                match node {
                    $(ast::AnyNodeRef::$node(node) => self.run(&self.checks.$method, node),)*
                    _ => {}
                }
            }
        }
    };
}

ast_checks! {
    mod_module => ModModule,
    stmt_function_def => StmtFunctionDef,
    stmt_class_def => StmtClassDef,
    stmt_assign => StmtAssign,
    stmt_type_alias => StmtTypeAlias,
    stmt_aug_assign => StmtAugAssign,
    stmt_ann_assign => StmtAnnAssign,
    stmt_for => StmtFor,
    stmt_while => StmtWhile,
    stmt_with => StmtWith,
    stmt_if => StmtIf,
    stmt_raise => StmtRaise,
    stmt_try => StmtTry,
    stmt_assert => StmtAssert,
    stmt_import => StmtImport,
    stmt_import_from => StmtImportFrom,
    stmt_global => StmtGlobal,
    stmt_expr => StmtExpr,
    expr_bool_op => ExprBoolOp,
    expr_bin_op => ExprBinOp,
    expr_unary_op => ExprUnaryOp,
    expr_if => ExprIf,
    expr_dict => ExprDict,
    expr_dict_comp => ExprDictComp,
    expr_set => ExprSet,
    expr_compare => ExprCompare,
    expr_call => ExprCall,
    expr_attribute => ExprAttribute,
    expr_subscript => ExprSubscript,
    expr_f_string => ExprFString,
    expr_t_string => ExprTString,
    expr_string_literal => ExprStringLiteral,
    expr_bytes_literal => ExprBytesLiteral,
    expr_number_literal => ExprNumberLiteral,
    expr_lambda => ExprLambda,
    expr_name => ExprName,
    expr_yield => ExprYield,
    expr_tuple => ExprTuple,
    except_handler_except_handler => ExceptHandlerExceptHandler,
    pattern_match_value => PatternMatchValue,
    pattern_match_mapping => PatternMatchMapping,
    pattern_match_star => PatternMatchStar,
    pattern_match_as => PatternMatchAs,
    comprehension => Comprehension,
    parameter => Parameter,
    alias => Alias,
    type_params => TypeParams,
}

impl AstChecks<'_> {
    pub(super) fn run(&self, context: &FileContext<'_>, model: &SemanticModel<'_>) {
        let mut visitor = Visitor {
            model,
            checks: self,
            context,
            ancestors: Vec::new(),
        };
        source_order::walk_node(&mut visitor, context.parsed.syntax().into());
    }
}

struct Visitor<'a> {
    model: &'a SemanticModel<'a>,
    checks: &'a AstChecks<'a>,
    context: &'a FileContext<'a>,
    ancestors: Vec<ast::AnyNodeRef<'a>>,
}

impl Visitor<'_> {
    fn run<N>(&self, handlers: &Handlers<'_, N>, node: &N) {
        for handler in &handlers.syntax {
            (handler.check)(&self.context.syntax(handler.lint, &self.ancestors), node);
        }
        for handler in &handlers.semantic {
            let ctx = SemanticContext {
                model: self.model,
                syntax: self.context.syntax(handler.lint, &self.ancestors),
            };
            (handler.check)(&ctx, node);
        }
    }
}

impl<'a> SourceOrderVisitor<'a> for Visitor<'a> {
    fn enter_node(&mut self, node: ast::AnyNodeRef<'a>) -> TraversalSignal {
        self.dispatch(node);
        self.ancestors.push(node);
        TraversalSignal::Traverse
    }

    fn leave_node(&mut self, _node: ast::AnyNodeRef<'a>) {
        self.ancestors.pop();
    }
}
