use crate::Db;
use crate::FxIndexMap;
use crate::ProgramEnvironment;
use std::ops::Deref;

use rustc_hash::FxHashSet;
use salsa::plumbing::AsId;

use crate::types::class::{DynamicClassLiteral, DynamicEnumLiteral};
use crate::types::class_base::ClassBase;
use crate::types::generics::Specialization;
use crate::types::{
    ClassLiteral, ClassType, KnownInstanceType, SpecialFormType, StaticClassLiteral, Type,
};

use itertools::{Either, Itertools};

/// The inferred method resolution order of a given class.
///
/// An MRO cannot contain non-specialized generic classes. (This is why [`ClassBase`] contains a
/// [`ClassType`], not a [`StaticClassLiteral`].) Any generic classes in a base class list are always
/// specialized — either because the class is explicitly specialized if there is a subscript
/// expression, or because we create the default specialization if there isn't.
///
/// The MRO of a non-specialized generic class can contain generic classes that are specialized
/// with a typevar from the inheriting class. When the inheriting class is specialized, the MRO of
/// the resulting generic alias will substitute those type variables accordingly. For instance, in
/// the following example, the MRO of `D[int]` includes `C[int]`, and the MRO of `D[U]` includes
/// `C[U]` (which is a generic alias, not a non-specialized generic class):
///
/// ```py
/// class C[T]: ...
/// class D[U](C[U]): ...
/// ```
///
/// See [`ClassType::iter_mro`] for more details.
#[derive(PartialEq, Eq, Clone, Debug, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct Mro<'db>(Box<[ClassBase<'db>]>);

