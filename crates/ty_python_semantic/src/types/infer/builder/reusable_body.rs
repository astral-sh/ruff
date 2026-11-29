//! A position-independent inference query for single-return function bodies.
//!
//! Resolve lexical names and check flow facts in the current revision. The query
//! sees typed inputs and operations in evaluation order. It never needs an AST,
//! a node index, or a diagnostic span. All location-sensitive work stays in the
//! caller, including parameter diagnostics and checking the declared return.

use ruff_python_ast::{self as ast, ExprContext, name::Name};
use ruff_text_size::Ranged;
use ty_python_core::scope::ScopeId;

use super::{TypeInferenceBuilder, comparisons};
use crate::place::{DefinedPlace, Definedness, Place};
use crate::types::{KnownInstanceType, Type, TypeContext, UnionType};
use crate::{Db, ProgramEnvironment};

/// An operand refers to an earlier operation by its index in the body.
#[derive(Debug, Clone, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
enum Operation<'db> {
    Load(Type<'db>),
    Int(i64),
    Bool(bool),
    None,
    String(Box<str>),
    Attribute {
        receiver: usize,
        name: Name,
    },
    Compare {
        left: usize,
        right: usize,
        equal: bool,
    },
}

#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct BodyInput<'db> {
    #[returns(copy)]
    scope: ScopeId<'db>,
    #[returns(deref)]
    operations: Box<[Operation<'db>]>,
}

/// Infer every expression in a supported body, in postorder. A failed lookup
/// or a diagnostic requiring source text asks the caller to run normal inference.
#[salsa::tracked(
    returns(ref),
    cycle_initial=|_, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size,
)]
fn infer_reusable_body<'db>(db: &'db dyn Db, input: BodyInput<'db>) -> Option<Box<[Type<'db>]>> {
    let file = input.scope(db).program_file(db);
    let env = ProgramEnvironment::from_file(file);
    let ops = input.operations(db);
    let mut types: Vec<Type<'db>> = Vec::with_capacity(ops.len());
    for op in ops {
        let ty = match op {
            Operation::Load(ty) => *ty,
            Operation::Int(n) => Type::int_literal(*n),
            Operation::Bool(value) => Type::bool_literal(*value),
            Operation::None => Type::none(db, &env),
            Operation::String(value) => Type::string_literal(db, value.as_ref()),
            Operation::Attribute { receiver, name } => {
                let receiver = types[*receiver];
                // ParamSpec attributes require a binding context. Lookups that
                // can report errors or deprecated properties need the current AST.
                if matches!(receiver, Type::KnownInstance(KnownInstanceType::TypeVar(_)))
                    || receiver.has_generic_instance_attribute(db, &env, name)
                {
                    return None;
                }
                let lookup = receiver.try_member_lookup(db, &env, name).ok()?;
                if lookup.deprecated_properties(db).is_some() {
                    return None;
                }
                let member = lookup.member(db);
                let Place::Defined(place) = member.place else {
                    return None;
                };
                let ty = member.into_lookup_result(db, &env).ok()?.inner_type();
                // Flow narrowing operates on the raw member before the public
                // type conversion. Replaying it on the returned type is sound
                // only when both representations agree.
                if ty != place.ty {
                    return None;
                }
                ty
            }
            Operation::Compare { left, right, equal } => {
                let op = if *equal {
                    ast::CmpOp::Eq
                } else {
                    ast::CmpOp::NotEq
                };
                let ty =
                    comparisons::try_body_comparison(db, file, types[*left], op, types[*right])?;
                UnionType::from_elements(db, &env, [ty])
            }
        };
        types.push(ty);
    }
    Some(types.into_boxed_slice())
}

