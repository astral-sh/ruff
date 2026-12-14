//! Checks relating to invalid method overrides in subclasses,
//! including (but not limited to) violations of the [Liskov Substitution Principle].
//!
//! [Liskov Substitution Principle]: https://en.wikipedia.org/wiki/Liskov_substitution_principle

mod attributes;

use std::cell::{LazyCell, OnceCell};

use bitflags::bitflags;
use ruff_db::{
    diagnostic::{Annotation, Span},
    files::FileRange,
    parsed::ParsedModuleRef,
};
use ruff_python_ast::{PythonVersion, helpers::is_dunder, name::Name};
use ruff_python_stdlib::identifiers::is_mangled_private;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    Db, FxIndexMap, FxIndexSet, Program, ProgramEnvironment,
    lint::{LintId, LintMetadata},
    place::{DefinedPlace, Place, PlaceAndQualifiers, TypeOrigin},
    types::{
        ClassBase, ClassLiteral, ClassType, IntersectionType, KnownClass, MemberLookupPolicy,
        Parameter, Parameters, Signature, StaticClassLiteral, Type, TypeContext, TypeQualifiers,
        UnionType,
        call::CallArguments,
        class::{CodeGeneratorKind, FieldKind, MethodDecorator},
        constraints::ConstraintSetBuilder,
        context::InferContext,
        diagnostic::{
            INCOMPATIBLE_ATTRIBUTE_OVERRIDE, INCOMPATIBLE_METHOD_OVERRIDE,
            INCOMPATIBLE_MUTABLE_OVERRIDE, INCOMPATIBLE_PROPERTY_OVERRIDE, INVALID_ASSIGNMENT,
            INVALID_DATACLASS_POST_INIT, INVALID_EXPLICIT_OVERRIDE, INVALID_NAMED_TUPLE,
            INVALID_NAMED_TUPLE_OVERRIDE, LOST_KEYWORD_FOR_REGULAR_PARAMETER,
            MISSING_OVERRIDE_DECORATOR, OVERRIDE_OF_FINAL_METHOD, OVERRIDE_OF_FINAL_VARIABLE,
            UNSAFE_TUPLE_SUBCLASS, report_incompatible_base_method,
            report_incompatible_method_override, report_overridden_final_method,
            report_overridden_final_variable, report_unsafe_tuple_subclass,
        },
        enums::{EnumMetadata, enum_metadata, is_enum_class_by_inheritance},
        function::{FunctionDecorators, FunctionType, KnownFunction, OverloadLiteral},
        list_members::{
            Member, MemberWithDefinition, all_end_of_scope_members, extract_underlying_functions,
        },
        signatures::CallableSignature,
        tuple::{Tuple, TupleLength, TupleSpec},
    },
};
use ty_python_core::{
    Truthiness, attribute_scopes,
    definition::{Definition, DefinitionKind},
    place::{PlaceTable, ScopedPlaceId},
    place_table,
    scope::ScopeId,
    semantic_index,
    symbol::ScopedSymbolId,
    use_def_map,
};

/// Prohibited `NamedTuple` attributes that cannot be overwritten.
/// See <https://github.com/python/cpython/blob/main/Lib/typing.py> for the list.
const PROHIBITED_NAMEDTUPLE_ATTRS: &[&str] = &[
    "__new__",
    "__init__",
    "__slots__",
    "__getnewargs__",
    "_fields",
    "_field_defaults",
    "_field_types",
    "_make",
    "_replace",
    "_asdict",
    "_source",
];

// TODO: Support dynamic class literals. If we allow dynamic classes to define attributes in their
// namespace dictionary, we should also check whether those attributes are valid overrides of
// attributes in their superclasses.
pub(super) fn check_class<'db>(
    context: &InferContext<'db, '_>,
    class: StaticClassLiteral<'db>,
    inconsistent_generic_bases: bool,
) {
    let db = context.db();
    let configuration = OverrideRulesConfig::from(context);
    if configuration.no_rules_enabled() {
        return;
    }

    let scope = class.body_scope(db);
    let own_class_members: FxHashSet<_> = all_end_of_scope_members(db, scope).collect();
    let class_specialized = class.identity_specialization(db);
    if configuration.check_liskov_violations() && !inconsistent_generic_bases {
        check_inherited_conflicts(
            context,
            class,
            class_specialized,
            &own_class_members,
            configuration,
        );
    }
    let mut bases: Vec<_> = class_specialized.iter_mro(db).skip(1).collect();
    if configuration.check_liskov_violations() {
        let generic_bases: FxHashMap<_, _> = bases
            .iter()
            .filter_map(|base| base.into_class()?.into_generic_alias())
            .map(|base| (base.origin(db), base))
            .collect();
        if !generic_bases.is_empty() {
            // Overrides must respect every inherited specialization. Keep the MRO's bases first
            // so the selected inherited method is unchanged.
            let env = &context.program_environment();
            bases.extend(
                class_specialized
                    .iter_explicit_ancestors(db, env)
                    .filter_map(ClassType::into_generic_alias)
                    .filter(|ancestor| {
                        generic_bases
                            .get(&ancestor.origin(db))
                            .is_some_and(|base| base != ancestor)
                    })
                    .map(|ancestor| ClassBase::Class(ClassType::Generic(ancestor))),
            );
        }
    }

    if configuration.check_attribute_type_violations() {
        attributes::check_instance_overrides(context, class_specialized, &bases);
    }

    if own_class_members.is_empty() {
        return;
    }
    // Most classes have no NamedTuple bases. Classify the bases once instead of traversing
    // the entire MRO again for every member of the class.
    let named_tuple_bases = if configuration.check_invalid_named_tuple_field_overrides() {
        class
            .iter_mro(db, None)
            .skip(1)
            .filter_map(ClassBase::into_class)
            .filter(|base| CodeGeneratorKind::NamedTuple.matches(db, base.class_literal(db)))
            .collect()
    } else {
        Vec::new()
    };
    let tuple_superclass = if configuration.check_unsafe_tuple_subclass() {
        bases
            .iter()
            .filter_map(|base| base.into_class())
            .find(|base| base.is_known(db, KnownClass::Tuple))
            .map(|base| {
                match base
                    .into_generic_alias()
                    .and_then(|alias| alias.specialization(db).tuple(db))
                {
                    Some(spec) => TupleSuperclass::Specialized(spec),
                    None => TupleSuperclass::Unspecialized,
                }
            })
    } else {
        None
    };
    let override_class = OverrideClass {
        class: class_specialized,
        scope,
        kind: CodeGeneratorKind::from_class(db, class.into()),
        enum_info: enum_metadata(db, class.into()),
        receiver_written_names: class.implicit_attribute_definition_names(db),
        bases: bases.into_iter().map(OverrideBase::new).collect(),
        named_tuple_bases,
        tuple_superclass,
    };

    #[expect(
        clippy::iter_over_hash_type,
        reason = "each class member is checked independently"
    )]
    for member in own_class_members {
        check_class_declaration(context, configuration, &override_class, &member);
    }
}

/// Discover inherited members and select their owners for both kinds of override check.
///
/// Source declarations, receiver assignments, and slots supply the names to check. Generated
/// members can shadow those declarations, so select the owner through member lookup rather
/// than assuming it is the class where the name was found. Explicit overrides are checked
/// separately, and a dynamic base prevents selecting a member from later in the MRO.
fn check_inherited_conflicts<'db>(
    context: &InferContext<'db, '_>,
    class: StaticClassLiteral<'db>,
    class_type: ClassType<'db>,
    own_members: &FxHashSet<MemberWithDefinition<'db>>,
    configuration: OverrideRulesConfig,
) {
    let Some((mro, first_dynamic_base)) = inherited_conflict_mro(context, class, class_type) else {
        return;
    };
    let db = context.db();
    let env = &context.program_environment();
    let mut seen: FxHashSet<Name> = own_members
        .iter()
        .map(|member| member.member.name.clone())
        .collect();
    seen.extend(class.slot_names(db).unwrap_or_default().iter().cloned());
    seen.extend(
        declared_instance_attribute_names(db, class.body_scope(db))
            .iter()
            .filter(|name| {
                matches!(class_type.own_instance_member(db, env, name).inner.place,
                    Place::Defined(place) if place.origin == TypeOrigin::Declared)
            })
            .cloned(),
    );
    // Only MRO entries select the member. Other paths to a generic base can supply additional
    // contracts, so keep their specializations after the MRO in the order they were declared.
    let mro_len = mro.len();
    let contracts = if configuration.check_attribute_type_violations() {
        mro.into_iter()
            .chain(class_type.iter_explicit_ancestors(db, env).skip(1))
            .collect::<FxIndexSet<_>>()
            .into_iter()
            .collect()
    } else {
        mro
    };

    for (index, candidate_owner) in contracts[..mro_len].iter().copied().enumerate() {
        if first_dynamic_base.is_some_and(|position| index >= position) {
            break;
        }
        let Some(literal) = candidate_owner.static_class_literal(db) else {
            continue;
        };
        // TODO: Include synthesized methods when checking inherited conflicts. For example,
        // `Ordered.__gt__` is synthesized here and is incompatible with `AcceptsObject.__gt__`:
        //
        // ```python
        // from functools import total_ordering
        //
        // @total_ordering
        // class Ordered:
        //     def __lt__(self, other: Ordered) -> bool: ...
        //
        // class AcceptsObject:
        //     def __gt__(self, other: object) -> bool: ...
        //
        // class Conflict(Ordered, AcceptsObject): ...
        // ```
        let candidates = inherited_member_candidates(db, literal);
        // An empty base, or one whose names were all overridden, needs no pairwise lookups.
        let mut owners_by_name = LazyCell::new(|| {
            let mut owners: FxHashMap<&Name, smallvec::SmallVec<[usize; 4]>> = FxHashMap::default();
            for (other_index, &other) in contracts.iter().enumerate() {
                if index == other_index {
                    continue;
                }
                let mut add = |name| owners.entry(name).or_default().push(other_index);
                // Bound the number of cached pairs per base by the number of names it contributes.
                // Otherwise a wide hierarchy of single-member mixins can cache mostly empty lists.
                if candidates.len() >= contracts.len() - 1 {
                    shared_inherited_names(db, env.program(db), literal, other)
                        .iter()
                        .for_each(add);
                } else {
                    visit_shared_inherited_names(db, env, candidates, other, &mut add);
                }
            }
            owners
        });
        for (name, &definition) in candidates {
            if is_mangled_private(name) || name == "__hash__" || !seen.insert(name.clone()) {
                continue;
            }
            let Some(owners) = owners_by_name.get_mut(name) else {
                // A conflict requires two bases to supply this name.
                continue;
            };
            if class
                .own_synthesized_member(db, env, None, None, name)
                .is_some()
            {
                continue;
            }
            // Names listed on an earlier base are already in `seen`. Any earlier owner in this
            // list was found by member lookup, including synthesized members without a declaration.
            let position = owners.partition_point(|&other| other < index);
            owners.insert(position, index);
            let (&owner_index, later_owners) =
                owners.split_first().expect("the candidate was inserted");
            let owner = contracts[owner_index];

            // Only a source definition on the selected owner goes to the method checker.
            // A generated member on an earlier base must not expose an older method.
            if configuration.check_method_liskov_violations()
                && owner_index == index
                && let Some(definition) = definition
            {
                check_inherited_method_conflict(
                    context,
                    class,
                    class_type,
                    owner,
                    later_owners
                        .iter()
                        .copied()
                        .take_while(|&i| i < mro_len)
                        .map(|i| contracts[i]),
                    name,
                    definition,
                );
            }
            if configuration.check_attribute_type_violations() {
                attributes::check_inherited_conflict(
                    context,
                    class,
                    class_type,
                    owner,
                    later_owners.iter().map(|&i| contracts[i]),
                    name,
                );
            }
        }
    }
}