impl<'db> Mro<'db> {
    /// Resolve a static class's ancestors in MRO order from the supplied base types. The iterator supplies the
    /// class itself before requesting these entries. Because we derive the MRO from the list of
    /// base classes in the class definition, this operation is performed on a [class
    /// literal][StaticClassLiteral], not a [class type][ClassType]. (You can _also_ get the MRO of a
    /// class type, but this is done by first getting the MRO of the underlying class literal, and
    /// specializing each base class as needed if the class type is a generic alias.)
    ///
    /// In the event that a possible list of bases would (or could) lead to a `TypeError` being
    /// raised at runtime due to an unresolvable MRO, we infer the MRO of the class as being `[<the
    /// class in question>, Unknown, object]`. This seems most likely to reduce the possibility of
    /// cascading errors elsewhere.
    ///
    /// (We emit a diagnostic warning about the runtime `TypeError` in
    /// [`super::infer::infer_scope_types`].)
    pub(super) fn ancestors_of_static_class(
        db: &'db dyn Db,
        class_literal: StaticClassLiteral<'db>,
        specialization: Option<Specialization<'db>>,
        original_bases: &[Type<'db>],
    ) -> Result<Box<[ClassBase<'db>]>, StaticMroError<'db>> {
        /// Possibly add `Generic` to the resolved bases list.
        ///
        /// This function is called in two cases:
        /// - If we encounter a subscripted `Generic` in the original bases list
        ///   (`Generic[T]` or similar)
        /// - If the class has PEP-695 type parameters,
        ///   `Generic` is [implicitly appended] to the bases list at runtime
        ///
        /// Whether or not `Generic` is added to the bases list depends on:
        /// - Whether `Protocol` is present in the original bases list
        /// - Whether any of the bases yet to be visited in the original bases list
        ///   is a generic alias (which would therefore have `Generic` in its MRO)
        ///
        /// This function emulates the behavior of `typing._GenericAlias.__mro_entries__` at
        /// <https://github.com/python/cpython/blob/ad42dc1909bdf8ec775b63fb22ed48ff42797a17/Lib/typing.py#L1487-L1500>.
        ///
        /// [implicitly inherits]: https://docs.python.org/3/reference/compound_stmts.html#generic-classes
        fn maybe_add_generic<'db>(
            resolved_bases: &mut Vec<ClassBase<'db>>,
            original_bases: &[Type<'db>],
            remaining_bases: &[Type<'db>],
        ) {
            if original_bases.contains(&Type::SpecialForm(SpecialFormType::Protocol)) {
                return;
            }
            if remaining_bases.iter().any(Type::is_generic_alias) {
                return;
            }
            resolved_bases.push(ClassBase::Generic);
        }

        let env = &ProgramEnvironment::from_scope(class_literal.body_scope(db));
        let class = class_literal.apply_optional_specialization(db, specialization);

        match original_bases {
            // `builtins.object` is the special case:
            // the only class in Python that has an MRO with length <2
            [] if class.is_object(db) => Ok(Box::new([])),

            // All other classes in Python have an MRO with length >=2.
            // Even if a class has no explicit base classes,
            // it will implicitly inherit from `object` at runtime;
            // `object` will appear in the class's `__bases__` list and `__mro__`:
            //
            // ```pycon
            // >>> class Foo: ...
            // ...
            // >>> Foo.__bases__
            // (<class 'object'>,)
            // >>> Foo.__mro__
            // (<class '__main__.Foo'>, <class 'object'>)
            // ```
            [] => {
                // e.g. `class Foo[T]: ...` implicitly has `Generic` inserted into its bases
                if class.has_pep_695_type_params(db) {
                    Ok(Box::new([ClassBase::Generic, ClassBase::object(db, env)]))
                } else {
                    Ok(Box::new([ClassBase::object(db, env)]))
                }
            }

            // Fast path for a class that has only a single explicit base.
            //
            // This *could* theoretically be handled by the final branch below,
            // but it's a common case (i.e., worth optimizing for),
            // and the `c3_merge` function requires lots of allocations.
            [single_base]
                if !class.has_pep_695_type_params(db)
                    && !matches!(
                        single_base,
                        Type::GenericAlias(_)
                            | Type::KnownInstance(
                                KnownInstanceType::SubscriptedGeneric(_)
                                    | KnownInstanceType::SubscriptedProtocol(_)
                            )
                    ) =>
            {
                ClassBase::try_from_explicit_base(
                    db,
                    env,
                    *single_base,
                    Some(ClassLiteral::Static(class_literal)),
                )
                .map_or_else(
                    || {
                        Err(StaticMroErrorKind::InvalidBases(Box::from([(
                            0,
                            *single_base,
                        )])))
                    },
                    |single_base| {
                        if single_base.has_cyclic_mro(db) {
                            Err(StaticMroErrorKind::InheritanceCycle)
                        } else {
                            Ok(single_base.mro(db, env, specialization).collect())
                        }
                    },
                )
                .map_err(|err| err.into_mro_error(db, env))
            }

            // The class has multiple explicit bases.
            //
            // We'll fallback to a full implementation of the C3-merge algorithm to determine
            // what MRO Python will give this class at runtime
            // (if an MRO is indeed resolvable at all!)
            _ => {
                let mut resolved_bases = vec![];
                let mut invalid_bases = vec![];

                for (i, base) in original_bases.iter().enumerate() {
                    // Note that we emit a diagnostic for inheriting from bare (unsubscripted) `Generic` elsewhere
                    // (see `infer::TypeInferenceBuilder::check_class_definitions`),
                    // which is why we only care about `KnownInstanceType::Generic(Some(_))`,
                    // not `KnownInstanceType::Generic(None)`.
                    if let Type::KnownInstance(KnownInstanceType::SubscriptedGeneric(_)) = base {
                        maybe_add_generic(
                            &mut resolved_bases,
                            original_bases,
                            &original_bases[i + 1..],
                        );
                    } else {
                        match ClassBase::try_from_explicit_base(
                            db,
                            env,
                            *base,
                            Some(ClassLiteral::Static(class_literal)),
                        ) {
                            Some(valid_base) => resolved_bases.push(valid_base),
                            None => invalid_bases.push((i, *base)),
                        }
                    }
                }

                if !invalid_bases.is_empty() {
                    return Err(
                        StaticMroErrorKind::InvalidBases(invalid_bases.into_boxed_slice())
                            .into_mro_error(db, env),
                    );
                }

                // `Generic` is implicitly added to the bases list of a class that has PEP-695 type parameters
                // (documented at https://docs.python.org/3/reference/compound_stmts.html#generic-classes)
                if class.has_pep_695_type_params(db) {
                    maybe_add_generic(&mut resolved_bases, original_bases, &[]);
                }

                let mut seqs = vec![vec![ClassBase::Class(class)]];
                for base in &resolved_bases {
                    if base.has_cyclic_mro(db) {
                        return Err(StaticMroErrorKind::InheritanceCycle.into_mro_error(db, env));
                    }
                    seqs.push(base.mro(db, env, specialization).collect());
                }
                // A single parent's MRO can also supply the implicit Generic and object
                // at its end. In either case all C3 constraints already hold in that MRO.
                let one_parent_order = match resolved_bases.as_slice() {
                    [_] => true,
                    [base, ClassBase::Generic] if *base != ClassBase::Generic => {
                        seqs[1].ends_with(&seqs[2])
                    }
                    _ => false,
                };
                if one_parent_order {
                    let mut seen = FxHashSet::default();
                    seen.insert(ClassBase::Class(class).mro_identity(db));
                    if seqs[1]
                        .iter()
                        .all(|base| seen.insert(base.mro_identity(db)))
                    {
                        return Ok(std::mem::take(&mut seqs[1]).into_boxed_slice());
                    }
                }
                // The direct bases constrain their order. The preceding MROs already
                // supply each base with the specialization used for member lookup.
                seqs.push(resolved_bases.clone());

                if let Some(mro) = c3_merge(db, seqs) {
                    return Ok(mro.0.into_vec().into_iter().skip(1).collect());
                }

                // We now know that the MRO is unresolvable through the C3-merge algorithm.
                // The rest of this function is dedicated to figuring out the best error message
                // to report to the user.

                if class.has_pep_695_type_params(db)
                    && original_bases.iter().any(|base| {
                        matches!(
                            base,
                            Type::KnownInstance(KnownInstanceType::SubscriptedGeneric(_))
                                | Type::SpecialForm(SpecialFormType::Generic)
                        )
                    })
                {
                    return Err(StaticMroErrorKind::Pep695ClassWithGenericInheritance
                        .into_mro_error(db, env));
                }

                let mut duplicate_dynamic_bases = false;

                let duplicate_bases: Vec<DuplicateBaseError<'db>> = {
                    let mut base_to_indices =
                        FxIndexMap::<Type<'db>, (ClassBase<'db>, Vec<usize>)>::default();

                    // We need to iterate over `original_bases` here rather than `resolved_bases`
                    // so that we get the correct index of the duplicate bases if there were any
                    // (`resolved_bases` may be a longer list than `original_bases`!). However, we
                    // need to use the base's MRO identity rather than its inferred type as the key
                    // for the `base_to_indices` map so that a class such as
                    // `class Foo(Protocol[T], Protocol): ...` correctly causes us to emit a
                    // `duplicate-base` diagnostic (matching the runtime behaviour) rather than an
                    // `inconsistent-mro` diagnostic (which would be accurate -- but not nearly as
                    // precise!).
                    for (index, base) in original_bases.iter().enumerate() {
                        let Some(base) = ClassBase::try_from_explicit_base(
                            db,
                            env,
                            *base,
                            Some(ClassLiteral::Static(class_literal)),
                        ) else {
                            continue;
                        };
                        let (_, indices) = base_to_indices
                            .entry(base.mro_identity(db))
                            .or_insert_with(|| (base, Vec::new()));
                        indices.push(index);
                    }

                    let mut errors = vec![];

                    for (base, indices) in base_to_indices.into_values() {
                        let Some((first_index, later_indices)) = indices.split_first() else {
                            continue;
                        };
                        if later_indices.is_empty() {
                            continue;
                        }
                        match base {
                            ClassBase::Class(_)
                            | ClassBase::Generic
                            | ClassBase::Protocol
                            | ClassBase::TypedDict(_) => {
                                errors.push(DuplicateBaseError {
                                    duplicate_base: base,
                                    first_index: *first_index,
                                    later_indices: later_indices.iter().copied().collect(),
                                });
                            }
                            ClassBase::Any | ClassBase::Dynamic(_) | ClassBase::Divergent(_) => {
                                duplicate_dynamic_bases = true;
                            }
                        }
                    }

                    errors
                };

                if duplicate_bases.is_empty() {
                    if duplicate_dynamic_bases {
                        Ok(Box::new([ClassBase::unknown(), ClassBase::object(db, env)]))
                    } else {
                        Err(StaticMroErrorKind::UnresolvableMro {
                            bases_list: original_bases.iter().copied().collect(),
                            generic_index: check_generic_reorder_fixes_mro(
                                db,
                                env,
                                resolved_bases.as_slice(),
                                original_bases,
                            ),
                        }
                        .into_mro_error(db, env))
                    }
                } else {
                    Err(
                        StaticMroErrorKind::DuplicateBases(duplicate_bases.into_boxed_slice())
                            .into_mro_error(db, env),
                    )
                }
            }
        }
    }

    pub(super) fn from_error(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        class: ClassType<'db>,
    ) -> Self {
        Self::from([
            ClassBase::Class(class),
            ClassBase::unknown(),
            ClassBase::object(db, env),
        ])
    }

    /// Attempt to resolve the MRO of a dynamic class (created via `type(name, bases, dict)`).
    ///
    /// Uses C3 linearization when possible, returning an error if the MRO cannot be resolved.
    pub(super) fn of_dynamic_class(
        db: &'db dyn Db,
        dynamic: DynamicClassLiteral<'db>,
    ) -> Result<Self, DynamicMroError<'db>> {
        let env = &ProgramEnvironment::from_scope(dynamic.scope(db));
        let original_bases = dynamic.explicit_bases(db);

        // Convert Types to ClassBases, tracking any that fail conversion.
        let mut resolved_bases = Vec::with_capacity(original_bases.len());
        let mut invalid_bases = Vec::new();

        for (i, base_type) in original_bases.iter().enumerate() {
            match ClassBase::try_from_explicit_base(db, env, *base_type, None) {
                Some(class_base) => resolved_bases.push(class_base),
                None => invalid_bases.push((i, *base_type)),
            }
        }

        // If there are any invalid bases, return an error.
        if !invalid_bases.is_empty() {
            return Err(
                DynamicMroErrorKind::InvalidBases(invalid_bases.into_boxed_slice())
                    .into_error(db, env, dynamic),
            );
        }

        // Check if any bases are dynamic, like `Unknown` or `Any`.
        let has_dynamic_bases = resolved_bases
            .iter()
            .any(|base| matches!(base, ClassBase::Any | ClassBase::Dynamic(_)));

        let self_base = ClassBase::Class(ClassType::NonGeneric(dynamic.into()));

        // Handle empty bases case: MRO is just [self, object].
        if resolved_bases.is_empty() {
            return Ok(Self::from([self_base, ClassBase::object(db, env)]));
        }

        // Build MRO sequences and check for inheritance cycles.
        let mut seqs = vec![vec![self_base]];
        for base in &resolved_bases {
            if base.has_cyclic_mro(db) {
                return Err(DynamicMroErrorKind::InheritanceCycle.into_error(db, env, dynamic));
            }
            seqs.push(base.mro(db, env, None).collect());
        }
        seqs.push(resolved_bases.clone());

        // Try C3 merge.
        if let Some(mro) = c3_merge(db, seqs) {
            return Ok(mro);
        }

        // C3 merge failed. Figure out why and report the most specific error.

        // Check for duplicate bases (skip dynamic bases like `Unknown` or `Any`).
        let mut seen = FxHashSet::default();
        let mut duplicates = Vec::new();
        let mut has_duplicate_dynamic_bases = false;
        for base in &resolved_bases {
            if !seen.insert(base.mro_identity(db)) {
                if matches!(base, ClassBase::Any | ClassBase::Dynamic(_)) {
                    has_duplicate_dynamic_bases = true;
                } else {
                    duplicates.push(*base);
                }
            }
        }

        if !duplicates.is_empty() {
            return Err(
                DynamicMroErrorKind::DuplicateBases(duplicates.into_boxed_slice())
                    .into_error(db, env, dynamic),
            );
        }

        // No duplicate concrete bases. If there are dynamic bases, use fallback MRO.
        if has_dynamic_bases || has_duplicate_dynamic_bases {
            Ok(Self::dynamic_fallback(db, env, dynamic))
        } else {
            Err(DynamicMroErrorKind::UnresolvableMro.into_error(db, env, dynamic))
        }
    }

