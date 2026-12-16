use ruff_db::parsed::ParsedModuleRef;
use ruff_python_ast as ast;
use ty_python_core::Truthiness;
use ty_python_core::definition::DictKeyAssignmentKind;

use crate::types::equality::{ComparisonSoundnessPolicy, equality_truthiness};
use crate::types::infer::infer_definition_types;
use crate::types::{Type, UnionAccumulator, UnionBuilder};
use crate::{Db, ProgramEnvironment};

/// Infer a literal key's value type after subsequent computed keys and unpackings. For example,
/// in `{"a": 1, k: None, **other}`, only writes that can supply `"a"` affect its type.
pub(super) fn dict_key_assignment_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    module: &ParsedModuleRef,
    assignment: &DictKeyAssignmentKind<'db>,
) -> Type<'db> {
    // Reuse the enclosing assignment's inference so each expression keeps its type context.
    let inference = infer_definition_types(db, assignment.assignment());
    let value = inference.expression_type(assignment.value(module));
    let overwrites = assignment.overwrites(db);
    if overwrites.is_empty() {
        return value;
    }

    // Even a very long string inferred as `LiteralString` names an exact TypedDict field.
    let key = match assignment.key(module) {
        ast::Expr::StringLiteral(literal) => Type::string_literal(db, literal.value.to_str()),
        key => inference.expression_type(key),
    };
    let mut values = UnionAccumulator::new(value);
    for &(other_key, value) in overwrites {
        let value = inference.expression_type(value);
        let (present, value) = if let Some(other_key) = other_key {
            // Distinct types can compare equal as dictionary keys, e.g. `False` and `0`.
            let other_key = inference.expression_type(other_key);
            let policy = ComparisonSoundnessPolicy::CONSERVATIVE;
            (equality_truthiness(db, env, key, other_key, policy), value)
        } else {
            unpacked_dict_key(db, env, key, value)
        };
        if present.is_always_true() {
            values = UnionAccumulator::new(value);
        } else if present.may_be_true() {
            values.add(db, env, value);
        }
    }
    values.into_type(db, env)
}

fn unpacked_dict_key<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    key: Type<'db>,
    mapping: Type<'db>,
) -> (Truthiness, Type<'db>) {
    // Keep each union arm's keys paired with its values. A required field replaces the
    // previous value only if every arm supplies it.
    let mapping = mapping.expand_top_level_aliases(db, env);
    let Type::Union(union) = mapping else {
        return unpacked_dict_key_for_arm(db, env, key, mapping);
    };
    let mut present = Truthiness::Uninhabited;
    let values = union.map(db, env, |mapping| {
        let (presence, value) = unpacked_dict_key_for_arm(db, env, key, *mapping);
        present = present.union(presence);
        value
    });
    (present, values)
}

fn unpacked_dict_key_for_arm<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    key: Type<'db>,
    mapping: Type<'db>,
) -> (Truthiness, Type<'db>) {
    if let Type::TypedDict(typed_dict) = mapping {
        let Some(name) = key.as_string_literal() else {
            return (Truthiness::AlwaysFalse, Type::Never);
        };
        let name = name.value(db);
        let present = typed_dict.key_membership_truthiness(db, name);
        if !present.may_be_true() {
            return (present, Type::Never);
        }
        // An undeclared key in an implicitly open TypedDict can have any value.
        let value = typed_dict
            .item(db, name)
            .map_or(Type::object(), |field| field.declared_ty);
        return (present, value);
    }
    if mapping.is_divergent() {
        return (Truthiness::Ambiguous, mapping);
    }
    let Some((keys, value)) = mapping.unpack_keys_and_items(db, env) else {
        return (Truthiness::Ambiguous, Type::unknown());
    };
    // Even a mapping with a single possible key can be empty.
    if equality_truthiness(db, env, key, keys, ComparisonSoundnessPolicy::CONSERVATIVE)
        .may_be_true()
    {
        (Truthiness::Ambiguous, value)
    } else {
        (Truthiness::AlwaysFalse, Type::Never)
    }
}

/// Recover the key and value types of an immediately consumed dictionary literal, without
/// promoting its elements. The dictionary and its elements must already have been inferred:
/// their ordinary types still describe mutable containers, including any nested containers.
///
/// These unions conservatively include overwritten entries. They do not describe the dictionary's
/// length, iteration order, or the relationship between individual keys and values.
pub(super) fn dict_literal_key_value_types<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    dict: &ast::ExprDict,
    mut expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
) -> Option<(Type<'db>, Type<'db>)> {
    fn extend<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        dict: &ast::ExprDict,
        expression_type: &mut impl FnMut(&ast::Expr) -> Type<'db>,
        keys: &mut UnionBuilder<'db>,
        values: &mut UnionBuilder<'db>,
    ) -> Option<()> {
        for item in &dict.items {
            let (key, value) = if let Some(key) = &item.key {
                (expression_type(key), expression_type(&item.value))
            } else if let ast::Expr::Dict(unpacked) = &item.value {
                extend(db, env, unpacked, expression_type, keys, values)?;
                continue;
            } else {
                expression_type(&item.value).unpack_keys_and_items(db, env)?
            };
            keys.add_in_place(key);
            values.add_in_place(value);
        }
        Some(())
    }

    let mut keys = UnionBuilder::new(db, env);
    let mut values = UnionBuilder::new(db, env);
    extend(db, env, dict, &mut expression_type, &mut keys, &mut values)?;
    let keys = keys.build();
    let values = values.build();
    // Keep the ordinary inference fallback for an empty dictionary.
    (!keys.is_never()).then_some((keys, values))
}