/// Collect receiver annotations without inferring the methods that contain them. A method
/// can read many attributes without declaring any; scan each scope once for declarations.
/// The callers still check the resolved member's origin, since an annotation may be inactive.
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn declared_instance_attribute_names<'db>(
    db: &'db dyn Db,
    class_scope: ScopeId<'db>,
) -> Box<[Name]> {
    let index = semantic_index(db, class_scope.program_file(db));
    let mut names = Vec::new();
    for scope in attribute_scopes(db, class_scope) {
        let mut attributes = index
            .place_table(scope)
            .declared_instance_attributes()
            .peekable();
        // Avoid building a stub method's use-def map when it declares no attributes.
        if attributes.peek().is_none() {
            continue;
        }
        let map = index.use_def_map(db, scope);
        for (member, name) in attributes {
            if map
                .reachable_member_declarations(member)
                .any(|declaration| declaration.declaration.definition().is_some())
            {
                names.push(Name::new(name));
            }
        }
    }
    names.sort_unstable();
    names.dedup();
    names.into_boxed_slice()
}

/// Check a source-defined method against the later declarations in the resolved MRO.
///
/// Both signatures are bound to the subclass receiver. Conflicts already present in the
/// selected owner's own hierarchy are suppressed.
///
/// ```python
/// class ReturnsStr:
///     def method(self) -> str: ...
///
/// class ReturnsInt:
///     def method(self) -> int: ...
///
/// class Combined(ReturnsStr, ReturnsInt): ...  # Error
/// ```
fn check_inherited_method_conflict<'db>(
    context: &InferContext<'db, '_>,
    class: StaticClassLiteral<'db>,
    class_type: ClassType<'db>,
    owner: ClassType<'db>,
    contracts: impl Iterator<Item = ClassType<'db>>,
    name: &Name,
    definition: Definition<'db>,
) {
    let mut contracts = contracts.peekable();
    if is_constructor_like_method(name) || contracts.peek().is_none() {
        return;
    }
    let db = context.db();
    let env = &context.program_environment();
    let receiver = Type::instance(db, env, class_type);
    let selected = LazyCell::new(|| source_method_contract(db, env, owner, receiver, name));
    let mut keyword_conflict = None;
    for contract_owner in contracts {
        let Some((contract_decorator, contract_ty)) =
            source_method_contract(db, env, contract_owner, receiver, name)
        else {
            continue;
        };
        let Some((selected_decorator, selected_ty)) = *selected else {
            return;
        };
        let Some((selected_ty, contract_ty)) =
            method_override_types(db, env, selected_ty, contract_ty)
        else {
            continue;
        };
        if selected_decorator == contract_decorator
            && selected_ty.is_assignable_to(db, env, contract_ty)
        {
            continue;
        }

        // `EnumType` can replace mixin dunders while constructing the enum, so the
        // inherited definitions do not necessarily describe the resulting method. For
        // example, the inherited check would otherwise compare the incompatible
        // `int.__format__` and `Enum.__format__` definitions here:
        //
        // ```python
        // from enum import Enum
        //
        // # int.__format__(self, format_spec: str, /) -> str
        // # Enum.__format__(self, format_spec: str) -> str
        // class Status(int, Enum):
        //     READY = 1
        // ```
        //
        // Keep this check specific to the enum definition so conflicts between two
        // ordinary mixins are still reported.
        if enum_class_creation_manages_conflict(db, class, name, owner, contract_owner) {
            continue;
        }

        // Do not re-emit an incompatibility that already exists in the parent's own MRO.
        // This matters for intentionally suppressed typeshed overrides such as
        // `str.__contains__` versus `Sequence.__contains__`, while still allowing a
        // receiver-sensitive incompatibility that appears only when rebound to `class`.
        // Resolve the ancestor in the parent's own MRO so that its generic specialization
        // matches the one used by the normal Liskov check on the parent.
        if let Some(parent_contract_owner) = owner
            .iter_mro(db)
            .skip(1)
            .filter_map(ClassBase::into_class)
            .find(|ancestor| ancestor.class_literal(db) == contract_owner.class_literal(db))
        {
            let parent_receiver = Type::instance(db, env, owner);
            let Some((parent_decorator, parent_ty)) =
                source_method_contract(db, env, owner, parent_receiver, name)
            else {
                continue;
            };
            let Some((ancestor_decorator, ancestor_ty)) =
                source_method_contract(db, env, parent_contract_owner, parent_receiver, name)
            else {
                continue;
            };
            if parent_decorator != ancestor_decorator
                || !is_assignable_method_override(db, env, parent_ty, ancestor_ty)
            {
                continue;
            }
        }

        let Some(contract_literal) = contract_owner.static_class_literal(db) else {
            continue;
        };
        let contract_scope = contract_literal.body_scope(db);
        let Some(contract_symbol) = place_table(db, contract_scope).symbol_id(name) else {
            continue;
        };
        let Some(contract_definition) = symbol_definition(db, contract_scope, contract_symbol)
        else {
            continue;
        };
        let violation = if selected_decorator == contract_decorator {
            MethodOverrideViolation::classify(db, env, selected_ty, contract_ty)
        } else {
            MethodOverrideViolation::General
        };
        if !context.is_lint_enabled(violation.rule()) {
            continue;
        }
        let report = move || {
            report_incompatible_base_method(
                context,
                violation,
                class,
                name,
                (owner, definition, selected_decorator),
                (contract_owner, contract_definition, contract_decorator),
                || selected_ty.assignability_error_context(db, env, contract_ty),
            );
        };
        if violation == MethodOverrideViolation::DroppedKeywordParameter {
            keyword_conflict.get_or_insert(report);
            continue;
        }
        report();
        return;
    }
    if let Some(report) = keyword_conflict {
        report();
    }
}

/// Resolve the static MRO entries for a supported multiple-inheritance join.
///
/// Return `None` for fewer than two known direct bases, invalid or incompatible bases,
/// or unsupported MRO entries. The returned list excludes the class itself and `object`.
/// The optional index identifies where the first dynamic base interrupts known lookup:
/// entries at and beyond it still constrain overrides, but cannot supply the selected member.
fn inherited_conflict_mro<'db>(
    context: &InferContext<'db, '_>,
    class: StaticClassLiteral<'db>,
    class_specialized: ClassType<'db>,
) -> Option<(Vec<ClassType<'db>>, Option<usize>)> {
    let db = context.db();
    let env = &context.program_environment();
    let explicit_bases = class.explicit_bases(db);
    if explicit_bases.len() < 2 {
        return None;
    }
    let mut direct_bases = Vec::new();
    for base in explicit_bases {
        match ClassBase::try_from_explicit_base(db, env, *base, Some(class.into())) {
            Some(ClassBase::Class(base)) if base.static_class_literal(db).is_some() => {
                direct_bases.push(base);
            }
            Some(
                ClassBase::Generic
                | ClassBase::Protocol
                | ClassBase::Any
                | ClassBase::Dynamic(_)
                | ClassBase::Divergent(_),
            ) => {}
            _ => return None,
        }
    }
    if direct_bases.len() < 2 || class.try_mro_ancestors(db, None).is_err() {
        return None;
    }

    let constraints = ConstraintSetBuilder::new();
    if direct_bases.iter().enumerate().any(|(index, left)| {
        direct_bases[index + 1..]
            .iter()
            .any(|right| !left.could_coexist_in_mro_with(db, env, *right, &constraints))
    }) {
        return None;
    }

    let mut mro = Vec::new();
    let mut first_dynamic_base = None;
    for base in class_specialized.iter_mro(db).skip(1) {
        match base {
            ClassBase::Class(base) if base.is_object(db) => break,
            ClassBase::Class(base) if base.static_class_literal(db).is_some() => mro.push(base),
            ClassBase::Protocol | ClassBase::Generic => {}
            ClassBase::Any | ClassBase::Dynamic(_) | ClassBase::Divergent(_) => {
                first_dynamic_base.get_or_insert(mro.len());
            }
            ClassBase::TypedDict(_) | ClassBase::Class(_) => return None,
        }
    }
    Some((mro, first_dynamic_base))
}

/// Source declarations, receiver attributes, and slots in their lookup order. Only a source
/// declaration can supply the definition for an inherited method diagnostic.
#[salsa::tracked(returns(ref), cycle_initial=|_, _, _, _| FxIndexMap::default(), heap_size=ruff_memory_usage::heap_size)]
fn inherited_member_candidates<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> FxIndexMap<Name, Option<Definition<'db>>> {
    let mut names = FxIndexMap::default();
    for member in all_end_of_scope_members(db, class.body_scope(db)) {
        names
            .entry(member.member.name)
            .or_insert(Some(member.first_reachable_definition));
    }
    for name in ClassType::NonGeneric(class.into())
        .own_instance_attribute_names(db)
        .iter()
        .chain(class.slot_names(db).unwrap_or_default())
    {
        names.entry(name.clone()).or_insert(None);
    }
    names
}

/// Names listed by one base that could participate in an override check with another.
///
/// A declaration, receiver use, or slot on both bases is enough to retain a name; the normal
/// check resolves its type for the subclass. When only one base lists the name, use member
/// lookup on the other because synthesis can introduce an override target or shadow a method.
#[salsa::tracked(returns(deref), cycle_initial=|_, _, _, _, _, _| Box::default(), heap_size=ruff_memory_usage::heap_size)]
fn shared_inherited_names<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
    source: StaticClassLiteral<'db>,
    other: ClassType<'db>,
) -> Box<[Name]> {
    let mut names = Vec::new();
    visit_shared_inherited_names(
        db,
        &ProgramEnvironment::from_program(program),
        inherited_member_candidates(db, source),
        other,
        |name| names.push(name.clone()),
    );
    names.into_boxed_slice()
}