    /// Compute the MRO of a dynamic enum (created via the functional `Enum()`/`StrEnum()` API).
    ///
    /// Uses C3 linearization to correctly handle the optional `type=` mixin parameter.
    /// For example, `Enum("Http", {"OK": 200}, type=int)` is equivalent to
    /// `class Http(int, Enum)` at runtime, so the MRO must be C3-linearized from
    /// both bases to produce `[Http, int, Enum, object]`
    pub(super) fn of_dynamic_enum(
        db: &'db dyn Db,
        dynamic_enum: DynamicEnumLiteral<'db>,
    ) -> Result<Self, DynamicMroError<'db>> {
        let env = &ProgramEnvironment::from_scope(dynamic_enum.scope(db));
        let self_base = ClassBase::Class(ClassType::NonGeneric(dynamic_enum.into()));

        // Convert the functional enum bases (`type=` mixin first, enum base second)
        // into `ClassBase`s, skipping any invalid mixin that we already diagnosed
        // during call inference.
        let original_bases = dynamic_enum.explicit_bases(db);
        let mut resolved_bases: Vec<ClassBase<'db>> = Vec::with_capacity(original_bases.len());
        for base_type in original_bases.iter().copied() {
            if let Some(base) = ClassBase::try_from_explicit_base(db, env, base_type, None) {
                resolved_bases.push(base);
            }
        }

