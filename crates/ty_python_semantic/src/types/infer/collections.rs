//! Identify built-in collections without inferring their elements.

use ruff_db::parsed::parsed_module;
use ruff_python_ast as ast;
use ty_python_core::{Statement, definition::Definition, expression::Expression, semantic_index};

use crate::types::{KnownClass, StaticClassLiteral, Type, signatures::CallableSignature};
use crate::{Db, ProgramEnvironment, SemanticModel};

/// Look up the signatures of `registry[key].method` without inferring the entries.
/// Specializing the receiver can eliminate overloads, so callers can only rely on
/// properties shared by every specialization of every overload.
pub(crate) fn unspecialized_method_signatures<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    callable: Expression<'db>,
) -> Option<&'db CallableSignature<'db>> {
    let scope = callable.scope(db).file_scope_id(db);
    if !scope.is_global() {
        return None;
    }

    let module = parsed_module(db, callable.python_file(db)).load(db);
    let attribute = callable.node_ref(db).node(&module).as_attribute_expr()?;
    let subscript = attribute.value.as_subscript_expr()?;
    let name = subscript.value.as_name_expr()?;
    let index = semantic_index(db, callable.program_file(db));

    // A tracked subscript can have its own binding or narrowing constraint.
    if index.try_expression_use_id(subscript.into()).is_some() {
        return None;
    }
    let definition = index
        .use_def_map(db, scope)
        .bindings_at_use(index.try_expression_use_id(name.into())?)
        .single_unconstrained_binding()?;
    let class = dict_value_class(db, definition)?;
    let receiver = Type::instance(db, env, class.identity_specialization(db));
    let Type::BoundMethod(method) = receiver
        .member(db, env, &attribute.attr)
        .place
        .ignore_possibly_undefined()?
    else {
        return None;
    };
    method.unbound_signatures(db)
}

/// Find the collection class shared by every entry of an unannotated dictionary.
/// Use the same sources of element types as ordinary collection inference. Unpacking
/// and operations like `registry.update(other)` require the full value types.
fn dict_value_class<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<StaticClassLiteral<'db>> {
    let assignment = definition.kind(db).as_unannotated_assignment()?;
    let file = definition.program_file(db);
    let index = semantic_index(db, file);
    let scope = definition.file_scope(db);
    // An imported `Final` can supply the dictionary's type after an invalid
    // reassignment even though the import does not declare the name locally.
    if assignment.unpack().is_some()
        || index
            .place_table(scope)
            .place(definition.place(db))
            .is_declared()
        || index
            .use_def_map(db, scope)
            .declaration_sources_at_binding(definition)
            .is_some_and(|sources| sources.imported_final_candidates().next().is_some())
    {
        return None;
    }

    let module = parsed_module(db, index.python_file).load(db);
    let dict = assignment.value(&module).as_dict_expr()?;
    let model = SemanticModel::new(db, file);
    let has_project_builtins = crate::place::project_builtins_scope(db, file.program(db)).is_some();
    let value_class = |value: &ast::Expr| {
        let Some(call) = value.as_call_expr() else {
            return collection_literal_class(value);
        };
        // A constructor re-exported from `__builtins__.pyi` can depend on this
        // very call being reachable. Let normal inference resolve that cycle.
        if has_project_builtins {
            return None;
        }
        let name = call.func.as_name_expr()?;
        let class = collection_constructor_class(name)?;
        model
            .definitely_has_builtin_binding(&name.id, name.into())
            .then_some(class)
    };

    let initial = dict.items.iter().map(|item| {
        item.key.as_ref()?;
        value_class(&item.value)
    });
    let writes = index
        .constraining_collection_uses(definition)
        .map(|(statement, _)| {
            let Statement::Other(statement) = statement else {
                return None;
            };
            if statement.file_scope(db) != scope {
                return None;
            }
            let assignment = statement.node_ref(db).node(&module).as_assign_stmt()?;
            value_class(&assignment.value)
        });
    let mut classes = initial.chain(writes);
    let class = classes.next().flatten()?;
    if !classes.all(|other| other == Some(class)) {
        return None;
    }

    // Custom stubs can change the behavior of subscripting and method binding.
    let class = class.try_to_class_literal(db, &model.program_environment())?;
    class.file(db).path(db).is_vendored_path().then_some(class)
}

pub(super) fn collection_literal_class(expr: &ast::Expr) -> Option<KnownClass> {
    match expr {
        ast::Expr::Dict(_) => Some(KnownClass::Dict),
        ast::Expr::List(_) => Some(KnownClass::List),
        ast::Expr::Set(_) => Some(KnownClass::Set),
        _ => None,
    }
}

/// Recognize the spelling of a collection constructor. Callers must also check its binding.
pub(super) fn collection_constructor_class(name: &ast::ExprName) -> Option<KnownClass> {
    match name.id.as_str() {
        "dict" => Some(KnownClass::Dict),
        "list" => Some(KnownClass::List),
        "set" => Some(KnownClass::Set),
        _ => None,
    }
}