/// Collect the same candidate names for cached and uncached base pairs.
fn visit_shared_inherited_names<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    candidates: &'db FxIndexMap<Name, Option<Definition<'db>>>,
    other: ClassType<'db>,
    visit: impl FnMut(&'db Name),
) {
    let Some((literal, specialization)) = other.static_class_literal_and_specialization(db) else {
        // All the MRO entries are static. Extra specializations only supply attribute contracts,
        // which require a static class literal.
        return;
    };
    let listed = inherited_member_candidates(db, literal);
    let code_generator = LazyCell::new(|| CodeGeneratorKind::from_class(db, literal.into()));
    let table = place_table(db, literal.body_scope(db));
    let specialization = specialization.map(|s| s.tuple_runtime_element_specialization(db));
    candidates
        .keys()
        .filter(|name| !is_mangled_private(name) && *name != "__hash__")
        .filter(|name| {
            if listed.contains_key(*name) {
                return true;
            }
            // Checking for a shared name doesn't require building a constructor signature.
            if *name == "__init__"
                && table.symbol_id(name).is_none()
                && code_generator.is_some_and(|kind| {
                    kind.synthesizes_constructor_signature_from_fields(db, literal)
                })
            {
                return true;
            }
            // The inventory includes every slot and receiver attribute. If the class body
            // has no symbol either, a non-dunder can only come from member synthesis.
            if !is_dunder(name) && table.symbol_id(name).is_none() {
                return literal
                    .own_generated_member(db, env, specialization, None, name, || *code_generator)
                    .is_some();
            }
            !other.own_class_member(db, env, None, name).is_undefined()
                || !other.own_instance_member(db, env, name).is_undefined()
        })
        .for_each(visit);
}

/// Returns a source-defined method bound to the class whose MRO is being checked.
fn source_method_contract<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    owner: ClassType<'db>,
    receiver: Type<'db>,
    name: &Name,
) -> Option<(MethodDecorator, Type<'db>)> {
    let Type::FunctionLiteral(function) = owner
        .own_class_member(db, env, None, name)
        .inner
        .place
        .raw_type()?
    else {
        return None;
    };
    let ty = Type::FunctionLiteral(function)
        .try_call_dunder_get(db, env, Some(receiver), receiver.to_meta_type(db, env))
        .unwrap_or_else(|error| Some(error.fallback()))?
        .return_type;
    Some((MethodDecorator::try_from_fn_type(db, function)?, ty))
}

/// Returns `true` when this source-level conflict involves a method replaced by `EnumType` during
/// class creation.
///
/// Restricting this to a known enum implementation still allows two ordinary mixins to contribute
/// conflicting contracts for the same method name.
fn enum_class_creation_manages_conflict<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
    name: &Name,
    selected_owner: ClassType<'db>,
    contract_owner: ClassType<'db>,
) -> bool {
    let env = ProgramEnvironment::from_scope(class.body_scope(db));
    if !is_enum_class_by_inheritance(db, &env, class) {
        return false;
    }

    if matches!(
        name.as_str(),
        "__repr__" | "__str__" | "__format__" | "__reduce_ex__"
    ) {
        return selected_owner.is_known(db, KnownClass::Enum)
            || contract_owner.is_known(db, KnownClass::Enum);
    }

    env.python_version(db) >= PythonVersion::PY311
        && Type::ClassLiteral(class.into()).is_subtype_of(
            db,
            &env,
            KnownClass::Flag.to_subclass_of(db, &env),
        )
        && matches!(
            name.as_str(),
            "__or__" | "__and__" | "__xor__" | "__ror__" | "__rand__" | "__rxor__" | "__invert__"
        )
        && (selected_owner.is_known(db, KnownClass::Flag)
            || contract_owner.is_known(db, KnownClass::Flag))
}

/// Returns the first inherited `NamedTuple` field in the MRO for `field_name`.
fn conflicting_named_tuple_field<'db>(
    db: &'db dyn Db,
    named_tuple_bases: &[ClassType<'db>],
    field_name: &Name,
) -> Option<(ClassType<'db>, Option<Definition<'db>>)> {
    for &superclass in named_tuple_bases {
        let (superclass_literal, superclass_specialization) =
            superclass.class_literal_and_specialization(db);

        match superclass_literal {
            ClassLiteral::Static(superclass_literal) => {
                if let Some(field) = superclass_literal
                    .own_fields(db, superclass_specialization, CodeGeneratorKind::NamedTuple)
                    .get(field_name)
                {
                    return Some((superclass, field.first_declaration));
                }
            }
            ClassLiteral::DynamicNamedTuple(namedtuple) => {
                if namedtuple.field(db, field_name).is_some() {
                    return Some((superclass, namedtuple.definition(db)));
                }
            }
            ClassLiteral::Dynamic(_)
            | ClassLiteral::DynamicTypedDict(_)
            | ClassLiteral::DynamicEnum(_) => {}
        }
    }

    None
}

#[derive(Clone, Copy)]
enum TupleSuperclass<'db> {
    Unspecialized,
    Specialized(&'db TupleSpec<'db>),
}

impl<'db> TupleSuperclass<'db> {
    const fn spec(self) -> Option<&'db TupleSpec<'db>> {
        match self {
            Self::Unspecialized => None,
            Self::Specialized(spec) => Some(spec),
        }
    }
}

struct OverrideClass<'db> {
    class: ClassType<'db>,
    scope: ScopeId<'db>,
    kind: Option<CodeGeneratorKind<'db>>,
    enum_info: Option<&'db EnumMetadata<'db>>,
    receiver_written_names: &'db [Name],
    bases: Vec<OverrideBase<'db>>,
    named_tuple_bases: Vec<ClassType<'db>>,
    tuple_superclass: Option<TupleSuperclass<'db>>,
}

/// One base in the search for overridden members.
///
/// All declarations in a subclass share these entries for the duration of the class check.
/// We visit bases in MRO order, then check any additional specializations of a generic
/// base in separate entries so they don't change which method the subclass inherits.
struct OverrideBase<'db> {
    base: ClassBase<'db>,
    sources: OnceCell<OverrideSources<'db>>,
}

impl<'db> OverrideBase<'db> {
    fn new(base: ClassBase<'db>) -> Self {
        Self {
            base,
            sources: OnceCell::new(),
        }
    }
}

/// Cached lookup data for a statically defined base.
///
/// We start with the class body's symbol table. If the name is absent, we may need the
/// generator kind to find a synthesized member, such as a dataclass's `__init__`. Only if
/// that lookup fails do we consult the names assigned on the receiver (e.g., `self.x = 1`).
struct OverrideSources<'db> {
    scope: ScopeId<'db>,
    table: &'db PlaceTable,
    receiver_names: OnceCell<&'db [Name]>,
    generator: OnceCell<Option<CodeGeneratorKind<'db>>>,
}

/// A member defined on the base itself. Synthesized members and receiver
/// assignments can be override targets even when they have no class-body symbol.
struct OverrideTarget<'db> {
    symbol: Option<(ScopeId<'db>, ScopedSymbolId)>,
    method_kind: MethodKind<'db>,
}

impl<'db> OverrideTarget<'db> {
    /// Resolve the class-body definition only when a diagnostic needs its location.
    fn definition(&self, db: &'db dyn Db) -> Option<Definition<'db>> {
        self.symbol
            .and_then(|(scope, id)| symbol_definition(db, scope, id))
    }
}

/// Find an override target on this base before binding the member to the receiver.
/// Reuse the base's lookup data across declarations in the subclass.
fn find_override_target<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    superclass: ClassType<'db>,
    sources: &OnceCell<OverrideSources<'db>>,
    name: &Name,
) -> Option<OverrideTarget<'db>> {
    let (literal, specialization) = superclass.class_literal_and_specialization(db);
    let literal = match literal {
        ClassLiteral::Static(literal) => literal,
        // Functional named tuples have synthesized members but no class body.
        ClassLiteral::DynamicNamedTuple(_) => {
            if superclass
                .own_class_member(db, env, None, name)
                .is_undefined()
            {
                return None;
            }
            return Some(OverrideTarget {
                symbol: None,
                method_kind: MethodKind::Synthesized(CodeGeneratorKind::NamedTuple),
            });
        }
        ClassLiteral::Dynamic(_)
        | ClassLiteral::DynamicTypedDict(_)
        | ClassLiteral::DynamicEnum(_) => {
            return None;
        }
    };

    let sources = sources.get_or_init(|| {
        let scope = literal.body_scope(db);
        OverrideSources {
            scope,
            table: place_table(db, scope),
            receiver_names: OnceCell::new(),
            generator: OnceCell::new(),
        }
    });

    if let Some(id) = sources.table.symbol_id(name) {
        let symbol = sources.table.symbol(id);
        if !(symbol.is_bound() || symbol.is_declared()) {
            return None;
        }
        return Some(OverrideTarget {
            symbol: Some((sources.scope, id)),
            method_kind: MethodKind::NotSynthesized,
        });
    }

    let generator = || {
        *sources
            .generator
            .get_or_init(|| CodeGeneratorKind::from_class(db, literal.into()))
    };
    if literal
        .own_synthesized_member_with_generator(db, env, specialization, None, name, generator)
        .is_none()
    {
        // A method can declare an instance attribute without adding its name
        // to the class-body symbol table:
        //
        // ```python
        // class Base:
        //     def __init__(self):
        //         self.value: int = 0
        //
        // class Child(Base):
        //     value: str  # Incompatible with Base.value.
        // ```
        //
        // Check the name before looking up its type.
        let names = sources
            .receiver_names
            .get_or_init(|| literal.implicit_attribute_definition_names(db));
        if names.binary_search(name).is_err()
            || superclass.own_instance_member(db, env, name).is_undefined()
        {
            return None;
        }
    }

    Some(OverrideTarget {
        symbol: None,
        method_kind: generator().map_or_default(MethodKind::Synthesized),
    })
}

