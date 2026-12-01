use rustc_hash::FxHashSet;

use super::{UnionType, WIDE_UNION};
use crate::types::{NominalInstanceType, Type, TypeContext, TypeMapping};
use crate::{Db, ProgramEnvironment};

/// Check whether specialization must leave every element of a union unchanged.
///
/// For example, in `list[int] | dict[str, list[int] | bytes]`, the list in the
/// dictionary is also an element of the outer union. Check the outer elements
/// once and allow their arguments to refer back to any of those elements. This
/// proves that every path ends at a type unaffected by substitution, because
/// concrete specializations form a DAG and we reject aliases and recursive types.
#[inline(never)] // Keep the membership set off recursive mapping frames.
pub(super) fn preserves_union<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    union: UnionType<'db>,
    mapping: &TypeMapping<'_, 'db>,
    tcx: TypeContext<'db>,
) -> bool {
    if !matches!(
        mapping,
        TypeMapping::ApplySpecialization(_)
            | TypeMapping::ApplySpecializationWithMaterialization { .. }
    ) || tcx.expected_type().is_some()
    {
        return false;
    }

    let elements = union.elements(db);
    let mut members = None;
    for &element in elements {
        if leaf(db, element) {
            continue;
        }
        let Some(instance) = non_tuple_instance(element) else {
            return false;
        };
        let Some(alias) = instance.class(db, env).into_generic_alias() else {
            return false;
        };
        let specialization = alias.specialization(db);
        if specialization.tuple(db).is_some() {
            return false;
        }

        // Inferred variance can read other definitions and participate in cycles.
        // Keep those queries in the ordinary traversal, in their original order.
        if specialization.generic_context(db).has_inferred_variance(db) {
            return false;
        }
        for &argument in specialization.types(db) {
            let nested = match argument {
                Type::Union(union) => union.elements(db),
                _ => std::slice::from_ref(&argument),
            };
            for &ty in nested {
                if leaf(db, ty) {
                    continue;
                }
                // Only a non-tuple instance can pass the outer check. In particular,
                // avoid building the membership set for a type variable.
                if non_tuple_instance(ty).is_none() {
                    return false;
                }
                let contained = if elements.len() < WIDE_UNION {
                    elements.contains(&ty)
                } else {
                    members
                        .get_or_insert_with(|| elements.iter().copied().collect::<FxHashSet<_>>())
                        .contains(&ty)
                };
                if !contained {
                    return false;
                }
            }
        }
    }
    true
}

fn non_tuple_instance(ty: Type<'_>) -> Option<NominalInstanceType<'_>> {
    ty.as_nominal_instance()
        .filter(|instance| !instance.is_exact_tuple())
}

fn leaf<'db>(db: &'db dyn Db, ty: Type<'db>) -> bool {
    match ty {
        Type::NominalInstance(instance) => !instance.is_definition_generic(db),
        Type::TypedDict(dict) => dict
            .defining_class()
            .is_some_and(|class| !class.is_generic()),
        Type::LiteralValue(_) | Type::Dynamic(_) | Type::Never | Type::Divergent(_) => true,
        _ => false,
    }
}