impl<'db> TypeInferenceBuilder<'db, '_> {
    /// Infer a single-return body using semantic inputs, then bind its result
    /// to this revision's expression nodes. Discard speculative name diagnostics
    /// on fallback so that the ordinary path emits each diagnostic exactly once.
    pub(super) fn try_reuse_body(&mut self, function: &ast::StmtFunctionDef) -> bool {
        let (docstring, statements) = match function.body.split_first() {
            Some((ast::Stmt::Expr(doc), rest)) if doc.value.is_string_literal_expr() => {
                (Some(doc.value.as_ref()), rest)
            }
            _ => (None, function.body.as_slice()),
        };
        let [statement @ ast::Stmt::Return(ret)] = statements else {
            return false;
        };
        let Some(root) = ret.value.as_deref() else {
            return false;
        };
        let db = self.db();
        if !matches!(
            root,
            ast::Expr::Name(_)
                | ast::Expr::Attribute(_)
                | ast::Expr::Compare(_)
                | ast::Expr::NumberLiteral(_)
                | ast::Expr::BooleanLiteral(_)
                | ast::Expr::StringLiteral(_)
                | ast::Expr::NoneLiteral(_)
        ) || !db.is_open_file(self.file())
            || self.index.try_statement(statement).is_some()
        {
            return false;
        }
        let context = self.return_context(ret);
        let expected = context.expected_type();
        if let Some(target) = expected {
            match target.resolve_type_alias(db) {
                Type::TypeForm(_) => return false,
                Type::Union(union)
                    if union
                        .elements(db)
                        .iter()
                        .any(|ty| matches!(ty.resolve_type_alias(db), Type::TypeForm(_))) =>
                {
                    return false;
                }
                _ => {}
            }
        }

        let mut speculative = self.speculate();
        let mut operations = Vec::new();
        let mut nodes = Vec::new();
        if speculative
            .lower_body_expression(root, &mut operations, &mut nodes, 0)
            .is_none()
        {
            return false;
        }

        // Name errors can interleave with deprecated member diagnostics in the
        // ordinary visitor. Preserve their order by rerunning that visitor.
        if speculative.context.has_diagnostics() {
            return false;
        }

        let input = BodyInput::new(db, self.scope(), operations.into_boxed_slice());
        let Some(types) = infer_reusable_body(db, input) else {
            return false;
        };

        debug_assert_eq!(nodes.len(), types.len());
        let mut returned = Type::unknown();
        for (node, &ty) in nodes.iter().copied().zip(types.iter()) {
            if let ast::Expr::Attribute(attribute) = node {
                // A use has an entry in the flow graph even without any
                // narrowing. Check the current flow facts against the raw
                // member before trusting downstream operations on that type.
                let reference = ast::ExprRef::Attribute(attribute);
                if let Some(place) = speculative.source_place(reference) {
                    let (resolved, constraints) = speculative.infer_place_load(&place, reference);
                    if matches!(
                        resolved.place,
                        Place::Defined(DefinedPlace {
                            definedness: Definedness::AlwaysDefined,
                            ..
                        })
                    ) || speculative.narrow_source_place(Some(&place), ty, &constraints) != ty
                    {
                        return false;
                    }
                }
                speculative.check_deprecated(&attribute.attr, ty);
            }
            // Only the root of these expressions receives the return annotation
            // as context. Child comparisons and receiver expressions use none.
            let mut ty = ty;
            let tcx = if std::ptr::eq(node, root) {
                context
            } else {
                TypeContext::default()
            };
            if let Some(target) = tcx.expected_type() {
                match node {
                    ast::Expr::StringLiteral(_) => {
                        speculative.store_maybe_expected_type(node, target);
                    }
                    ast::Expr::Name(_) | ast::Expr::Attribute(_) => {
                        ty = speculative.specialize_generic_class_from_context(ty, target);
                    }
                    _ => {}
                }
            }
            returned = speculative.finish_expression_type(node, ty, tcx);
        }
        if let Some(docstring) = docstring {
            self.store_expression_type(docstring, Type::literal_string());
        }
        self.extend(speculative);
        self.record_return_type(returned, root.range());
        true
    }

    /// Lower only expressions whose effects can be represented by the operation
    /// list. Resolve names now and check attribute narrowing when replaying
    /// the result, using the flow graph for the current revision.
    fn lower_body_expression<'expr>(
        &mut self,
        expr: &'expr ast::Expr,
        ops: &mut Vec<Operation<'db>>,
        nodes: &mut Vec<&'expr ast::Expr>,
        depth: usize,
    ) -> Option<usize> {
        // Leave deeply nested expressions to the stack-protected general visitor.
        if depth >= 32 || self.index.is_standalone_expression(expr) {
            return None;
        }
        let op = match expr {
            ast::Expr::Name(name) if name.ctx == ExprContext::Load => {
                Operation::Load(self.infer_name_load(name))
            }
            ast::Expr::NumberLiteral(number) => {
                let ast::Number::Int(n) = &number.value else {
                    return None;
                };
                Operation::Int(n.as_i64()?)
            }
            ast::Expr::BooleanLiteral(boolean) => Operation::Bool(boolean.value),
            ast::Expr::NoneLiteral(_) => Operation::None,
            ast::Expr::StringLiteral(literal)
                if literal.value.len() <= Self::MAX_STRING_LITERAL_SIZE =>
            {
                Operation::String(literal.value.to_str().into())
            }
            ast::Expr::Attribute(attribute) if attribute.ctx == ExprContext::Load => {
                let receiver =
                    self.lower_body_expression(&attribute.value, ops, nodes, depth + 1)?;
                Operation::Attribute {
                    receiver,
                    name: attribute.attr.id.clone(),
                }
            }
            ast::Expr::Compare(compare) if compare.ops.len() == 1 => {
                let (left, op, right) = compare.iter().next()?;
                let equal = match op {
                    ast::CmpOp::Eq => true,
                    ast::CmpOp::NotEq => false,
                    _ => return None,
                };
                let left = self.lower_body_expression(left, ops, nodes, depth + 1)?;
                let right = self.lower_body_expression(right, ops, nodes, depth + 1)?;
                Operation::Compare { left, right, equal }
            }
            _ => return None,
        };
        let index = ops.len();
        ops.push(op);
        nodes.push(expr);
        Some(index)
    }
}