fn check_class_declaration<'db>(
    context: &InferContext<'db, '_>,
    configuration: OverrideRulesConfig,
    override_class: &OverrideClass<'db>,
    member: &MemberWithDefinition<'db>,
) {
    let db = context.db();
    let env = &context.program_environment();
    let class = override_class.class;
    let class_scope = override_class.scope;
    let class_kind = override_class.kind;
    let bases = &override_class.bases;

    let MemberWithDefinition {
        member,
        first_reachable_definition,
    } = member;

    // Most declarations introduce a new member. Binding it to the subclass is only needed
    // when an override or one of the class-specific rules below can use it.
    let subclass_instance_member =
        LazyCell::new(|| lookup_override_member(db, env, class, &member.name));

    // A write such as `self.values += (item,)` also reads the member. Start inference from
    // the member lookup, as before, so the write sees the same type during cycle recovery.
    if override_class
        .receiver_written_names
        .binary_search(&member.name)
        .is_ok()
        && subclass_instance_member.place.is_undefined()
    {
        return;
    }

    // Hashability may change in either direction across subclasses. Only the hash protocol's
    // signature constrains each definition; finality and override decorators are checked below.
    if member.name == "__hash__"
        && context.is_lint_enabled(&INCOMPATIBLE_METHOD_OVERRIDE)
        && let Some(type_on_subclass_instance) =
            subclass_instance_member.place.ignore_possibly_undefined()
        && let Some(object_hash) = Type::object()
            .member(db, env, "__hash__")
            .place
            .ignore_possibly_undefined()
        && let Some(object_hash) = object_hash.try_upcast_to_callable(db, env)
    {
        let expected = UnionType::from_elements(
            db,
            env,
            [
                object_hash
                    .map(|callable| callable.into_regular(db))
                    .to_type(db, env),
                Type::none(db, env),
            ],
        );
        if !type_on_subclass_instance.is_assignable_to(db, env, expected)
            && let Some(builder) = context.report_lint(
                &INCOMPATIBLE_METHOD_OVERRIDE,
                first_reachable_definition.focus_range(db, context.module()),
            )
        {
            let mut diagnostic = builder.into_diagnostic("Invalid `__hash__` definition");
            diagnostic.set_primary_annotation_message(format_args!(
                "Expected `{}`",
                expected.display(db, env),
            ));
            type_on_subclass_instance
                .assignability_error_context(db, env, expected)
                .attach_to(db, env, &mut diagnostic);
        }
    }

    // Check for prohibited `NamedTuple` attribute overrides.
    //
    // `NamedTuple` classes have certain synthesized attributes (like `_asdict`, `_make`, etc.)
    // that cannot be overwritten. Attempting to assign to these attributes (without type
    // annotations) or define methods with these names will raise an `AttributeError` at runtime.
    match class_kind {
        Some(CodeGeneratorKind::NamedTuple) => {
            if configuration.check_invalid_named_tuple_definitions()
                && PROHIBITED_NAMEDTUPLE_ATTRS.contains(&member.name.as_str())
                && !subclass_instance_member.place.is_undefined()
                && let Some(symbol_id) = place_table(db, class_scope).symbol_id(&member.name)
                && let Some(bad_definition) = use_def_map(db, class_scope)
                    .reachable_bindings(ScopedPlaceId::Symbol(symbol_id))
                    .filter_map(|binding| binding.binding.definition())
                    .find(|def| !matches!(def.kind(db), DefinitionKind::AnnotatedAssignment(_)))
                && let Some(builder) = context.report_lint(
                    &INVALID_NAMED_TUPLE,
                    bad_definition.focus_range(db, context.module()),
                )
            {
                let mut diagnostic = builder.into_diagnostic(format_args!(
                    "Cannot overwrite NamedTuple attribute `{}`",
                    member.name
                ));
                diagnostic.info("This will cause the class creation to fail at runtime");
            }
        }
        Some(policy @ CodeGeneratorKind::DataclassLike(_)) => {
            if member.name == "__post_init__" && !subclass_instance_member.place.is_undefined() {
                check_post_init_signature(
                    context,
                    configuration,
                    class,
                    member,
                    *first_reachable_definition,
                    policy,
                );
            }
        }
        Some(CodeGeneratorKind::Pydantic(_) | CodeGeneratorKind::TypedDict) | None => {}
    }

    if let Some((superclass, overridden_field_declaration)) =
        conflicting_named_tuple_field(db, &override_class.named_tuple_bases, &member.name)
        && !subclass_instance_member.place.is_undefined()
        && let Some(builder) = context.report_lint(
            &INVALID_NAMED_TUPLE_OVERRIDE,
            first_reachable_definition.focus_range(db, context.module()),
        )
    {
        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Cannot override NamedTuple field `{}` inherited from `{}`",
            member.name,
            superclass.name(db)
        ));
        diagnostic
            .info("Subclass members are not allowed to reuse inherited NamedTuple field names");
        if let Some(first_declaration) = overridden_field_declaration
            && first_declaration.file(db) == context.file()
        {
            diagnostic.annotate(
                Annotation::secondary(
                    context.span(first_declaration.kind(db).full_range(context.module())),
                )
                .message(format_args!(
                    "Inherited NamedTuple field `{}` declared here",
                    member.name
                )),
            );
        }
    }

    // Check for invalid Enum member values.
    if let Some(enum_info) = override_class.enum_info {
        if member.name != "_value_"
            && matches!(
                first_reachable_definition.kind(db),
                DefinitionKind::Assignment(_) | DefinitionKind::AnnotatedAssignment(_)
            )
        {
            // Use the value type from `EnumMetadata` rather than `member.ty`, because
            // for annotated assignments like `X: Final = "value"`, the member may come
            // from the declaration chain (where `ty` is the declared type, e.g. `Unknown`)
            // rather than the binding chain (where `ty` is the actual value type).
            let Some(&member_value_type) = enum_info.members.get(&member.name) else {
                return;
            };

            // TODO ideally this would be a syntactic check that only matches on literal `...`
            // in the source, rather than matching on the type. But this would require storing
            // additional information in `EnumMetadata`.
            let is_ellipsis = matches!(
                member_value_type,
                Type::NominalInstance(nominal_instance)
                    if nominal_instance.has_known_class(db, KnownClass::EllipsisType)
            );
            // `auto()` values are computed at runtime by the enum metaclass,
            // so we can't validate them against _value_ or __init__ at the type level.
            let is_auto = enum_info.auto_members.contains(&member.name);
            let skip_type_check = (context.in_stub() && is_ellipsis)
                || is_auto
                || enum_info.value_construction.metaclass_may_transform_values;

            if !skip_type_check {
                // Plain enums have neither a constructor nor a value annotation to check.
                // Only resolve the member on the subclass when one of these checks applies.
                let is_defined = || !subclass_instance_member.place.is_undefined();

                if let Some(new_function) = enum_info.value_construction.new.function()
                    && is_defined()
                {
                    check_enum_member_against_constructor_method(
                        context,
                        new_function,
                        Type::from(class),
                        member_value_type,
                        &member.name,
                        *first_reachable_definition,
                        EnumConstructorMethod::New,
                    );
                }

                if let Some(init_function) = enum_info.value_construction.init.function()
                    && is_defined()
                {
                    check_enum_member_against_constructor_method(
                        context,
                        init_function,
                        Type::instance(db, env, class),
                        member_value_type,
                        &member.name,
                        *first_reachable_definition,
                        EnumConstructorMethod::Init,
                    );
                } else if enum_info
                    .value_construction
                    .can_validate_with_value_annotation()
                    && let Some(expected_type) = enum_info.value_annotation_type()
                    && is_defined()
                {
                    if !member_value_type.is_assignable_to(db, env, expected_type) {
                        if let Some(builder) = context.report_lint(
                            &INVALID_ASSIGNMENT,
                            first_reachable_definition.focus_range(db, context.module()),
                        ) {
                            let mut diagnostic = builder.into_diagnostic(format_args!(
                                "Enum member `{}` value is not assignable to expected type",
                                member.name
                            ));
                            diagnostic.info(format_args!(
                                "Expected `{}`, got `{}`",
                                expected_type.display(db, env),
                                member_value_type.display(db, env)
                            ));
                        }
                    }
                }
            }
        }
    }

    let mut subclass_overrides_superclass_declaration = false;
    let mut has_dynamic_superclass = false;
    let mut has_typeddict_in_mro = false;
    let mut liskov_check_complete = false;
    let mut keyword_conflict = None;
    let mut missing_override_target: Option<MissingOverrideTarget<'db>> = None;
    let mut overridden_final_method = None;
    let mut overridden_final_variable: Option<(ClassType<'db>, Option<Definition<'db>>)> = None;
    let is_private_member = is_mangled_private(member.name.as_str());
    let mut subclass_variable_kind: Option<Option<VariableKind>> = None;

    // Track the first superclass that defines this member so we can distinguish inherited
    // conflicts from violations introduced by the child.
    let mut inherited_member_owner = None;
    let mut immediate_parent_variable_kind: Option<(ClassType<'db>, VariableKind)> = None;

    if !is_private_member {
        for OverrideBase { base, sources } in bases {
            let superclass = match *base {
                ClassBase::Protocol | ClassBase::Generic => continue,
                ClassBase::Any | ClassBase::Dynamic(_) | ClassBase::Divergent(_) => {
                    has_dynamic_superclass = true;
                    continue;
                }
                ClassBase::TypedDict(_) => {
                    has_typeddict_in_mro = true;
                    continue;
                }
                ClassBase::Class(class) => class,
            };

            let Some(target) = find_override_target(db, env, superclass, sources, &member.name)
            else {
                continue;
            };

            let Place::Defined(DefinedPlace {
                ty: type_on_subclass_instance,
                ..
            }) = subclass_instance_member.place
            else {
                return;
            };

            let superclass_instance_member =
                lookup_override_member(db, env, superclass, &member.name);
            let Place::Defined(DefinedPlace {
                ty: superclass_type,
                ..
            }) = superclass_instance_member.place
            else {
                // If not defined on any superclass, no point in continuing to walk up the MRO
                break;
            };

            subclass_overrides_superclass_declaration = true;

            // Record the first overridden superclass member that is subject to the missing override
            // decorator check so that we can later confirm that the overriding definition is indeed
            // marked with the decorator.
            if configuration.check_missing_overrides()
                && missing_override_target.is_none()
                && !is_constructor_like_method(&member.name)
            {
                missing_override_target = Some(MissingOverrideTarget {
                    superclass,
                    definition: target.definition(db),
                });
            }

            let own_class_member =
                LazyCell::new(|| superclass.own_class_member(db, env, None, &member.name));

            // An inferred receiver assignment is an override target but does not take
            // ownership of a conflict inherited from an earlier declaration.
            if inherited_member_owner.is_none()
                && !liskov_check_complete
                && configuration.check_liskov_violations()
                && member.name != "__hash__"
                && (!own_class_member.is_undefined()
                    || matches!(
                        superclass
                            .own_instance_member(db, env, &member.name)
                            .inner
                            .place,
                        Place::Defined(DefinedPlace {
                            origin: TypeOrigin::Declared,
                            ..
                        })
                    ))
            {
                inherited_member_owner = Some(superclass);
            }

            if configuration.check_final_method_overridden()
                && overridden_final_method.is_none()
                && let Some((superclass_scope, superclass_symbol_id)) = target.symbol
                && let Some(ty) = own_class_member.ignore_possibly_undefined()
            {
                // TODO: `@final` should be more like a type qualifier:
                // we should also recognise `@final`-decorated methods that don't end up
                // as being function- or property-types (because they're wrapped by other
                // decorators that transform the type into something else).
                let underlying_functions = extract_underlying_functions(db, ty);
                if underlying_functions
                    .iter()
                    .any(|function| function.has_known_decorator(db, FunctionDecorators::FINAL))
                    && is_function_definition(db, superclass_scope, superclass_symbol_id)
                {
                    overridden_final_method = Some((superclass, underlying_functions));
                }
            }

            if configuration.check_final_variable_overridden()
                && overridden_final_variable.is_none()
                && own_class_member
                    .qualifiers()
                    .contains(TypeQualifiers::FINAL)
            {
                // Find the declaration definition in the superclass for the secondary annotation.
                let superclass_definition = target.symbol.and_then(|(scope, id)| {
                    use_def_map(db, scope)
                        .end_of_scope_symbol_declarations(id)
                        .find_map(|decl| decl.declaration.definition())
                });
                overridden_final_variable = Some((superclass, superclass_definition));
            }

            // **********************************************************
            // Everything below this point in the loop
            // is about Liskov Substitution Principle checks
            // **********************************************************

            // A suppressed diagnostic still completes the Liskov check. Defer keyword-only
            // conflicts so a later base can reveal a general incompatibility.
            if liskov_check_complete {
                continue;
            }

            if !configuration.check_liskov_violations() || member.name == "__hash__" {
                continue;
            }

            if configuration.check_attribute_liskov_violations() {
                if let Some(superclass_variable_kind) =
                    effective_superclass_variable_kind(db, superclass, member.name.clone())
                {
                    if immediate_parent_variable_kind.is_none() {
                        immediate_parent_variable_kind =
                            Some((superclass, superclass_variable_kind));
                    }

                    let subclass_kind = *subclass_variable_kind.get_or_insert_with(|| {
                        variable_kind(
                            db,
                            env,
                            class.own_class_member(db, env, None, &member.name).inner,
                            *subclass_instance_member,
                        )
                    });

                    if let Some(subclass_kind) = subclass_kind
                        && subclass_kind != superclass_variable_kind
                    {
                        // An unannotated class-body assignment can inherit an overridden `ClassVar`
                        // declaration instead of introducing a conflicting instance variable. This
                        // also applies to augmented assignments after the initial class-body
                        // assignment, e.g. `epilog = "..."; epilog += "..."`.
                        if subclass_kind == VariableKind::Instance
                            && superclass_variable_kind == VariableKind::Class
                            && matches!(
                                first_reachable_definition.kind(db),
                                DefinitionKind::Assignment(_)
                                    | DefinitionKind::AugmentedAssignment(_)
                            )
                        {
                            continue;
                        }

                        if let Some((immediate_parent, immediate_parent_kind)) =
                            immediate_parent_variable_kind
                            && immediate_parent != superclass
                            && immediate_parent.is_subclass_of(db, env, superclass)
                            && immediate_parent_kind != superclass_variable_kind
                        {
                            continue;
                        }

                        report_invalid_attribute_override(
                            context,
                            &member.name,
                            *first_reachable_definition,
                            superclass,
                            target.definition(db),
                            subclass_kind,
                            superclass_variable_kind,
                        );
                        liskov_check_complete = true;
                        continue;
                    }
                }
            }

            // Constructors may change their signature. Leave their special receiver
            // binding and `@override` checks to the method checker below.
            if !is_constructor_like_method(&member.name) {
                match attributes::check_override(
                    db,
                    env,
                    class,
                    superclass,
                    inherited_member_owner,
                    &member.name,
                    *first_reachable_definition,
                ) {
                    attributes::OverrideCheck::Callable => {}
                    attributes::OverrideCheck::Attribute(Some(violation)) => {
                        violation.report(
                            context,
                            superclass,
                            &member.name,
                            *first_reachable_definition,
                            target.definition(db),
                        );
                        liskov_check_complete = context.is_lint_enabled(violation.rule());
                        continue;
                    }
                    attributes::OverrideCheck::Attribute(None)
                    | attributes::OverrideCheck::Unavailable => continue,
                }
            }

            if !configuration.check_method_liskov_violations() {
                continue;
            }

            let Type::FunctionLiteral(subclass_function) = member.ty else {
                continue;
            };

            // Constructor signatures may differ unless `@override` requests compatibility.
            if is_constructor_like_method(&member.name)
                && !subclass_function.has_known_decorator(db, FunctionDecorators::OVERRIDE)
            {
                continue;
            }

            // Synthesized `__replace__` methods on dataclasses are not checked
            if &member.name == "__replace__"
                && class_kind.is_some_and(CodeGeneratorKind::is_dataclass_like)
            {
                continue;
            }

            let Some((subclass_override_type, superclass_override_type)) = method_override_types(
                db,
                env,
                bind_new_for_override(db, env, class, &member.name, type_on_subclass_instance),
                bind_new_for_override(db, env, class, &member.name, superclass_type),
            ) else {
                continue;
            };

            if subclass_override_type.is_assignable_to(db, env, superclass_override_type) {
                continue;
            }

            // Do not repeat a violation that already exists in the parent's hierarchy.
            // See: https://github.com/astral-sh/ty/issues/2000
            if let Some(method_owner) = inherited_member_owner
                && method_owner != superclass
                && is_inherited_method_violation(
                    db,
                    env,
                    bases,
                    method_owner,
                    superclass,
                    superclass_type,
                    &member.name,
                )
            {
                continue;
            }

            let violation = MethodOverrideViolation::classify(
                db,
                env,
                subclass_override_type,
                superclass_override_type,
            );
            if !context.is_lint_enabled(violation.rule()) {
                continue;
            }
            let report = move || {
                report_incompatible_method_override(
                    context,
                    violation,
                    &member.name,
                    class,
                    *first_reachable_definition,
                    subclass_function,
                    superclass,
                    superclass_type,
                    target.method_kind,
                    || {
                        subclass_override_type.assignability_error_context(
                            db,
                            env,
                            superclass_override_type,
                        )
                    },
                );
            };
            if violation == MethodOverrideViolation::DroppedKeywordParameter {
                keyword_conflict.get_or_insert(report);
                continue;
            }
            report();
            liskov_check_complete = true;
        }
    }

    if !liskov_check_complete && let Some(report) = keyword_conflict {
        report();
    }

    let liskov_diagnostic_emitted = liskov_check_complete || keyword_conflict.is_some();

    if configuration.check_unsafe_tuple_subclass()
        && !liskov_diagnostic_emitted
        && let Some(tuple_superclass) = override_class.tuple_superclass
        && let Type::FunctionLiteral(subclass_function) = member.ty
    {
        check_unsafe_tuple_subclass_member(
            context,
            &member.name,
            *first_reachable_definition,
            subclass_function,
            tuple_superclass,
        );
    }

    if let Some(target) = missing_override_target
        && first_reachable_definition.kind(db).is_function_def()
    {
        check_missing_overrides(context, member, class_scope, target);
    }

    if !subclass_overrides_superclass_declaration
        && !has_dynamic_superclass
        // This definition is in the file currently being checked.
        && first_reachable_definition.kind(db).is_function_def()
        && let Some(definition) = invalid_explicit_override_definition(context, member, class_scope)
        && !subclass_instance_member.place.is_undefined()
    {
        // These synthesized bases can satisfy an explicit override without a source declaration.
        let fallback = if has_typeddict_in_mro {
            Some(KnownClass::TypedDictFallback)
        } else if class_kind == Some(CodeGeneratorKind::NamedTuple) {
            Some(KnownClass::NamedTupleFallback)
        } else {
            None
        };
        if fallback.is_none_or(|fallback| {
            fallback
                .to_instance(db, env)
                .member(db, env, &member.name)
                .place
                .is_undefined()
        }) {
            report_invalid_explicit_override(context, member, class, definition);
        }
    }

    if let Some((superclass, superclass_method)) = overridden_final_method {
        report_overridden_final_method(
            context,
            &member.name,
            *first_reachable_definition,
            member.ty,
            superclass,
            class,
            &superclass_method,
        );
    }

    if let Some((superclass, superclass_definition)) = overridden_final_variable {
        report_overridden_final_variable(
            context,
            &member.name,
            *first_reachable_definition,
            superclass,
            class,
            superclass_definition,
        );
    }
}

