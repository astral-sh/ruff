//! Expected types for string completions.
//!
//! An overload that we skip while checking a call can still supply completion
//! candidates. We mark strings in arguments with deferred contexts and infer
//! those contexts when the user requests completion for a marked string.
//! Several contexts can visit the same nested inference region. We reuse its
//! result for the duration of the request.

use std::cell::RefCell;

use ruff_db::files::File;
use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_python_ast::visitor::{Visitor, walk_expr};
use ruff_python_ast::{self as ast, HasNodeIndex};
use ruff_text_size::{Ranged, TextRange};
use rustc_hash::FxHashMap;
use ty_python_core::frozen::FrozenMap;
use ty_python_core::{ExpressionNodeKey, semantic_index};

use super::{InferenceRegion, TypeInferenceBuilder};
use crate::types::{Type, UnionType};
use crate::{Db, ProgramEnvironment};

/// Expected types for string completions are only read for files open in the editor.
pub(super) fn collects_expected_types(db: &dyn Db, file: File) -> bool {
    db.is_open_file(file)
}

/// An entry with value `None` marks a string whose enclosing argument has
/// deferred overload contexts. Store the region once for all marked strings.
#[derive(Debug, Default, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct ExpectedTypes<'db> {
    types: FrozenMap<ExpressionNodeKey, Option<Type<'db>>>,
    region: Option<Box<InferenceRegion<'db>>>,
}

impl<'db> ExpectedTypes<'db> {
    pub(super) fn get(&self, db: &'db dyn Db, expression: ast::ExprRef<'_>) -> Option<Type<'db>> {
        let key = expression.into();
        if let Some(ty) = *self.types.get(&key)? {
            return Some(ty);
        }
        let region = *self.region.as_deref()?;
        if !collects_expected_types(db, region.scope(db).file(db)) {
            return None;
        }
        ExpectedTypeRequest {
            key,
            location: expression.range(),
            regions: RefCell::default(),
        }
        .replay(db, region)
    }
}

#[derive(Default, Debug)]
pub(super) struct ExpectedTypesBuilder<'db> {
    types: FxHashMap<ExpressionNodeKey, Option<Type<'db>>>,
}

impl<'db> ExpectedTypesBuilder<'db> {
    pub(super) fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    pub(super) fn record(&mut self, key: ExpressionNodeKey, ty: Type<'db>) {
        self.insert(key, Some(ty));
    }

    fn insert(&mut self, key: ExpressionNodeKey, ty: Option<Type<'db>>) {
        // A deferred context can contribute more choices even if we already
        // know the expected type from another context. Keep the marker.
        self.types
            .entry(key)
            .and_modify(|current| *current = current.and(ty))
            .or_insert(ty);
    }

    pub(super) fn defer_strings(&mut self, argument: &ast::Expr) {
        struct DeferredStrings<'a, 'db>(&'a mut ExpectedTypesBuilder<'db>);

        impl<'ast> Visitor<'ast> for DeferredStrings<'_, '_> {
            fn visit_expr(&mut self, expr: &'ast ast::Expr) {
                if expr.is_string_literal_expr() {
                    self.0.types.insert(expr.into(), None);
                } else {
                    walk_expr(self, expr);
                }
            }
        }

        DeferredStrings(self).visit_expr(argument);
    }

    pub(super) fn extend(&mut self, other: &Self) {
        #[expect(clippy::iter_over_hash_type, reason = "each expression is independent")]
        for (&key, &ty) in &other.types {
            self.insert(key, ty);
        }
    }

    pub(super) fn union(&mut self, db: &'db dyn Db, env: &ProgramEnvironment<'db>, other: &Self) {
        if other.is_empty() {
            return;
        }
        #[expect(
            clippy::iter_over_hash_type,
            reason = "expected types for distinct expressions are unioned independently"
        )]
        for (&key, &ty) in &other.types {
            self.types
                .entry(key)
                .and_modify(|existing| {
                    *existing = existing
                        .zip(ty)
                        .map(|(existing, ty)| UnionType::from_two_elements(db, env, existing, ty));
                })
                .or_insert(ty);
        }
    }

    pub(super) fn extend_frozen(
        &mut self,
        db: &'db dyn Db,
        request: Option<&ExpectedTypeRequest<'db>>,
        other: &ExpectedTypes<'db>,
    ) {
        if let Some(request) = request {
            if let Some(ty) = other.types.get(&request.key)
                && let Some(ty) = ty.or_else(|| request.replay(db, *other.region.as_deref()?))
            {
                self.record(request.key, ty);
            }
        } else {
            for &(key, ty) in &other.types {
                self.insert(key, ty);
            }
        }
    }

    pub(super) fn finish(self, region: InferenceRegion<'db>) -> ExpectedTypes<'db> {
        ExpectedTypes {
            region: self
                .types
                .values()
                .any(Option::is_none)
                .then(|| Box::new(region)),
            types: self.types.into(),
        }
    }
}

#[derive(Debug)]
pub(super) struct ExpectedTypeRequest<'db> {
    key: ExpressionNodeKey,
    location: TextRange,
    /// Different overload contexts can visit the same nested definition or
    /// standalone expression. Replay each region once for this string.
    regions: RefCell<FxHashMap<InferenceRegion<'db>, Option<Type<'db>>>>,
}

impl<'db> ExpectedTypeRequest<'db> {
    pub(super) fn is_in(&self, argument: &ast::Expr) -> bool {
        argument.range().contains_range(self.location)
    }

    fn replay(&self, db: &'db dyn Db, region: InferenceRegion<'db>) -> Option<Type<'db>> {
        if let Some(&ty) = self.regions.borrow().get(&region) {
            return ty;
        }

        let program_file = region.scope(db).program_file(db);
        let module = parsed_module(db, program_file.python_file(db)).load(db);
        let env = ProgramEnvironment::from_file(program_file);
        let statement = self.enclosing_statement(db, region, &module);
        let expected =
            TypeInferenceBuilder::new(db, &env, region, semantic_index(db, program_file), &module)
                .finish_expected_types(self, statement);
        let ty = expected.types.get(&self.key).copied().flatten();
        self.regions.borrow_mut().insert(region, ty);
        ty
    }

    /// The nearest statement within the scope supplies the string's context.
    /// A string in a lambda or comprehension can have no intervening statement.
    fn enclosing_statement<'ast>(
        &self,
        db: &'db dyn Db,
        region: InferenceRegion<'db>,
        module: &'ast ParsedModuleRef,
    ) -> Option<&'ast ast::Stmt> {
        let InferenceRegion::Scope(scope, _) = region else {
            return None;
        };
        let covering = ast::find_node::covering_node(module.syntax().into(), self.location);
        let scope_node = scope.node(db).node_index();
        let statement = covering
            .ancestors()
            .take_while(|node| Some(node.node_index().load()) != scope_node)
            .find_map(ast::AnyNodeRef::as_stmt_ref)?;
        module
            .get_by_index(statement.node_index().load())
            .try_into()
            .ok()
    }
}