        // When C3 linearization fails (e.g. a bad `type=` mixin), we still need a
        // usable MRO for downstream type inference. Rather than falling back to the
        // generic `[self, Unknown, object]`, we chain the bases' MROs with
        // deduplication. This preserves type information from the known bases so that
        // member lookups can still find attributes from the mixin and enum base class.
        //
        // For example, if `Enum("Foo", ..., type=BadMixin)` fails C3, the fallback
        // produces `[Foo, BadMixin, ..., Enum, object]` (deduped), so lookups for
        // `Foo.some_method` can still resolve methods from `BadMixin` or `Enum`.
        // With `[Foo, Unknown, object]`, those lookups would silently return Unknown.
        //
        // This matches the `dynamic_fallback` approach used by `of_dynamic_class`.
        let fallback_mro = || {
            Self::fallback_from_bases(
                db,
                env,
                ClassType::NonGeneric(dynamic_enum.into()),
                resolved_bases.iter().copied(),
            )
        };

        // Standard C3 linearization: build sequences from each base's MRO, plus the
        // bases list itself, then merge. See `of_static_class` and `of_dynamic_class`
        // for the same pattern.
        let mut seqs = vec![vec![self_base]];
        for base in &resolved_bases {
            if base.has_cyclic_mro(db) {
                return Err(DynamicMroError {
                    kind: DynamicMroErrorKind::InheritanceCycle,
                    fallback_mro: fallback_mro(),
                });
            }
            seqs.push(base.mro(db, env, None).collect());
        }
        seqs.push(resolved_bases.clone());