/// Look up `__new__` on the class so generated and decorated callables retain `cls`
/// until they are bound for the override comparison. Hashing ignores instance storage
/// and binds descriptors on the class, as for implicit calls to `__hash__`.
fn lookup_override_member<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    name: &Name,
) -> PlaceAndQualifiers<'db> {
    if name == "__new__" {
        class.class_member(db, env, name, MemberLookupPolicy::default())
    } else if name == "__hash__" {
        Type::instance(db, env, class).member_lookup_with_policy(
            db,
            env,
            name,
            MemberLookupPolicy::NO_INSTANCE_FALLBACK,
        )
    } else {
        Type::instance(db, env, class).member(db, env, name)
    }
}

/// Resolve `__new__` descriptors and normalize callable objects before binding the
/// constructor's implicit `cls`. This consumes a classmethod's bound `cls` or a
/// callable instance's `__call__` receiver first, as for constructor calls.
fn bind_new_for_override<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    name: &Name,
    ty: Type<'db>,
) -> Type<'db> {
    if name != "__new__" {
        return ty;
    }
    let receiver = Type::from(class);
    let instance_of_class = Type::instance(db, env, class);
    let Some(callables) = receiver
        .resolve_dunder_new_callable(db, env, Place::bound(ty))
        .ignore_possibly_undefined()
        .and_then(|ty| ty.try_upcast_to_callable(db, env))
    else {
        return ty;
    };
    // Overloads specialized for other subclasses do not constrain this override.
    // Compare call signatures independently of descriptor behavior.
    callables
        .map(|callable| callable.bind_self(db, env, receiver, instance_of_class))
        .to_type(db, env)
}

/// Returns whether the selected inherited method already violates this ancestor's contract.
///
/// The parent can inherit the method without defining an override. Its hierarchy may already
/// combine conflicting contracts that are absent from the method-defining class's hierarchy.
fn is_inherited_method_violation<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    bases: &[OverrideBase<'db>],
    method_owner: ClassType<'db>,
    superclass: ClassType<'db>,
    superclass_type: Type<'db>,
    name: &Name,
) -> bool {
    // An earlier MRO entry can select a different method in its own hierarchy. Check each
    // ancestor that inherits the method actually selected by the child's MRO.
    bases
        .iter()
        .filter_map(|base| base.base.into_class())
        .filter(|parent| {
            parent
                .iter_mro(db)
                .any(|base| base == ClassBase::Class(method_owner))
        })
        .any(|parent| {
            let Place::Defined(DefinedPlace {
                ty: parent_type, ..
            }) = lookup_override_member(db, env, parent, name).place
            else {
                return false;
            };
            // An inherited violation belongs to the parent's own receiver domain.
            let parent_type = bind_new_for_override(db, env, parent, name, parent_type);
            let superclass_type = bind_new_for_override(db, env, parent, name, superclass_type);
            if is_assignable_method_override(db, env, parent_type, superclass_type) {
                return false;
            }

            // Check the parent's own specializations: a valid override of `Base[Any]` can become
            // invalid when the child also inherits `Base[int]`. Include implicit ancestors such
            // as `object` and explicit inheritance paths for specializations omitted from the MRO.
            parent
                .iter_mro(db)
                .skip(1)
                .filter_map(ClassBase::into_class)
                .chain(parent.iter_explicit_ancestors(db, env).skip(1))
                .filter(|ancestor| ancestor.class_literal(db) == superclass.class_literal(db))
                .any(|ancestor| {
                    let Place::Defined(DefinedPlace {
                        ty: ancestor_type, ..
                    }) = lookup_override_member(db, env, ancestor, name).place
                    else {
                        return false;
                    };
                    !is_assignable_method_override(
                        db,
                        env,
                        parent_type,
                        bind_new_for_override(db, env, parent, name, ancestor_type),
                    )
                })
        })
}

