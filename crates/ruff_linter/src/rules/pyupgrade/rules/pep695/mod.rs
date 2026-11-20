//! Shared code for [`non_pep695_type_alias`] (UP040),
//! [`non_pep695_generic_class`] (UP046), and [`non_pep695_generic_function`]
//! (UP047)

use ruff_python_ast::{ExprKind, StmtKind};
use std::fmt::Display;

use itertools::Itertools;
use ruff_python_ast::{
    self as ast, Expr, ExprName, ExprSubscript, PythonVersion, TypeParam,
    visitor::{self, Visitor},
};
use ruff_python_semantic::SemanticModel;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::preview::is_type_var_default_enabled;

pub(crate) use non_pep695_generic_class::*;
pub(crate) use non_pep695_generic_function::*;
pub(crate) use non_pep695_type_alias::*;
pub(crate) use private_type_parameter::*;

mod non_pep695_generic_class;
mod non_pep695_generic_function;
mod non_pep695_type_alias;
mod private_type_parameter;

#[derive(Debug)]
pub(crate) enum TypeVarRestriction<'a> {
    /// A type variable with a bound, e.g., `TypeVar("T", bound=int)`.
    Bound(Expr<'a>),
    /// A type variable with constraints, e.g., `TypeVar("T", int, str)`.
    Constraint(Vec<Expr<'a>>),
    /// `AnyStr` is a special case: the only public `TypeVar` defined in the standard library,
    /// and thus the only one that we recognise when imported from another module.
    AnyStr,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum TypeParamKind {
    TypeVar,
    TypeVarTuple,
    ParamSpec,
}

#[derive(Debug)]
pub(crate) struct TypeVar<'a> {
    pub(crate) name: &'a str,
    pub(crate) restriction: Option<TypeVarRestriction<'a>>,
    pub(crate) kind: TypeParamKind,
    pub(crate) default: Option<Expr<'a>>,
}

/// Wrapper for formatting a sequence of [`TypeVar`]s for use as a generic type parameter (e.g. `[T,
/// *Ts, **P]`). See [`DisplayTypeVar`] for further details.
pub(crate) struct DisplayTypeVars<'a> {
    pub(crate) type_vars: &'a [TypeVar<'a>],
    pub(crate) source: &'a str,
}

impl Display for DisplayTypeVars<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let nvars = self.type_vars.len();
        if nvars == 0 {
            return Ok(());
        }
        f.write_str("[")?;
        for (i, tv) in self.type_vars.iter().enumerate() {
            write!(f, "{}", tv.display(self.source))?;
            if i < nvars - 1 {
                f.write_str(", ")?;
            }
        }
        f.write_str("]")?;

        Ok(())
    }
}

/// Used for displaying `type_var`. `source` is the whole file, which will be sliced to recover the
/// `TypeVarRestriction` values for generic bounds and constraints.
pub(crate) struct DisplayTypeVar<'a> {
    type_var: &'a TypeVar<'a>,
    source: &'a str,
}

impl TypeVar<'_> {
    /// PEP 695 has no syntax for bounds or constraints on `TypeVarTuple` or `ParamSpec`.
    fn has_unsupported_restriction(&self) -> bool {
        matches!(
            self.kind,
            TypeParamKind::TypeVarTuple | TypeParamKind::ParamSpec
        ) && self.restriction.is_some()
    }

    fn display<'a>(&'a self, source: &'a str) -> DisplayTypeVar<'a> {
        DisplayTypeVar {
            type_var: self,
            source,
        }
    }
}

impl Display for DisplayTypeVar<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.type_var.kind {
            TypeParamKind::TypeVar => {}
            TypeParamKind::TypeVarTuple => f.write_str("*")?,
            TypeParamKind::ParamSpec => f.write_str("**")?,
        }
        f.write_str(self.type_var.name)?;
        if let Some(restriction) = &self.type_var.restriction {
            f.write_str(": ")?;
            match restriction {
                TypeVarRestriction::Bound(bound) => {
                    f.write_str(&self.source[bound.range()])?;
                }
                TypeVarRestriction::AnyStr => f.write_str("(bytes, str)")?,
                TypeVarRestriction::Constraint(vec) => {
                    match vec.as_slice() {
                        // A single starred expression needs a comma to form a constraint tuple:
                        // `TypeVar("T", *constraints)` becomes `T: (*constraints,)`.
                        [element] => {
                            write!(f, "({element},)", element = &self.source[element.range()])?;
                        }
                        _ => {
                            write!(
                                f,
                                "({})",
                                vec.iter()
                                    .format_with(", ", |expr, f| f(&&self.source[expr.range()])),
                            )?;
                        }
                    }
                }
            }
        }
        if let Some(default) = self.type_var.default {
            f.write_str(" = ")?;
            f.write_str(&self.source[default.range()])?;
        }

        Ok(())
    }
}