        c3_merge(db, seqs).ok_or_else(|| DynamicMroError {
            kind: DynamicMroErrorKind::UnresolvableMro,
            fallback_mro: fallback_mro(),
        })
    }

    /// Compute a fallback MRO for a dynamic class when `of_dynamic_class` fails.
    ///
    /// Preserves known bases even when an invalid base must be replaced with `Unknown`.
    fn dynamic_fallback(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        dynamic: DynamicClassLiteral<'db>,
    ) -> Self {
        Self::fallback_from_bases(
            db,
            env,
            ClassType::NonGeneric(dynamic.into()),
            dynamic.explicit_bases(db).iter().map(|base_type| {
                ClassBase::try_from_explicit_base(db, env, *base_type, None)
                    .unwrap_or_else(ClassBase::unknown)
            }),
        )
    }

    /// Retain the first specialization of each class when C3 cannot determine a valid MRO.
    ///
    /// Visit the bases' MROs in order, but defer `object` until every other base has been added.
    /// This preserves known members while keeping class identities unique and `object` last,
    /// including when subclasses inherit this fallback MRO.
    fn fallback_from_bases(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        class: ClassType<'db>,
        bases: impl IntoIterator<Item = ClassBase<'db>>,
    ) -> Self {
        let self_base = ClassBase::Class(class);
        let object_base = ClassBase::object(db, env);
        let mut result = vec![self_base];
        let mut seen =
            FxHashSet::from_iter([self_base.mro_identity(db), object_base.mro_identity(db)]);
        for base in bases {
            for item in base.mro(db, env, None) {
                if seen.insert(item.mro_identity(db)) {
                    result.push(item);
                }
            }
        }
        result.push(object_base);
        Self::from(result)
    }
}

impl<'db, const N: usize> From<[ClassBase<'db>; N]> for Mro<'db> {
    fn from(value: [ClassBase<'db>; N]) -> Self {
        Self(Box::from(value))
    }
}

impl<'db> From<Vec<ClassBase<'db>>> for Mro<'db> {
    fn from(value: Vec<ClassBase<'db>>) -> Self {
        Self(value.into_boxed_slice())
    }
}

impl<'db> Deref for Mro<'db> {
    type Target = [ClassBase<'db>];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'db> FromIterator<ClassBase<'db>> for Mro<'db> {
    fn from_iter<T: IntoIterator<Item = ClassBase<'db>>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

/// Iterator that yields elements of a class's MRO.
///
/// We avoid materialising the *full* MRO unless it is actually necessary:
/// - Materialising the full MRO is expensive
/// - We need to do it for every class in the code that we're checking, as we need to make sure
///   that there are no class definitions in the code we're checking that would cause an
///   exception to be raised at runtime. But the same does *not* necessarily apply for every class
///   in third-party and stdlib dependencies: we never emit diagnostics about non-first-party code.
/// - However, we *do* need to resolve attribute accesses on classes/instances from
///   third-party and stdlib dependencies. That requires iterating over the MRO of third-party/stdlib
///   classes, but not necessarily the *whole* MRO: often just the first element is enough.
///   Luckily we know that for any class `X`, the first element of `X`'s MRO will always be `X` itself.
///   We can therefore avoid resolving the full MRO for many third-party/stdlib classes while still
///   being faithful to the runtime semantics.
///
/// Even for first-party code, where we will have to resolve the MRO for every class we encounter,
/// loading the cached MRO comes with a certain amount of overhead, so it's best to avoid calling the
/// Salsa-tracked [`StaticClassLiteral::try_mro_ancestors`] method unless it's absolutely necessary.
#[derive(Clone)]
pub(crate) struct MroIterator<'db> {
    db: &'db dyn Db,

    /// The class whose MRO we're iterating over
    class: ClassLiteral<'db>,

    /// The specialization to apply to each MRO element, if any
    specialization: Option<Specialization<'db>>,

    /// Whether or not we've already yielded the first element of the MRO
    first_element_yielded: bool,

    /// Iterator over all elements of the MRO except the first.
    ///
    /// The full MRO is expensive to materialize, so this field is `None`
    /// unless we actually *need* to iterate past the first element of the MRO,
    /// at which point it is lazily materialized.
    subsequent_elements: Option<std::slice::Iter<'db, ClassBase<'db>>>,
}

impl<'db> MroIterator<'db> {
    pub(super) fn new(
        db: &'db dyn Db,
        class: ClassLiteral<'db>,
        specialization: Option<Specialization<'db>>,
    ) -> Self {
        Self {
            db,
            class,
            specialization,
            first_element_yielded: false,
            subsequent_elements: None,
        }
    }

    fn first_element(&self) -> ClassBase<'db> {
        let db = self.db;
        match self.class {
            ClassLiteral::Static(literal) => {
                ClassBase::Class(literal.apply_optional_specialization(db, self.specialization))
            }
            ClassLiteral::Dynamic(literal) => {
                ClassBase::Class(ClassType::NonGeneric(literal.into()))
            }
            ClassLiteral::DynamicNamedTuple(literal) => {
                ClassBase::Class(ClassType::NonGeneric(literal.into()))
            }
            ClassLiteral::DynamicTypedDict(literal) => {
                ClassBase::Class(ClassType::NonGeneric(literal.into()))
            }
            ClassLiteral::DynamicEnum(literal) => {
                ClassBase::Class(ClassType::NonGeneric(literal.into()))
            }
        }
    }

    /// Materialize the full MRO of the class.
    /// Return an iterator over that MRO which skips the first element of the MRO.
    fn full_mro_except_first_element(&mut self) -> &mut std::slice::Iter<'db, ClassBase<'db>> {
        let db = self.db;
        self.subsequent_elements
            .get_or_insert_with(|| match self.class {
                ClassLiteral::Static(literal) => {
                    let specialization = self.specialization.map(|specialization| {
                        specialization.tuple_runtime_element_specialization(db)
                    });
                    literal
                        .try_mro_ancestors(db, specialization)
                        .unwrap_or_else(StaticMroError::fallback_ancestors)
                        .iter()
                }
                ClassLiteral::Dynamic(literal) => {
                    let mut full_mro_iter = match literal.try_mro(db) {
                        Ok(mro) => mro.iter(),
                        Err(error) => error.fallback_mro().iter(),
                    };
                    full_mro_iter.next();
                    full_mro_iter
                }
                ClassLiteral::DynamicNamedTuple(literal) => {
                    let mut full_mro_iter = literal.mro(db).iter();
                    full_mro_iter.next();
                    full_mro_iter
                }
                ClassLiteral::DynamicTypedDict(literal) => {
                    let mut full_mro_iter = literal.mro(db).iter();
                    full_mro_iter.next();
                    full_mro_iter
                }
                ClassLiteral::DynamicEnum(literal) => {
                    let mut full_mro_iter = match literal.try_mro(db) {
                        Ok(mro) => mro.iter(),
                        Err(error) => error.fallback_mro().iter(),
                    };
                    full_mro_iter.next();
                    full_mro_iter
                }
            })
    }
}

impl<'db> Iterator for MroIterator<'db> {
    type Item = ClassBase<'db>;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.first_element_yielded {
            self.first_element_yielded = true;
            return Some(self.first_element());
        }
        self.full_mro_except_first_element().next().copied()
    }
}