/// Checks whether a method override preserves its superclass method's callable domain.
///
/// An explicitly annotated superclass receiver can restrict a method to a subset of subclass
/// receivers. Bind both methods to that common receiver domain before comparing their signatures.
///
/// ```python
/// from typing import Protocol
///
/// class HasValue(Protocol):
///     value: int
///
/// class Mixin:
///     def method(self: HasValue) -> None: ...
///
/// class Sub(Mixin):
///     def method(self: HasValue) -> None: ...
/// ```
fn is_assignable_method_override<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    subclass_type: Type<'db>,
    superclass_type: Type<'db>,
) -> bool {
    method_override_types(db, env, subclass_type, superclass_type).is_some_and(
        |(subclass_type, superclass_type)| subclass_type.is_assignable_to(db, env, superclass_type),
    )
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum MethodOverrideViolation {
    /// A type, arity, or other incompatibility reported by `incompatible-method-override`.
    ///
    /// ```python
    /// class Writer:
    ///     def write(self, data: str | bytes) -> None: ...
    ///
    /// class TextWriter(Writer):
    ///     def write(self, data: str) -> None: ...
    /// ```
    General,

    /// An otherwise compatible override that drops a base method's keyword name.
    ///
    /// ```python
    /// class Writer:
    ///     def write(self, data: str) -> None: ...
    ///
    /// class LogWriter(Writer):
    ///     def write(self, message: str) -> None: ...
    /// ```
    DroppedKeywordParameter,
}

impl MethodOverrideViolation {
    pub(super) const fn rule(self) -> &'static LintMetadata {
        match self {
            Self::General => &INCOMPATIBLE_METHOD_OVERRIDE,
            Self::DroppedKeywordParameter => &LOST_KEYWORD_FOR_REGULAR_PARAMETER,
        }
    }

    /// Use the keyword rule only if relaxing the superclass's keyword requirements
    /// makes the entire override assignable.
    fn classify<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        source: Type<'db>,
        target: Type<'db>,
    ) -> Self {
        if let Type::Callable(contract) = target
            && let Some(overriding) = source.try_upcast_to_callable(db, env)
            && let Some(overriding) = overriding.exactly_one()
        {
            let signatures = contract.signatures(db);
            let overriding = overriding.signatures(db);
            let relaxed = signatures
                .iter()
                .map(|signature| signature.with_relaxed_override_keywords(overriding));
            let adapted = CallableSignature::from_overloads(relaxed);
            if &adapted != signatures
                && source.is_assignable_to(
                    db,
                    env,
                    Type::Callable(contract.with_signatures(db, adapted)),
                )
            {
                return Self::DroppedKeywordParameter;
            }
        }
        Self::General
    }
}

fn method_override_types<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    subclass_type: Type<'db>,
    superclass_type: Type<'db>,
) -> Option<(Type<'db>, Type<'db>)> {
    let (subclass_type, superclass_type) = match (subclass_type, superclass_type) {
        (Type::BoundMethod(subclass_method), Type::BoundMethod(superclass_method))
            if let Some(superclass_signature) = superclass_method.unbound_signatures(db) =>
        {
            let explicit_receiver = match superclass_signature.overloads.as_slice() {
                [signature] => signature
                    .parameters()
                    .get(0)
                    .filter(|parameter| parameter.is_positional() && !parameter.inferred_annotation)
                    .map(Parameter::annotated_type),
                // TODO: Compare overloaded mixin methods within each overload's explicit receiver
                // domain. Binding them directly to the concrete subclass can filter out applicable
                // overloads when the subclass does not itself satisfy the receiver protocol.
                _ => None,
            };

            let typing_self_type = subclass_method.typing_self_type(db);
            let receiver =
                explicit_receiver.map_or(subclass_method.self_instance(db), |receiver| {
                    let receiver = receiver.bind_self_typevars(db, env, typing_self_type);
                    IntersectionType::from_elements(
                        db,
                        env,
                        [subclass_method.self_instance(db), receiver],
                    )
                });

            // Both signatures describe calls on the subclass. In particular, inherited `Self`
            // annotations refer to the subclass even when the receiver is implicitly annotated.
            (
                subclass_method
                    .callables_with_receiver(db, env, receiver, typing_self_type)?
                    .to_type(db, env),
                superclass_method
                    .callables_with_receiver(db, env, receiver, typing_self_type)?
                    .to_type(db, env),
            )
        }
        _ => (subclass_type, superclass_type),
    };

    let superclass_callable = superclass_type
        .try_upcast_to_callable(db, env)?
        .map(|callable| callable.into_regular(db));

    Some((subclass_type, superclass_callable.to_type(db, env)))
}

/// Whether an attribute declaration is a class variable or an instance variable.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, get_size2::GetSize)]
pub(super) enum VariableKind {
    /// A variable annotated with `ClassVar`.
    Class,
    /// An instance variable, including an unannotated class-body assignment.
    Instance,
}

impl VariableKind {
    /// Returns the wording used for this variable kind in diagnostics.
    const fn description(self) -> &'static str {
        match self {
            VariableKind::Class => "class variable",
            VariableKind::Instance => "instance variable",
        }
    }
}

/// Returns the variable kind for a superclass member, preserving inherited `ClassVar` declarations
/// through unannotated class-body assignments.
///
/// For example, `Intermediate.x = 1` inherits the pure-class-variable declaration from `Base`, so
/// `Sub.x: ClassVar[int]` should not be reported as overriding an instance variable:
///
/// ```python
/// from typing import ClassVar
///
/// class Base:
///     x: ClassVar[int]
///
/// class Intermediate(Base):
///     x = 1
///
/// class Sub(Intermediate):
///     x: ClassVar[int] = 2
/// ```
#[allow(clippy::needless_pass_by_value)]
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
pub(super) fn effective_superclass_variable_kind<'db>(
    db: &'db dyn Db,
    superclass: ClassType<'db>,
    name: Name,
) -> Option<VariableKind> {
    let env = &ProgramEnvironment::from_file(superclass.class_literal(db).program_file(db));
    let inherited_variable_kind = || {
        superclass
            .iter_mro(db)
            .skip(1)
            .filter_map(ClassBase::into_class)
            .find_map(|base| effective_superclass_variable_kind(db, base, name.clone()))
    };

    let (superclass_literal, superclass_specialization) =
        superclass.static_class_literal_and_specialization(db)?;
    let superclass_scope = superclass_literal.body_scope(db);
    let superclass_symbol_table = place_table(db, superclass_scope);
    let superclass_symbol_id = superclass_symbol_table.symbol_id(&name);

    let has_own_member = if let Some(id) = superclass_symbol_id {
        let superclass_symbol = superclass_symbol_table.symbol(id);
        superclass_symbol.is_bound() || superclass_symbol.is_declared()
    } else {
        superclass_literal
            .own_synthesized_member(db, env, superclass_specialization, None, &name)
            .is_some()
    };

    if has_own_member {
        // Method definitions and properties are not instance-variable declarations. Check the symbol
        // definition before class/instance member lookup can erase that distinction. For example,
        // resolving an abstract `@property def f(self) -> int` through instance-member lookup would
        // make it look like an instance variable of type `int`, causing this rule to report
        // `f: ClassVar[int]` as an invalid attribute override even though the superclass member is not
        // an instance-attribute declaration.
        if superclass_symbol_id.is_some_and(|id| is_function_definition(db, superclass_scope, id)) {
            return inherited_variable_kind();
        }

        let class_member = superclass.own_class_member(db, env, None, &name).inner;

        // Final attributes have their own override rule and diagnostic. Treating them as class
        // variables here would report both diagnostics for the same override.
        if class_member.qualifiers.contains(TypeQualifiers::FINAL) {
            return inherited_variable_kind();
        }

        let superclass_variable_kind = variable_kind(
            db,
            env,
            class_member,
            superclass.own_instance_member(db, env, &name).inner,
        );

        if superclass_variable_kind == Some(VariableKind::Instance)
            && superclass_symbol_id.is_some_and(|id| {
                symbol_definition(db, superclass_scope, id).is_some_and(|definition| {
                    matches!(
                        definition.kind(db),
                        DefinitionKind::Assignment(_) | DefinitionKind::AugmentedAssignment(_)
                    )
                })
            })
            && inherited_variable_kind() == Some(VariableKind::Class)
        {
            return Some(VariableKind::Class);
        }

        if superclass_variable_kind.is_some() {
            return superclass_variable_kind;
        }
    }

    inherited_variable_kind()
}

/// Salsa-tracked query to check whether any of the definitions of a symbol
/// in a superclass scope are function definitions.
///
/// We need to know this for compatibility with pyright and mypy, neither of which emit an error
/// on `C.f` here:
///
/// ```python
/// from typing import final
///
/// class A:
///     @final
///     def f(self) -> None: ...
///
/// class B:
///     f = A.f
///
/// class C(B):
///     def f(self) -> None: ...  # no error here
/// ```
///
/// This is a Salsa-tracked query because it has to look at the AST node for the definition,
/// which might be in a different Python module. If this weren't a tracked query, we could
/// introduce cross-module dependencies and over-invalidation.
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn is_function_definition<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    symbol: ScopedSymbolId,
) -> bool {
    use_def_map(db, scope)
        .end_of_scope_symbol_bindings(symbol)
        .filter_map(|binding| binding.binding.definition())
        .any(|definition| definition.kind(db).is_function_def())
}

/// Returns the variable kind for an attribute if it should participate in `ClassVar` override checks.
fn variable_kind<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class_member: PlaceAndQualifiers<'db>,
    instance_member: PlaceAndQualifiers<'db>,
) -> Option<VariableKind> {
    if class_member.is_class_var() || instance_member.is_class_var() {
        return Some(VariableKind::Class);
    }

    // A `Final` attribute behaves like a class variable, but final overrides are diagnosed by
    // `override-of-final-variable` instead of this rule.
    if class_member.qualifiers.contains(TypeQualifiers::FINAL) {
        return None;
    }

    // A method definition is a descriptor in the class body, not an instance variable declaration,
    // even though instance lookup binds it as a method. It should therefore not participate in the
    // class-variable vs. instance-variable declaration check. For example, `Sub.f` here is a
    // descriptor stored on the class, not an instance attribute:
    //
    // ```python
    // class Base:
    //     f: ClassVar[int]
    //
    // class Sub(Base):
    //     def f(self) -> int: ...
    // ```
    if let Place::Defined(DefinedPlace { ty, .. }) = class_member.place {
        let alternatives = ty
            .as_union()
            .map_or(std::slice::from_ref(&ty), |union| union.elements(db));
        if alternatives
            .iter()
            .all(|ty| matches!(ty, Type::FunctionLiteral(_) | Type::PropertyInstance(_)))
        {
            return None;
        }
    }

    // Descriptor values are not normal instance variables: lookup calls `__get__`, so the value
    // exposed through an instance can differ from the value stored on the class. For example,
    // `attr = property(lambda self: 1)` installs a descriptor value, so `C().attr` exposes the
    // getter return type instead of the `property` object. By contrast, `attr: Descriptor` only
    // annotates an instance attribute; the annotated type having `__get__` does not make `C.attr`
    // a descriptor value.
    if let Place::Defined(DefinedPlace {
        ty: class_member_ty,
        origin: TypeOrigin::Inferred,
        ..
    }) = class_member.place
        && class_member_ty
            .class_member(db, env, "__get__")
            .place
            .ignore_possibly_undefined()
            .is_some()
    {
        return None;
    }

    Some(VariableKind::Instance)
}