impl<'a> From<TypeParam<'a>> for TypeVar<'a> {
    fn from(param: TypeParam<'a>) -> Self {
        let (kind, restriction) = match param.classify() {
            ast::TypeParamKind::TypeVarTuple(_) => (TypeParamKind::TypeVarTuple, None),
            ast::TypeParamKind::ParamSpec(_) => (TypeParamKind::ParamSpec, None),

            ast::TypeParamKind::TypeVar(param) => {
                let restriction = match param.bound().map(Expr::classify) {
                    None => None,
                    Some(ExprKind::Tuple(constraints)) => Some(TypeVarRestriction::Constraint(
                        constraints.elts().iter().collect::<Vec<_>>(),
                    )),
                    Some(bound) => Some(TypeVarRestriction::Bound(bound.view())),
                };

                (TypeParamKind::TypeVar, restriction)
            }
        };

        Self {
            name: param.name().as_str(),
            kind,
            restriction,
            default: param.default(),
        }
    }
}

struct TypeVarReferenceVisitor<'a> {
    /// `None` if unpacked keywords prevent converting the entire declaration. An empty
    /// list means we haven't found any type variables.
    vars: Option<Vec<TypeVar<'a>>>,
    semantic: &'a SemanticModel<'a>,
    /// Tracks whether any non-TypeVars have been seen to avoid replacing generic parameters when an
    /// unknown `TypeVar` is encountered.
    any_skipped: bool,
}

impl<'a> TypeVarReferenceVisitor<'a> {
    fn new(semantic: &'a SemanticModel<'a>) -> Self {
        Self {
            vars: Some(Vec::new()),
            semantic,
            any_skipped: false,
        }
    }
}

/// Recursively collects the names of type variable references present in an expression.
impl<'a> Visitor<'a> for TypeVarReferenceVisitor<'a> {
    fn visit_expr(&mut self, expr: Expr<'a>) {
        let Some(vars) = &mut self.vars else {
            return;
        };

        // special case for typing.AnyStr, which is a commonly-imported type variable in the
        // standard library with the definition:
        //
        // ```python
        // AnyStr = TypeVar('AnyStr', bytes, str)
        // ```
        //
        // As of 01/2025, this line hasn't been modified in 8 years, so hopefully there won't be
        // much to keep updated here. See
        // https://github.com/python/cpython/blob/383af395af828f40d9543ee0a8fdc5cc011d43db/Lib/typing.py#L2806
        //
        // to replace AnyStr with an annotation like [AnyStr: (bytes, str)], we also have to make
        // sure that `bytes` and `str` have their builtin values and have not been shadowed
        if self.semantic.match_typing_expr(expr, "AnyStr")
            && self.semantic.has_builtin_binding("bytes")
            && self.semantic.has_builtin_binding("str")
        {
            vars.push(TypeVar {
                name: "AnyStr",
                restriction: Some(TypeVarRestriction::AnyStr),
                kind: TypeParamKind::TypeVar,
                default: None,
            });
            return;
        }

        match expr.classify() {
            ExprKind::Name(name) if name.ctx().is_load() => {
                match expr_name_to_type_var(self.semantic, name) {
                    TypeVarLookup::Resolved(var) => vars.push(var),
                    TypeVarLookup::Unresolved => self.any_skipped = true,
                    TypeVarLookup::UnpackedKwargs => self.vars = None,
                }
            }
            kind => visitor::walk_expr(self, kind),
        }
    }
}

/// The result of looking up a name as a legacy type variable.
pub(crate) enum TypeVarLookup<'a> {
    /// The name exists and resolves to a type variable with statically known arguments in the
    /// current module.
    ///
    /// For example:
    ///
    /// ```py
    /// from typing import TypeVar
    ///
    /// T = TypeVar("T", bound=int)
    /// ```
    Resolved(TypeVar<'a>),

    /// The name isn't a type variable or we couldn't resolve its definition.
    ///
    /// For example:
    ///
    /// ```py
    /// from somewhere_else import T
    ///
    /// U = "just a string"
    /// ```
    Unresolved,

    /// The constructor is known, but unpacked keywords may supply a bound or default.
    ///
    /// For example:
    ///
    /// ```py
    /// from typing import TypeVar
    ///
    /// T = TypeVar("T", **{"default": int})
    /// ```
    UnpackedKwargs,
}