impl std::iter::FusedIterator for MroIterator<'_> {}

impl DoubleEndedIterator for MroIterator<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.full_mro_except_first_element()
            .next_back()
            .copied()
            .or_else(|| {
                if self.first_element_yielded {
                    None
                } else {
                    self.first_element_yielded = true;
                    Some(self.first_element())
                }
            })
    }
}

impl<'db> ClassType<'db> {
    /// Walk the bases that can match a nominal relation to `target`. The lazy first
    /// entry always has the source's origin, even when a bare class is specialized.
    pub(super) fn relation_bases(
        self,
        db: &'db dyn Db,
        target: ClassLiteral<'db>,
    ) -> impl Iterator<Item = ClassBase<'db>> {
        if self.class_literal(db) == target {
            return Either::Left(self.iter_mro(db));
        }
        Either::Right(self.proper_relation_bases(db).copied())
    }

    /// Whether we can rule out `target` as a direct or indirect base of `self`.
    ///
    /// ```python
    /// class Base[T]: ...
    /// class Child(Base[int]): ...
    /// class Other[T]: ...
    /// ```
    ///
    /// For `Child`, we cache `Base` as the origin of the MRO entry `Base[int]`.
    /// Passing `Other` returns `true`, ruling out every specialization of `Other`.
    /// Passing `Base` returns `false`, so a caller checking whether `Child` is a subtype
    /// of `Base[str]` still compares `Base[int]` with `Base[str]`.
    ///
    /// An unknown base could inherit from `target`, so we return `false` in that case.
    /// The lookup starts after `self` in the MRO. Before using it to reject a relation,
    /// callers must check that the source and target have different origins.
    pub(super) fn excludes_ancestor(
        self,
        db: &'db dyn Db,
        target: StaticClassLiteral<'db>,
    ) -> bool {
        #[salsa::tracked(returns(as_deref), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
        fn known_ancestor_origins<'db>(
            db: &'db dyn Db,
            source: ClassType<'db>,
        ) -> Option<Box<[StaticClassLiteral<'db>]>> {
            let bases = source.proper_relation_bases(db);
            let mut ancestors = Vec::with_capacity(bases.len());
            for base in bases {
                match base {
                    ClassBase::Class(class) => {
                        if let Some(literal) = class.static_class_literal(db) {
                            ancestors.push(literal);
                        }
                    }
                    ClassBase::Any | ClassBase::Dynamic(_) | ClassBase::Divergent(_) => {
                        return None;
                    }
                    ClassBase::Generic | ClassBase::Protocol | ClassBase::TypedDict(_) => {}
                }
            }
            // Only membership matters here. Sort the cached origins by Salsa ID for binary search.
            ancestors.sort_unstable_by_key(AsId::as_id);
            Some(ancestors.into_boxed_slice())
        }

        known_ancestor_origins(db, self).is_some_and(|ancestors| {
            ancestors
                .binary_search_by_key(&target.as_id(), AsId::as_id)
                .is_err()
        })
    }

    /// Iterate over the MRO after `self`. Reading the tail directly avoids computing a
    /// bare class's default specialization just to skip the first entry.
    pub(super) fn proper_relation_bases(
        self,
        db: &'db dyn Db,
    ) -> std::slice::Iter<'db, ClassBase<'db>> {
        match self {
            ClassType::NonGeneric(literal) => {
                literal.iter_mro(db).full_mro_except_first_element().clone()
            }
            ClassType::Generic(alias) => {
                let specialization = alias.specialization(db);
                // Only an unpacked TypeVarTuple needs a different specialization for its
                // bases. Otherwise the alias itself already keys the required MRO.
                let runtime = specialization.tuple_runtime_element_specialization(db);
                let ancestors = if runtime == specialization {
                    alias
                        .try_mro_ancestors(db)
                        .map(Box::as_ref)
                        .map_err(Box::as_ref)
                } else {
                    alias.origin(db).try_mro_ancestors(db, Some(runtime))
                };
                ancestors
                    .unwrap_or_else(StaticMroError::fallback_ancestors)
                    .iter()
            }
        }
    }
}