/// Returns the definition to use as the secondary annotation for an overridden symbol.
fn symbol_definition<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    symbol: ScopedSymbolId,
) -> Option<Definition<'db>> {
    let use_def_map = use_def_map(db, scope);
    use_def_map
        .end_of_scope_symbol_declarations(symbol)
        .find_map(|declaration| declaration.declaration.definition())
        .or_else(|| {
            use_def_map
                .end_of_scope_symbol_bindings(symbol)
                .find_map(|binding| binding.binding.definition())
        })
}

/// Reports an invalid override between a class variable and an instance variable.
fn report_invalid_attribute_override<'db>(
    context: &InferContext<'db, '_>,
    member: &Name,
    subclass_definition: Definition<'db>,
    superclass: ClassType<'db>,
    superclass_definition: Option<Definition<'db>>,
    subclass_kind: VariableKind,
    superclass_kind: VariableKind,
) {
    let db = context.db();

    let Some(builder) = context.report_lint(
        &INCOMPATIBLE_ATTRIBUTE_OVERRIDE,
        subclass_definition.focus_range(db, context.module()),
    ) else {
        return;
    };

    let superclass_name = superclass.name(db);
    let superclass_member = format!("{superclass_name}.{member}");
    let subclass_kind = subclass_kind.description();
    let superclass_kind = superclass_kind.description();

    let mut diagnostic =
        builder.into_diagnostic(format_args!("Invalid override of attribute `{member}`"));
    diagnostic.set_primary_annotation_message(format_args!(
        "{subclass_kind} cannot override {superclass_kind} `{superclass_member}`"
    ));
    diagnostic.info("This violates the Liskov Substitution Principle");

    if let Some(superclass_definition) = superclass_definition
        && superclass_definition.file(db) == context.file()
    {
        diagnostic.annotate(
            Annotation::secondary(
                context.span(superclass_definition.focus_range(db, context.module())),
            )
            .message(format_args!(
                "{superclass_kind} `{superclass_member}` declared here"
            )),
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum MethodKind<'db> {
    Synthesized(CodeGeneratorKind<'db>),
    #[default]
    NotSynthesized,
}

fn is_constructor_like_method(name: &str) -> bool {
    matches!(
        name,
        "__init__" | "__new__" | "__post_init__" | "__init_subclass__"
    )
}

bitflags! {
    /// Bitflags representing which override-related rules have been enabled.
    #[derive(Default, Debug, Copy, Clone)]
    struct OverrideRulesConfig: u16 {
        const LISKOV_METHODS = 1 << 0;
        const LISKOV_ATTRIBUTES = 1 << 1;
        const EXPLICIT_OVERRIDE = 1 << 2;
        const FINAL_METHOD_OVERRIDDEN = 1 << 3;
        const INVALID_NAMED_TUPLE = 1 << 4;
        const NAMED_TUPLE_FIELD_OVERRIDE = 1 << 5;
        const INVALID_DATACLASS_POST_INIT = 1 << 6;
        const FINAL_VARIABLE_OVERRIDDEN = 1 << 7;
        const INVALID_ENUM_VALUE = 1 << 8;
        const MISSING_OVERRIDE_DECORATOR = 1 << 9;
        const LISKOV_PROPERTIES = 1 << 10;
        const LISKOV_MUTABLE = 1 << 11;
        const UNSAFE_TUPLE_SUBCLASS = 1 << 12;
    }
}

impl From<&InferContext<'_, '_>> for OverrideRulesConfig {
    fn from(value: &InferContext<'_, '_>) -> Self {
        let db = value.db();
        let rule_selection = db.rule_selection(value.file());

        let mut config = OverrideRulesConfig::empty();

        if rule_selection.is_enabled(LintId::of(&INCOMPATIBLE_METHOD_OVERRIDE))
            || rule_selection.is_enabled(LintId::of(&LOST_KEYWORD_FOR_REGULAR_PARAMETER))
        {
            config |= OverrideRulesConfig::LISKOV_METHODS;
        }
        if rule_selection.is_enabled(LintId::of(&INCOMPATIBLE_ATTRIBUTE_OVERRIDE)) {
            config |= OverrideRulesConfig::LISKOV_ATTRIBUTES;
        }
        if rule_selection.is_enabled(LintId::of(&INCOMPATIBLE_PROPERTY_OVERRIDE)) {
            config |= OverrideRulesConfig::LISKOV_PROPERTIES;
        }
        if rule_selection.is_enabled(LintId::of(&INCOMPATIBLE_MUTABLE_OVERRIDE)) {
            config |= OverrideRulesConfig::LISKOV_MUTABLE;
        }
        if rule_selection.is_enabled(LintId::of(&INVALID_EXPLICIT_OVERRIDE)) {
            config |= OverrideRulesConfig::EXPLICIT_OVERRIDE;
        }
        if rule_selection.is_enabled(LintId::of(&MISSING_OVERRIDE_DECORATOR)) {
            config |= OverrideRulesConfig::MISSING_OVERRIDE_DECORATOR;
        }
        if rule_selection.is_enabled(LintId::of(&OVERRIDE_OF_FINAL_METHOD)) {
            config |= OverrideRulesConfig::FINAL_METHOD_OVERRIDDEN;
        }
        if rule_selection.is_enabled(LintId::of(&INVALID_NAMED_TUPLE)) {
            config |= OverrideRulesConfig::INVALID_NAMED_TUPLE;
        }
        if rule_selection.is_enabled(LintId::of(&INVALID_NAMED_TUPLE_OVERRIDE)) {
            config |= OverrideRulesConfig::NAMED_TUPLE_FIELD_OVERRIDE;
        }
        if rule_selection.is_enabled(LintId::of(&INVALID_DATACLASS_POST_INIT)) {
            config |= OverrideRulesConfig::INVALID_DATACLASS_POST_INIT;
        }
        if rule_selection.is_enabled(LintId::of(&OVERRIDE_OF_FINAL_VARIABLE)) {
            config |= OverrideRulesConfig::FINAL_VARIABLE_OVERRIDDEN;
        }
        if rule_selection.is_enabled(LintId::of(&INVALID_ASSIGNMENT)) {
            config |= OverrideRulesConfig::INVALID_ENUM_VALUE;
        }
        if rule_selection.is_enabled(LintId::of(&UNSAFE_TUPLE_SUBCLASS)) {
            config |= OverrideRulesConfig::UNSAFE_TUPLE_SUBCLASS;
        }

        config
    }
}

impl OverrideRulesConfig {
    const fn no_rules_enabled(self) -> bool {
        self.is_empty()
    }

    const fn check_method_liskov_violations(self) -> bool {
        self.contains(OverrideRulesConfig::LISKOV_METHODS)
    }

    const fn check_attribute_liskov_violations(self) -> bool {
        self.contains(OverrideRulesConfig::LISKOV_ATTRIBUTES)
    }

    const fn check_attribute_type_violations(self) -> bool {
        self.intersects(
            Self::LISKOV_ATTRIBUTES
                .union(Self::LISKOV_PROPERTIES)
                .union(Self::LISKOV_MUTABLE),
        )
    }

    const fn check_liskov_violations(self) -> bool {
        self.check_method_liskov_violations() || self.check_attribute_type_violations()
    }

    const fn check_final_method_overridden(self) -> bool {
        self.contains(OverrideRulesConfig::FINAL_METHOD_OVERRIDDEN)
    }

    const fn check_missing_overrides(self) -> bool {
        self.contains(OverrideRulesConfig::MISSING_OVERRIDE_DECORATOR)
    }

    const fn check_invalid_named_tuple_definitions(self) -> bool {
        self.contains(OverrideRulesConfig::INVALID_NAMED_TUPLE)
    }

    const fn check_invalid_named_tuple_field_overrides(self) -> bool {
        self.contains(OverrideRulesConfig::NAMED_TUPLE_FIELD_OVERRIDE)
    }

    const fn check_invalid_dataclass_post_init(self) -> bool {
        self.contains(OverrideRulesConfig::INVALID_DATACLASS_POST_INIT)
    }

    const fn check_final_variable_overridden(self) -> bool {
        self.contains(OverrideRulesConfig::FINAL_VARIABLE_OVERRIDDEN)
    }

    const fn check_unsafe_tuple_subclass(self) -> bool {
        self.contains(OverrideRulesConfig::UNSAFE_TUPLE_SUBCLASS)
    }
}

/// Returns all declared/external return types for a function, checking every overload signature
/// as well as any separate implementation signature.
fn function_return_types<'db>(
    db: &'db dyn Db,
    function: FunctionType<'db>,
) -> impl Iterator<Item = Type<'db>> + 'db {
    let overloads = function
        .signature(db)
        .overloads
        .iter()
        .map(|sig| sig.return_ty);
    let implementation = function
        .literal(db)
        .has_separate_implementation(db)
        .then(|| function.last_definition_signature(db).return_ty);
    overloads.chain(implementation)
}

/// Checks whether overriding `member_name` on a `tuple` subclass breaks type-checker assumptions
/// made about `tuple` specializations.
fn check_unsafe_tuple_subclass_member<'db>(
    context: &InferContext<'db, '_>,
    member_name: &Name,
    subclass_definition: Definition<'db>,
    subclass_function: FunctionType<'db>,
    tuple_superclass: TupleSuperclass<'db>,
) {
    match member_name.as_str() {
        "__eq__" | "__ne__" | "__lt__" | "__le__" | "__gt__" | "__ge__" | "__contains__"
        | "__getitem__" => {
            report_unsafe_tuple_subclass(
                context,
                member_name,
                subclass_definition,
                subclass_function,
            );
        }
        "__bool__" => {
            let Some(tuple) = tuple_superclass.spec() else {
                return;
            };
            let tuple_truthiness = tuple.truthiness();
            if !matches!(
                tuple_truthiness,
                Truthiness::AlwaysTrue | Truthiness::AlwaysFalse
            ) {
                return;
            }
            let db = context.db();
            let env = &context.program_environment();
            for return_type in function_return_types(db, subclass_function) {
                if return_type.is_unknown() {
                    continue;
                }
                let inconsistent = match (tuple_truthiness, return_type.bool(db, env)) {
                    (Truthiness::AlwaysFalse, Truthiness::AlwaysTrue | Truthiness::Ambiguous) => {
                        Some("falsy")
                    }
                    (Truthiness::AlwaysTrue, Truthiness::AlwaysFalse | Truthiness::Ambiguous) => {
                        Some("truthy")
                    }
                    _ => None,
                };
                if let Some(expected) = inconsistent {
                    if let Some(mut diagnostic) = report_unsafe_tuple_subclass(
                        context,
                        member_name,
                        subclass_definition,
                        subclass_function,
                    ) {
                        diagnostic.info(format_args!(
                            "Return type `{}` is inconsistent with the inherited tuple, \
                            which is expected to be always {expected}",
                            return_type.display(db, env),
                        ));
                    }
                    return;
                }
            }
        }
        "__len__" => {
            let Some(tuple) = tuple_superclass.spec() else {
                return;
            };
            let tuple_len = tuple.len();
            let TupleLength::Variable(prefix, suffix) = tuple_len else {
                return;
            };
            if prefix + suffix == 0 {
                return;
            }
            let db = context.db();
            let env = &context.program_environment();
            for return_type in function_return_types(db, subclass_function) {
                if return_type.is_unknown() || return_type.is_never() {
                    continue;
                }
                if let Some(mut diagnostic) = report_unsafe_tuple_subclass(
                    context,
                    member_name,
                    subclass_definition,
                    subclass_function,
                ) {
                    diagnostic.info(format_args!(
                        "Return type `{}` is inconsistent with the inherited tuple, \
                        which has a minimum length of {} and an unlimited maximum length",
                        return_type.display(db, env),
                        tuple_len.minimum(),
                    ));
                }
                return;
            }
        }
        _ => {}
    }
}

fn report_invalid_explicit_override<'db>(
    context: &InferContext<'db, '_>,
    member: &Member<'db>,
    class: ClassType<'db>,
    definition: LocalOverrideDefinition,
) {
    let db = context.db();
    let Some(builder) = context.report_lint(&INVALID_EXPLICIT_OVERRIDE, definition.focus_range)
    else {
        return;
    };
    let mut diagnostic = builder.into_diagnostic(format_args!(
        "Method `{}` is decorated with `@override` but does not override anything",
        member.name
    ));
    if let Some(decorator_span) = definition.focus_override_decorator_span {
        diagnostic.annotate(Annotation::secondary(decorator_span));
    }
    diagnostic.info(format_args!(
        "No `{member}` definitions were found on any superclasses of `{class}`",
        member = member.name,
        class = class.name(db)
    ));
}

