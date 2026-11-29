//! Source-independent operations in type expressions.
//!
//! A parsed forward reference and an ordinary expression have different node keys and
//! may resolve the same spelling differently. Bind each occurrence in its own inference
//! context. Only the resulting operation is shared. Its result includes the intermediate
//! types the caller needs to populate its own expression map.

use ruff_python_ast as ast;

use super::TypeInferenceBuilder;
use crate::types::diagnostic::report_missing_type_arguments;
use crate::types::infer::InferenceFlags;
use crate::types::infer::legacy_type_alias::type_expression_assignment;
use crate::types::{ClassLiteral, GenericContext, StaticClassLiteral, Type, UnionType};
use crate::{Db, Program, ProgramEnvironment};

/// A direct class reference still needs conversion from a value to the type it names.
/// Everything that depends on a binding owner or can issue diagnostics is handled locally.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, get_size2::GetSize, salsa::SalsaValue)]
enum Operand<'db> {
    Class(ClassLiteral<'db>),
    None,
    Inferred(Type<'db>),
}

#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct BoundUnion<'db> {
    #[returns(copy)]
    program: Program<'db>,
    #[returns(copy)]
    operands: [Operand<'db>; 2],
    #[returns(copy)]
    disable_int_float: bool,
}

impl<'db> BoundUnion<'db> {
    fn evaluate(self, db: &'db dyn Db) -> [Type<'db>; 3] {
        let env = ProgramEnvironment::from_program(self.program(db));
        let [left, right] = self.operands(db).map(|operand| match operand {
            Operand::Class(class) => {
                Type::class_annotation(db, &env, class, self.disable_int_float(db))
            }
            Operand::None => Type::none(db, &env),
            Operand::Inferred(ty) => ty,
        });
        [
            left,
            right,
            UnionType::from_two_elements_leave_aliases(db, &env, left, right),
        ]
    }
}

// A provisional normalization may change when a cycle iterates. In a cycle, run the
// operation in the caller, as OrderedUnionInput does for its own normalization.
#[allow(
    clippy::unnecessary_wraps,
    reason = "Salsa returns None during cycle recovery"
)]
#[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn evaluate_union<'db>(db: &'db dyn Db, op: BoundUnion<'db>) -> Option<[Type<'db>; 3]> {
    Some(op.evaluate(db))
}

impl<'db> TypeInferenceBuilder<'db, '_> {
    fn bind_union_operand(&mut self, expr: &ast::Expr) -> Operand<'db> {
        self.with_type_expression_context(|builder| {
            match expr {
                ast::Expr::NoneLiteral(_) => Operand::None,
                ast::Expr::Name(name) if name.ctx.is_load() => {
                    let (ty, definition) = builder.infer_type_expression_reference(expr);
                    if let Type::ClassLiteral(class) = ty
                        && definition
                            .and_then(|def| type_expression_assignment(builder.db(), def))
                            .is_none()
                    {
                        // A class literal has no free legacy type variables and always denotes
                        // an instance (or the numeric special case). Missing arguments are
                        // diagnosed at the individual reference, with its own suppression state.
                        report_missing_type_arguments(&builder.context, ty, expr);
                        Operand::Class(class)
                    } else {
                        Operand::Inferred(
                            builder.infer_name_or_attribute_type_expression(ty, definition, expr),
                        )
                    }
                }
                _ => Operand::Inferred(builder.infer_type_expression_no_store(expr)),
            }
        })
    }

    pub(super) fn infer_bound_union(&mut self, binary: &ast::ExprBinOp) -> Type<'db> {
        let db = self.db();
        let env = self.program_environment();
        // These exact nodes (including the parser's offsets inside a quoted annotation)
        // form the occurrence's source map. No range or definition from another site is reused.
        let sites = [binary.left.as_ref(), binary.right.as_ref()];
        // Larger expressions can inspect already-stored child types while inferring their
        // siblings. Preserve ordinary left-to-right inference for those expressions.
        if !sites
            .iter()
            .all(|site| matches!(site, ast::Expr::Name(_) | ast::Expr::NoneLiteral(_)))
        {
            let left = self.infer_type_expression(sites[0]);
            let right = self.infer_type_expression(sites[1]);
            return UnionType::from_two_elements_leave_aliases(db, env, left, right);
        }
        let operands = sites.map(|site| self.bind_union_operand(site));
        let [left, right, result] = match operands {
            [Operand::Inferred(left), Operand::Inferred(right)] => [
                left,
                right,
                UnionType::from_two_elements_leave_aliases(db, env, left, right),
            ],
            _ => {
                let op = BoundUnion::new(
                    db,
                    env.program(db),
                    operands,
                    self.inference_flags()
                        .contains(InferenceFlags::DISABLE_INT_FLOAT_SPECIAL_CASE),
                );
                evaluate_union(db, op).unwrap_or_else(|| op.evaluate(db))
            }
        };
        self.store_expression_type(sites[0], left);
        self.store_expression_type(sites[1], right);
        result
    }
}

/// Fixed arities keep the common application keys inline.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(super) enum Arguments<'db> {
    One(Type<'db>),
    Two(Type<'db>, Type<'db>),
}

#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct BoundApplication<'db> {
    #[returns(copy)]
    program: Program<'db>,
    #[returns(copy)]
    class: StaticClassLiteral<'db>,
    #[returns(copy)]
    context: GenericContext<'db>,
    #[returns(copy)]
    arguments: Arguments<'db>,
}

impl<'db> Arguments<'db> {
    pub(super) fn specialize(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        class: StaticClassLiteral<'db>,
        context: GenericContext<'db>,
    ) -> Option<Type<'db>> {
        evaluate_application(
            db,
            BoundApplication::new(db, env.program(db), class, context, self),
        )
    }
}

/// Only exact-arity, ordinary, unconstrained type parameters need no per-argument recovery.
/// On rejection or a cycle the caller resumes ordinary validation with the already-bound
/// arguments, preserving diagnostic locations, recovery types and source order.
#[salsa::tracked(returns(copy), cycle_result=|_, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn evaluate_application<'db>(db: &'db dyn Db, op: BoundApplication<'db>) -> Option<Type<'db>> {
    let env = ProgramEnvironment::from_program(op.program(db));
    let context = op.context(db);
    let arguments = op.arguments(db);
    let valid = |ty| !matches!(ty, Type::TypeVar(tv) if tv.is_paramspec(db));
    if !match arguments {
        Arguments::One(a) => valid(a),
        Arguments::Two(a, b) => valid(a) && valid(b),
    } || context.variables(db).any(|var| {
        var.is_paramspec(db)
            || var.is_typevartuple(db)
            || var.typevar(db).bound_or_constraints(db, &env).is_some()
    }) {
        return None;
    }
    let class = op.class(db).apply_specialization(db, |_| match arguments {
        Arguments::One(a) => context.specialize_partial(db, [Some(a)]),
        Arguments::Two(a, b) => context.specialize_partial(db, [Some(a), Some(b)]),
    });
    Some(Type::instance(db, &env, class))
}