/// Boxed in cached MRO results so successful MROs do not reserve space for failure details.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct StaticMroError<'db> {
    kind: StaticMroErrorKind<'db>,
    // The iterator supplies the class itself. Computing its specialization during cycle
    // recovery can re-enter this query through a type parameter's default.
    fallback_ancestors: [ClassBase<'db>; 2],
}

impl<'db> StaticMroError<'db> {
    /// Construct an MRO error of kind `InheritanceCycle`.
    pub(super) fn cycle(db: &'db dyn Db, class: StaticClassLiteral<'db>) -> Self {
        let env = ProgramEnvironment::from_scope(class.body_scope(db));
        StaticMroErrorKind::InheritanceCycle.into_mro_error(db, &env)
    }

    pub(super) fn is_cycle(&self) -> bool {
        matches!(self.kind, StaticMroErrorKind::InheritanceCycle)
    }

    /// Return an [`StaticMroErrorKind`] variant describing why we could not resolve the MRO for this class.
    pub(super) fn reason(&self) -> &StaticMroErrorKind<'db> {
        &self.kind
    }

    /// Return the ancestors used for lookup when this class has an invalid MRO.
    pub(super) fn fallback_ancestors(&self) -> &[ClassBase<'db>] {
        &self.fallback_ancestors
    }
}