pub(crate) fn expr_name_to_type_var<'a>(
    semantic: &'a SemanticModel,
    name: ExprName<'a>,
) -> TypeVarLookup<'a> {
    let Some(stmt_assign) = semantic
        .lookup_symbol(name.id().as_str())
        .binding_id()
        .and_then(|binding_id| semantic.binding(binding_id).source)
        .map(|node_id| semantic.statement(node_id))
        .and_then(ast::Stmt::as_assign_stmt)
    else {
        return TypeVarLookup::Unresolved;
    };

    match stmt_assign.value().classify() {
        ExprKind::Subscript(expr_subscript)
            if semantic.match_typing_expr(expr_subscript.value(), "TypeVar") =>
        {
            return TypeVarLookup::Resolved(TypeVar {
                name: name.id(),
                restriction: None,
                kind: TypeParamKind::TypeVar,
                default: None,
            });
        }
        ExprKind::Call(expr_call) => {
            let func = expr_call.func();
            let arguments = expr_call.arguments();

            let kind = if semantic.match_typing_expr(func, "TypeVar") {
                TypeParamKind::TypeVar
            } else if semantic.match_typing_expr(func, "TypeVarTuple") {
                TypeParamKind::TypeVarTuple
            } else if semantic.match_typing_expr(func, "ParamSpec") {
                TypeParamKind::ParamSpec
            } else {
                return TypeVarLookup::Unresolved;
            };

            // Check for keyword arguments that we can't analyze statically.
            //
            // ```python
            // T = TypeVar(**{"name": "T", "default": int})
            // ```
            if arguments.keywords().iter().any(ast::Keyword::is_variadic) {
                return TypeVarLookup::UnpackedKwargs;
            }

            if arguments
                .args()
                .first()
                .is_some_and(ast::Expr::is_string_literal_expr)
            {
                // `default` was added in PEP 696 and Python 3.13. We now support converting
                // TypeVars with defaults to PEP 695 type parameters.
                //
                // ```python
                // T = TypeVar("T", default=Any, bound=str)
                // class slice(Generic[T]): ...
                // ```
                //
                // becomes
                //
                // ```python
                // class slice[T: str = Any]: ...
                // ```
                let default = arguments.find_keyword("default").map(ast::Keyword::value);
                let restriction = if let Some(bound) = arguments.find_keyword("bound") {
                    Some(TypeVarRestriction::Bound(bound.value()))
                } else if arguments.args().get(1).is_some() {
                    Some(TypeVarRestriction::Constraint(
                        arguments.args().iter().skip(1).collect(),
                    ))
                } else {
                    None
                };

                return TypeVarLookup::Resolved(TypeVar {
                    name: name.id(),
                    restriction,
                    kind,
                    default,
                });
            }
        }
        _ => {}
    }
    TypeVarLookup::Unresolved
}

/// Check if the current statement is nested within another [`StmtClassDef`] or [`StmtFunctionDef`].
fn in_nested_context(checker: &Checker) -> bool {
    checker
        .semantic()
        .current_statements()
        .skip(1) // skip the immediate parent, we only call this within a class or function
        .any(|stmt| {
            matches!(
                stmt.classify(),
                StmtKind::ClassDef(_) | StmtKind::FunctionDef(_)
            )
        })
}

/// Returns `true` if a type variable without a default follows a type variable with a default.
///
/// In a PEP 695 type parameter list this is a syntax error:
///
/// ```python
/// type Pair[T = int, S] = tuple[T, S]  # non-default type parameter `S` follows default type parameter
/// ```
fn non_default_follows_default(type_vars: &[TypeVar]) -> bool {
    type_vars
        .iter()
        .skip_while(|tv| tv.default.is_none())
        .any(|tv| tv.default.is_none())
}

/// Deduplicate `vars`, returning `None` if `vars` is empty or any duplicates are found.
/// Also returns `None` if any `TypeVar` has a default value and the target Python version
/// is below 3.13 or preview mode is not enabled. Note that `typing_extensions` backports
/// the default argument, but the rule should be skipped in that case.
fn check_type_vars<'a>(vars: Vec<TypeVar<'a>>, checker: &Checker) -> Option<Vec<TypeVar<'a>>> {
    if vars.is_empty() {
        return None;
    }

    if vars.iter().any(TypeVar::has_unsupported_restriction) {
        return None;
    }

    // If any type variables have defaults, skip the rule unless
    // running with preview mode enabled and targeting Python 3.13+.
    if vars.iter().any(|tv| tv.default.is_some())
        && (checker.target_version() < PythonVersion::PY313
            || !is_type_var_default_enabled(checker.settings()))
    {
        return None;
    }

    if non_default_follows_default(&vars) {
        return None;
    }

    // If any type variables were not unique, just bail out here. this is a runtime error and we
    // can't predict what the user wanted.
    (vars.iter().unique_by(|tvar| tvar.name).count() == vars.len()).then_some(vars)
}

/// Search `class_bases` for a `typing.Generic` base class. Returns the `Generic` expression (if
/// any), along with its index in the class's bases tuple.
pub(crate) fn find_generic<'a>(
    mut class_bases: impl Iterator<Item = Expr<'a>>,
    semantic: &SemanticModel,
) -> Option<ExprSubscript<'a>> {
    class_bases.find_map(|expr| {
        expr.as_subscript_expr().and_then(|sub_expr| {
            semantic
                .match_typing_expr(sub_expr.value(), "Generic")
                .then_some(sub_expr)
        })
    })
}
