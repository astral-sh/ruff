//! Reuse the type calculations of a straight-line function independently of its syntax.
//!
//! Lowering resolves inputs against the current use-def graph, including lookups that fail.
//! Only the resulting types and body-local operands cross the query boundary. Diagnostics,
//! suppression decisions and expression keys are reconstructed against the current tree.

use std::cell::Cell;

use ruff_python_ast::{self as ast, ExprContext, helpers::is_dotted_name};
use ruff_text_size::Ranged;
use rustc_hash::FxHashMap;
use ty_module_resolver::ImportingFile;

use super::binary_expressions::{BinaryContext, BinaryInferenceState, is_numeric_operand};
use super::function::expected_return_type;
use super::{TypeInferenceBuilder, apply_literal_context};
use crate::types::constraints::ConstraintSetBuilder;
use crate::types::diagnostic::report_unsupported_binary_operation;
use crate::types::function::OverloadLiteral;
use crate::types::relation::TypeRelation;
use crate::types::typevar::TypeVarSet;
use crate::types::{SpecialFormType, Type, TypeContext};
use crate::{Db, Program, ProgramEnvironment};

/// Postorder indexes are local to this body. No file, source range, or scope ID is part of them.
type Id = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
enum Operation<'db> {
    Input(Type<'db>),
    Integer(i64),
    Copy(Id),
    Binary {
        left: Id,
        op: ast::Operator,
        right: Id,
        context: TypeContext<'db>,
    },
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
struct Body<'db> {
    #[returns(copy)]
    program: Program<'db>,
    #[returns(copy)]
    expected: Option<Type<'db>>,
    #[returns(ref)]
    operations: Box<[Operation<'db>]>,
}

#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct BodyResult<'db> {
    accepted_return: Option<Type<'db>>,
    types: Box<[Type<'db>]>,
    diagnostics: Box<[(Id, BodyDiagnostic<'db>)]>,
}

#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
enum BodyDiagnostic<'db> {
    DivisionByZero(Type<'db>),
    Deprecated(OverloadLiteral<'db>),
    Unsupported,
}

struct Evaluator<'db> {
    db: &'db dyn Db,
    env: ProgramEnvironment<'db>,
    division: Cell<Option<Type<'db>>>,
}

impl<'db> BinaryContext<'db, Id> for Evaluator<'db> {
    fn db(&self) -> &'db dyn Db {
        self.db
    }
    fn program_environment(&self) -> &ProgramEnvironment<'db> {
        &self.env
    }

    fn check_division_by_zero(&self, _id: Id, _: ast::Operator, left: Type<'db>) -> bool {
        if !is_numeric_operand(self.db, left) {
            return false;
        }
        self.division.set(Some(left));
        true
    }

    fn union_operand_types(&self, _: [Type<'db>; 2]) -> Option<Type<'db>> {
        // Lowering rejects `|`, whose type-expression interpretation needs the lexical scope.
        None
    }
}

#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
fn infer_lowered_body<'db>(db: &'db dyn Db, body: Body<'db>) -> BodyResult<'db> {
    let evaluator = Evaluator {
        db,
        env: ProgramEnvironment::from_program(body.program(db)),
        division: Cell::new(None),
    };
    let mut diagnostics = Vec::new();
    let operations = body.operations(db);
    let mut types = Vec::with_capacity(operations.len());
    for (id, operation) in operations.iter().copied().enumerate() {
        let ty = match operation {
            Operation::Input(ty) => ty,
            Operation::Integer(n) => Type::int_literal(n),
            Operation::Copy(source) => types[source],
            Operation::Binary {
                left,
                op,
                right,
                context,
            } => {
                let mut state = BinaryInferenceState::default();
                let result = evaluator.infer_binary_expression_type(
                    id,
                    types[left],
                    types[right],
                    op,
                    &mut state,
                );
                if let Some(left) = evaluator.division.take() {
                    diagnostics.push((id, BodyDiagnostic::DivisionByZero(left)));
                }
                diagnostics.extend(
                    state
                        .deprecated_functions
                        .into_iter()
                        .map(|f| (id, BodyDiagnostic::Deprecated(f))),
                );
                let ty = result.unwrap_or_else(|| {
                    diagnostics.push((id, BodyDiagnostic::Unsupported));
                    Type::unknown()
                });
                apply_literal_context(db, &evaluator.env, ty, context)
            }
        };
        types.push(ty);
    }
    // Prove the common lexical return check here. A nontrivial constraint still needs the
    // public signature, and stays in the ordinary checker. The caller also checks that the
    // projected expression type agrees (a contextual generic name can specialize on replay).
    let accepted_return = types.last().copied().filter(|ty| {
        body.expected(db).is_some_and(|expected| {
            let builder = ConstraintSetBuilder::new();
            ty.has_relation_to(
                db,
                &evaluator.env,
                expected_return_type(db, &evaluator.env, expected),
                builder.unlimited(),
                TypeVarSet::None,
                TypeRelation::Assignability,
            )
            .is_trivially_always_satisfied()
        })
    });
    BodyResult {
        accepted_return,
        types: types.into_boxed_slice(),
        diagnostics: diagnostics.into_boxed_slice(),
    }
}

/// Syntax is borrowed only while projecting this revision. Plan the whole body before
/// resolving a single name so rejecting a shape cannot leave a partial inference behind.
#[derive(Clone, Copy)]
enum Step<'ast> {
    Input,
    Integer(i64),
    Local(Id),
    Store(Id),
    Binary(Id, &'ast ast::ExprBinOp, Id),
}

#[derive(Default)]
struct Lowering<'ast> {
    steps: Vec<(
        &'ast ast::Expr,
        Step<'ast>,
        bool,
        Option<&'ast ast::ExprName>,
    )>,
    locals: FxHashMap<&'ast str, Id>,
    assignment: Option<&'ast ast::ExprName>,
    has_binary: bool,
}

impl<'ast> Lowering<'ast> {
    fn push(&mut self, expr: &'ast ast::Expr, step: Step<'ast>, contextual: bool) -> Id {
        let id = self.steps.len();
        self.steps.push((expr, step, contextual, self.assignment));
        id
    }

    fn expression(&mut self, expr: &'ast ast::Expr, contextual: bool) -> Option<Id> {
        let step = match expr {
            ast::Expr::BinOp(bin) if bin.op != ast::Operator::BitOr => {
                self.has_binary = true;
                let left = self.expression(&bin.left, contextual && bin.left.is_bin_op_expr())?;
                let right =
                    self.expression(&bin.right, contextual && bin.right.is_bin_op_expr())?;
                Step::Binary(left, bin, right)
            }
            ast::Expr::Name(name) if name.ctx == ExprContext::Load => self
                .locals
                .get(name.id.as_str())
                .copied()
                .map_or(Step::Input, Step::Local),
            ast::Expr::NumberLiteral(literal) if !contextual => {
                if let ast::Number::Int(n) = &literal.value
                    && let Some(n) = n.as_i64()
                {
                    Step::Integer(n)
                } else {
                    Step::Input
                }
            }
            ast::Expr::NumberLiteral(_)
            | ast::Expr::BooleanLiteral(_)
            | ast::Expr::NoneLiteral(_)
            | ast::Expr::StringLiteral(_)
            | ast::Expr::BytesLiteral(_) => Step::Input,
            ast::Expr::Attribute(_) if is_dotted_name(expr) => Step::Input,
            _ => return None,
        };
        Some(self.push(expr, step, contextual))
    }
}

impl<'db, 'ast> TypeInferenceBuilder<'db, 'ast> {
    pub(super) fn try_infer_lowered_body(
        &mut self,
        function: &'ast ast::StmtFunctionDef,
    ) -> Result<Option<Type<'db>>, ()> {
        let Some((ast::Stmt::Return(ret), prefix)) = function.body.split_last() else {
            return Err(());
        };
        let Some(value) = ret.value.as_deref() else {
            return Err(());
        };
        let (doc, prefix) = match prefix.split_first() {
            Some((ast::Stmt::Expr(doc), rest)) if doc.value.is_string_literal_expr() => {
                (Some(doc.value.as_ref()), rest)
            }
            _ => (None, prefix),
        };
        let mut lowering = Lowering::default();
        let db = self.db();
        let env = self.program_environment();
        for statement in prefix {
            let ast::Stmt::Assign(assign) = statement else {
                return Err(());
            };
            let [target @ ast::Expr::Name(name)] = assign.targets.as_slice() else {
                return Err(());
            };
            // Only plain function locals without declarations. Parameter rebinding, special
            // assignments and standalone regions retain their ordinary binding validation.
            if name.ctx != ExprContext::Store
                || name.id == "TYPE_CHECKING"
                || function
                    .parameters
                    .iter()
                    .any(|p| p.name().as_str() == name.id.as_str())
                || self.index.try_statement(statement).is_some()
                || self.index.is_standalone_expression(assign.value.as_ref())
                || SpecialFormType::try_from_file_and_name(
                    db,
                    ImportingFile::File(self.file(), env.resolver_environment(db)),
                    &name.id,
                )
                .is_some()
            {
                return Err(());
            }
            lowering.assignment = Some(name);
            let Some(source) = lowering.expression(&assign.value, false) else {
                return Err(());
            };
            let id = lowering.push(target, Step::Store(source), false);
            lowering.locals.insert(name.id.as_str(), id);
        }
        lowering.assignment = None;
        if lowering.expression(value, true).is_none()
            || (!lowering.has_binary && function.returns.is_none())
            || self.module().has_syntax_errors()
        {
            return Err(());
        }
        let tcx = self.return_type_context(ret);
        if tcx
            .expected_type()
            .is_some_and(|ty| match ty.resolve_type_alias(db) {
                Type::TypeForm(_) => true,
                Type::Union(union) => union
                    .elements(db)
                    .iter()
                    .any(|ty| matches!(ty.resolve_type_alias(db), Type::TypeForm(_))),
                _ => false,
            })
        {
            return Err(());
        }
        if let Some(doc) = doc {
            self.store_expression_type(doc, Type::literal_string());
        }

        let previous_diagnostics = self.context.take_diagnostics();
        let mut input_diagnostics = Vec::new();
        let mut operations = Vec::with_capacity(lowering.steps.len());
        for (id, &(expr, step, contextual, assignment)) in lowering.steps.iter().enumerate() {
            let context = if contextual {
                tcx
            } else {
                TypeContext::default()
            };
            operations.push(match step {
                Step::Input => {
                    let previous = self.typevar_binding_context;
                    if let Some(target) = assignment {
                        self.typevar_binding_context =
                            Some(self.index.expect_single_definition(target));
                    }
                    // Resolve every actual read, including missing globals and closure cells.
                    // Lookup diagnostics and expected types belong to the current syntax.
                    let ty = self.infer_expression(expr, context);
                    self.typevar_binding_context = previous;
                    let diagnostics = self.context.take_diagnostics();
                    if !diagnostics.is_empty() {
                        input_diagnostics.push((id, diagnostics));
                    }
                    Operation::Input(ty)
                }
                Step::Integer(n) => Operation::Integer(n),
                Step::Local(source) | Step::Store(source) => Operation::Copy(source),
                Step::Binary(left, bin, right) => Operation::Binary {
                    left,
                    op: bin.op,
                    right,
                    context,
                },
            });
        }
        let body = Body::new(
            db,
            env.program(db),
            tcx.expected_type(),
            operations.into_boxed_slice(),
        );
        let result = infer_lowered_body(db, body);
        self.context.append_diagnostics(&previous_diagnostics);
        let mut input_diagnostics = input_diagnostics.into_iter().peekable();
        let mut diagnostics = result.diagnostics.iter().peekable();
        let mut last = Type::unknown();
        for (id, &(expr, step, contextual, _)) in lowering.steps.iter().enumerate() {
            let mut ty = result.types[id];
            match step {
                Step::Input => {
                    if let Some((_, diagnostics)) = input_diagnostics.next_if(|(at, _)| *at == id) {
                        self.context.append_diagnostics(&diagnostics);
                    }
                }
                Step::Binary(left, bin, right) => {
                    let op = bin.op;
                    let mut deprecated = Vec::new();
                    let mut unsupported = false;
                    while let Some((_, diagnostic)) = diagnostics.next_if(|(at, _)| *at == id) {
                        match diagnostic {
                            BodyDiagnostic::DivisionByZero(lhs) => {
                                self.check_division_by_zero(bin.into(), op, *lhs);
                            }
                            BodyDiagnostic::Deprecated(f) => deprecated.push(*f),
                            BodyDiagnostic::Unsupported => unsupported = true,
                        }
                    }
                    self.report_deprecated_functions(bin, deprecated);
                    if unsupported {
                        report_unsupported_binary_operation(
                            &self.context,
                            bin,
                            result.types[left],
                            result.types[right],
                            op,
                        );
                    }
                    self.store_expression_type(expr, ty);
                }
                Step::Local(_) => {
                    self.check_deprecated(expr, ty);
                    let context = if contextual {
                        tcx
                    } else {
                        TypeContext::default()
                    };
                    if let Some(target) = context.expected_type() {
                        ty = self.specialize_generic_class_from_context(ty, target);
                    }
                    ty = self.finish_expression_type(expr, ty, context);
                }
                Step::Store(_) | Step::Integer(_) => self.store_expression_type(expr, ty),
            }
            last = ty;
        }
        self.record_return_type(last, value.range());
        Ok(result.accepted_return.filter(|ty| *ty == last))
    }
}