/// Possible ways in which attempting to resolve the MRO of a statically-defined class might fail.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) enum StaticMroErrorKind<'db> {
    /// The class inherits from one or more invalid bases.
    ///
    /// To avoid excessive complexity in our implementation,
    /// we only permit classes to inherit from class-literal types,
    /// `Todo`, `Unknown` or `Any`. Anything else results in us
    /// emitting a diagnostic.
    ///
    /// This variant records the indices and types of class bases
    /// that we deem to be invalid. The indices are the indices of nodes
    /// in the bases list of the class's [`StmtClassDef`](ruff_python_ast::StmtClassDef) node.
    /// Each index is the index of a node representing an invalid base.
    InvalidBases(Box<[(usize, Type<'db>)]>),

    /// The class has one or more duplicate bases.
    /// See [`DuplicateBaseError`] for more details.
    DuplicateBases(Box<[DuplicateBaseError<'db>]>),

    /// The class uses PEP-695 parameters and also inherits from `Generic[]`.
    Pep695ClassWithGenericInheritance,

    /// A cycle was encountered resolving the class' bases.
    InheritanceCycle,

    /// The MRO is otherwise unresolvable through the C3-merge algorithm.
    ///
    /// See [`c3_merge`] for more details.
    UnresolvableMro {
        bases_list: Box<[Type<'db>]>,
        /// If the error can be resolved by moving a `Generic[]` base
        /// to the end of the MRO, this field indicates the index of
        /// the `Generic[]` base. This allows us to provide an
        /// autofix when the diagnostic is emitted.
        generic_index: Option<usize>,
    },
}

impl<'db> StaticMroErrorKind<'db> {
    fn into_mro_error(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> StaticMroError<'db> {
        StaticMroError {
            kind: self,
            fallback_ancestors: [ClassBase::unknown(), ClassBase::object(db, env)],
        }
    }
}

/// Error recording the fact that a class definition was found to have duplicate bases.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct DuplicateBaseError<'db> {
    /// The base that is duplicated in the class's bases list.
    pub(super) duplicate_base: ClassBase<'db>,
    /// The index of the first occurrence of the base in the class's bases list.
    pub(super) first_index: usize,
    /// The indices of the base's later occurrences in the class's bases list.
    pub(super) later_indices: Box<[usize]>,
}

/// Implementation of the [C3-merge algorithm] for calculating a Python class's
/// [method resolution order].
///
/// [C3-merge algorithm]: https://docs.python.org/3/howto/mro.html#python-2-3-mro
/// [method resolution order]: https://docs.python.org/3/glossary.html#term-method-resolution-order
fn c3_merge<'db>(db: &'db dyn Db, sequences: Vec<Vec<ClassBase<'db>>>) -> Option<Mro<'db>> {
    // A class can be emitted once it is at the head of every sequence that contains it.
    // Count the occurrences that are still behind a head, using the runtime identity so
    // that different specializations of the same class share a count.
    struct Candidate<'db> {
        base: ClassBase<'db>,
        in_tails: usize,
    }

    let mut entries = FxIndexMap::default();
    let mut in_order = true;
    let mut sequences: Vec<_> = sequences
        .into_iter()
        .map(|sequence| {
            let mut next_index = 0;
            sequence
                .into_iter()
                .enumerate()
                .map(|(position, base)| {
                    let entry = entries.entry(base.mro_identity(db));
                    let index = entry.index();
                    in_order &= index >= next_index;
                    next_index = index + 1;
                    let entry = entry.or_insert(Candidate { base, in_tails: 0 });
                    entry.in_tails += usize::from(position != 0);
                    index
                })
                .collect::<Vec<_>>()
                .into_iter()
        })
        .collect();
    // If the order of first occurrence already respects every parent, each of its
    // entries is C3's leftmost eligible head when its turn comes.
    if in_order {
        return Some(entries.into_values().map(|entry| entry.base).collect());
    }
    let mut mro = Vec::with_capacity(entries.len());
    while mro.len() < entries.len() {
        let index = sequences.iter().find_map(|sequence| {
            let &head = sequence.as_slice().first()?;
            (entries[head].in_tails == 0).then_some(head)
        })?;
        // If two parents contribute the same class, the leftmost parent's specialization wins.
        mro.push(entries[index].base);
        for sequence in &mut sequences {
            if sequence.as_slice().first() == Some(&index) {
                sequence.next();
                if let Some(&next) = sequence.as_slice().first() {
                    entries[next].in_tails -= 1;
                }
            }
        }
    }
    Some(Mro::from(mro))
}

/// Determine if an `inconsistent-mro` error could be resolved by moving
/// a `Generic[]` base to the end of the bases list.
///
/// If so, this function will return `Some(i)`, where `i` is the index of
/// the `Generic[]` base. If not, this function will return `None`.
fn check_generic_reorder_fixes_mro<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    resolved_bases: &[ClassBase<'db>],
    original_bases: &[Type<'db>],
) -> Option<usize> {
    // Only attempt an autofix if `Generic[]` appears exactly once in the original bases list.
    let single_index = original_bases
        .iter()
        .enumerate()
        .filter_map(|(i, base)| {
            matches!(
                base,
                Type::KnownInstance(KnownInstanceType::SubscriptedGeneric(_))
            )
            .then_some(i)
        })
        .exactly_one()
        .ok()?;

    // This should always be true if the original bases list contains exactly one
    // subscripted `Generic`, but return `None` here just to be safe.
    if resolved_bases.get(single_index) != Some(&ClassBase::Generic) {
        return None;
    }

    let mut reordered = resolved_bases.to_vec();
    let generic = reordered.remove(single_index);
    reordered.push(generic);
    let mut seqs: Vec<Vec<ClassBase<'db>>> = Vec::with_capacity(reordered.len() + 1);
    for base in &reordered {
        if base.has_cyclic_mro(db) {
            return None;
        }
        seqs.push(base.mro(db, env, None).collect());
    }
    seqs.push(reordered);
    c3_merge(db, seqs)?;
    Some(single_index)
}

/// Error for dynamic class MRO computation with fallback MRO.
///
/// Separate from [`StaticMroError`] because dynamic classes can only have a subset of MRO errors.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct DynamicMroError<'db> {
    kind: DynamicMroErrorKind<'db>,
    fallback_mro: Mro<'db>,
}

impl<'db> DynamicMroError<'db> {
    /// Return the error kind describing why we could not resolve the MRO.
    pub(crate) fn reason(&self) -> &DynamicMroErrorKind<'db> {
        &self.kind
    }

    /// Return the fallback MRO to use for type inference.
    fn fallback_mro(&self) -> &Mro<'db> {
        &self.fallback_mro
    }
}

/// Error kinds for dynamic class MRO computation.
///
/// These mirror the relevant variants from `MroErrorKind` for static classes.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum DynamicMroErrorKind<'db> {
    /// The class inherits from one or more invalid bases.
    ///
    /// Similar to `StaticMroErrorKind::InvalidBases`, this records the indices
    /// and types of bases that could not be converted to valid class bases.
    InvalidBases(Box<[(usize, Type<'db>)]>),

    /// A cycle was encountered resolving the class' bases.
    InheritanceCycle,

    /// The class has duplicate bases in its bases tuple.
    DuplicateBases(Box<[ClassBase<'db>]>),

    /// The MRO is unresolvable through the C3-merge algorithm.
    UnresolvableMro,
}

impl<'db> DynamicMroErrorKind<'db> {
    fn into_error(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        class_literal: DynamicClassLiteral<'db>,
    ) -> DynamicMroError<'db> {
        DynamicMroError {
            kind: self,
            fallback_mro: Mro::dynamic_fallback(db, env, class_literal),
        }
    }
}