/// Facts extracted for one local definition of the member under analysis.
#[derive(Debug)]
struct LocalOverrideDefinition {
    /// Range to use as the primary diagnostic location.
    ///
    /// This is usually the function name. For an overloaded function, it points to the
    /// implementation if present, or the first overload otherwise.
    focus_range: FileRange,
    /// Whether any overload or implementation in this local function has `@override`.
    ///
    /// `invalid-explicit-override` treats `@override` as explicit even when it appears on a
    /// non-focused overload, for example on the first overload in a source file where the
    /// diagnostic itself points at the implementation.
    any_definition_has_override_decorator: bool,
    /// Whether the definition selected as the diagnostic target has `@override`.
    ///
    /// `missing-override-decorator` uses this instead of `any_definition_has_override_decorator`
    /// so that a misplaced `@override` on another overload still reports an error on the
    /// implementation.
    focus_definition_has_override_decorator: bool,
    /// Span of the `@override` decorator on the focused definition, if present.
    ///
    /// This lets `invalid-explicit-override` underline the decorator separately from the function
    /// name. It is absent when only a non-focused overload has `@override`.
    focus_override_decorator_span: Option<Span>,
}

impl LocalOverrideDefinition {
    fn from_function<'db>(
        db: &'db dyn Db,
        function: FunctionType<'db>,
        module: &ParsedModuleRef,
    ) -> Self {
        let focus_definition = overriding_definition(db, function);

        Self {
            focus_range: focus_definition.focus_range(db, module),
            any_definition_has_override_decorator: function
                .has_known_decorator(db, FunctionDecorators::OVERRIDE),
            focus_definition_has_override_decorator: focus_definition
                .has_known_decorator(db, FunctionDecorators::OVERRIDE),
            focus_override_decorator_span: focus_definition
                .find_known_decorator_span(db, KnownFunction::Override),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct MissingOverrideTarget<'db> {
    superclass: ClassType<'db>,
    /// The source definition for the overridden superclass member, if one is available.
    definition: Option<Definition<'db>>,
}

fn check_missing_overrides<'db>(
    context: &InferContext<'db, '_>,
    member: &Member<'db>,
    subclass_scope: ScopeId<'db>,
    target: MissingOverrideTarget<'db>,
) {
    let db = context.db();

    let MissingOverrideTarget {
        superclass,
        definition: superclass_definition,
    } = target;
    let superclass_name = superclass.name(db);
    let superclass_member = format!("{superclass_name}.{}", member.name);
    let override_module =
        if context.program_environment().python_version(db) >= PythonVersion::PY312 {
            "typing"
        } else {
            "typing_extensions"
        };
    for definition in extract_local_override_definitions(context, member, subclass_scope)
        .into_iter()
        .filter(|definition| !definition.focus_definition_has_override_decorator)
    {
        let Some(builder) =
            context.report_lint(&MISSING_OVERRIDE_DECORATOR, definition.focus_range)
        else {
            continue;
        };

        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Method `{}` overrides `{superclass_member}` but is not decorated with `@override`",
            member.name
        ));
        diagnostic.info(format_args!(
            "Decorate the method with `@{override_module}.override` to make the override explicit"
        ));

        if let Some(superclass_definition) = superclass_definition
            && superclass_definition.file(db) == context.file()
        {
            diagnostic.annotate(
                Annotation::secondary(
                    context.span(superclass_definition.focus_range(db, context.module())),
                )
                .message(format_args!("`{superclass_member}` defined here")),
            );
        }
    }
}

fn invalid_explicit_override_definition<'db>(
    context: &InferContext<'db, '_>,
    member: &Member<'db>,
    subclass_scope: ScopeId<'db>,
) -> Option<LocalOverrideDefinition> {
    extract_local_override_definitions(context, member, subclass_scope)
        .into_iter()
        .find(|definition| definition.any_definition_has_override_decorator)
}

fn extract_local_override_definitions<'db>(
    context: &InferContext<'db, '_>,
    member: &Member<'db>,
    subclass_scope: ScopeId<'db>,
) -> smallvec::SmallVec<[LocalOverrideDefinition; 1]> {
    member
        .local_functions(context.db(), subclass_scope)
        .into_iter()
        .map(|function| {
            LocalOverrideDefinition::from_function(context.db(), function, context.module())
        })
        .collect()
}

fn overriding_definition<'db>(
    db: &'db dyn Db,
    function: FunctionType<'db>,
) -> OverloadLiteral<'db> {
    let (_, implementation) = function.overloads_and_implementation(db);
    if let Some(implementation) = implementation {
        implementation
    } else {
        function.first_overload_or_implementation(db)
    }
}

fn check_post_init_signature<'db>(
    context: &InferContext<'db, '_>,
    configuration: OverrideRulesConfig,
    class: ClassType<'db>,
    member: &Member<'db>,
    definition: Definition<'db>,
    policy: CodeGeneratorKind<'db>,
) {
    let db = context.db();

    if !configuration.check_invalid_dataclass_post_init() {
        return;
    }
    let Some((static_class, spec)) = class.static_class_literal_and_specialization(db) else {
        return;
    };
    let env = &context.program_environment();

    let init_var_parameters = static_class
        .fields(db, spec, policy)
        .values()
        .filter(|field| {
            matches!(
                field.kind,
                FieldKind::Dataclass {
                    init_only: true,
                    ..
                }
            )
        })
        .map(|field| Parameter::positional_only(None).with_annotated_type(field.declared_ty));

    let self_parameter =
        Parameter::positional_only(None).with_annotated_type(Type::instance(db, env, class));

    let parameters =
        Parameters::standard(std::iter::once(self_parameter).chain(init_var_parameters));

    let expected = Type::single_callable(db, Signature::new(parameters, Type::object()));

    if member.ty.is_assignable_to(db, env, expected) {
        return;
    }

    let Some(builder) = context.report_lint(
        &INVALID_DATACLASS_POST_INIT,
        definition.focus_range(db, context.module()),
    ) else {
        return;
    };

    let mut diagnostic = builder.into_diagnostic(format_args!(
        "Invalid `__post_init__` signature for dataclass `{}`",
        class.name(db)
    ));
    member
        .ty
        .assignability_error_context(db, env, expected)
        .attach_to(db, env, &mut diagnostic);
    diagnostic.help(
        "A `__post_init__` method must accept a call where all `InitVar` fields are passed \
         as positional arguments",
    );
}

#[derive(Clone, Copy, Debug)]
enum EnumConstructorMethod {
    New,
    Init,
}

impl EnumConstructorMethod {
    fn name(self) -> &'static str {
        match self {
            Self::New => "__new__",
            Self::Init => "__init__",
        }
    }
}

/// Validates an enum member value against an enum constructor method signature.
///
/// The enum metaclass unpacks tuple values as positional arguments to `__new__` and `__init__`,
/// and passes non-tuple values as a single argument. This function synthesizes
/// a call with the appropriate arguments and reports a diagnostic
/// if the call would fail.
fn check_enum_member_against_constructor_method<'db>(
    context: &InferContext<'db, '_>,
    function: FunctionType<'db>,
    bound_self_type: Type<'db>,
    member_value_type: Type<'db>,
    member_name: &Name,
    definition: Definition<'db>,
    method: EnumConstructorMethod,
) {
    let db = context.db();
    let env = &context.program_environment();

    // The enum metaclass unpacks tuple values as positional args:
    //   MEMBER = (a, b, c)  →  __new__(cls, a, b, c) / __init__(self, a, b, c)
    //   MEMBER = x          →  __new__(cls, x) / __init__(self, x)
    let args: Vec<Type<'db>> = if let Type::NominalInstance(instance) = member_value_type
        && let Some(spec) = instance.tuple_spec(db, env)
    {
        if let Tuple::Fixed(fixed) = &*spec {
            fixed.all_elements().to_vec()
        } else {
            // Variable-length tuples: can't determine exact args, skip validation.
            return;
        }
    } else {
        vec![member_value_type]
    };

    let call_args = CallArguments::positional(args);
    let call_args = call_args.with_self(Some(bound_self_type));

    let constraints = ConstraintSetBuilder::new();
    let result = Type::FunctionLiteral(function)
        .bindings(db, env)
        .match_parameters(db, env, &call_args)
        .check_types(
            db,
            env,
            &constraints,
            &call_args,
            TypeContext::default(),
            &[],
        );

    if result.is_err() {
        if let Some(builder) = context.report_lint(
            &INVALID_ASSIGNMENT,
            definition.focus_range(db, context.module()),
        ) {
            let mut diagnostic = builder.into_diagnostic(format_args!(
                "Enum member `{member_name}` is incompatible with `{}`",
                method.name(),
            ));
            diagnostic.info(format_args!(
                "Expected compatible arguments for `{}`",
                Type::FunctionLiteral(function).display(db, env),
            ));
        }
    }
}
