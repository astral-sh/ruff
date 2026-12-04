use super::*;
use crate::db::tests::{TestDbBuilder, setup_db};
use crate::place::{global_symbol, typing_extensions_symbol, typing_symbol};
use crate::types::call::bind::CallableDescription;
use crate::types::set_theoretic::RecursivelyDefined;
use crate::types::type_alias::PEP695TypeAliasType;
use crate::types::typevar::TypeVarSet;
use crate::{Db, ProgramEnvironment};
use ruff_db::files::system_path_to_file;
use ruff_db::system::DbWithWritableSystem as _;
use ruff_db::testing::assert_function_query_was_not_run_by_name;
use ruff_python_ast as ast;
use ruff_python_ast::PythonVersion;
use salsa::plumbing::AsId;
use test_case::test_case;
use ty_python_core::program::Program;
use ty_python_core::{ProgramFile, TestProgramDb as _};

#[test]
fn member_lookup_result_size() {
    // Property diagnostics must not enlarge every cached member lookup.
    assert_eq!(
        size_of::<MemberLookupResult<'_>>(),
        size_of::<Result<PlaceAndQualifiers<'_>, MemberLookupError<'_>>>(),
    );
}

#[test]
fn sparse_and_shadowed_inherited_names_skip_base_pair_queries() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/example.py",
        "
        class Base:
            value: int
        class Mixin: ...
        class Child(Base, Mixin):
            value: int

        class Other:
            other: int
        class Sparse(Base, Mixin, Other): ...
        ",
    )?;
    let file = system_path_to_file(&db, "/src/example.py")?;
    let file = ProgramFile::new(&db, file, db.program_environment().program(&db));
    assert!(check_types(&db, file).is_empty());
    let events = db.take_salsa_events();
    assert_function_query_was_not_run_by_name(&db, "shared_inherited_names", None, &events);
    Ok(())
}

#[test]
fn property_deprecations_do_not_infer_accessor_signatures() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/accessors.py",
        r#"
        from typing_extensions import deprecated

        @deprecated("old getter")
        def getter(self: object) -> int: ...

        def setter(self: object, value: int) -> None: ...
        "#,
    )?;
    let accessor_ids = {
        let file = system_path_to_file(&db, "/src/accessors.py")?;
        let env = db.program_environment();
        let file = ProgramFile::new(&db, file, env.program(&db));
        let getter = global_symbol(&db, file, "getter").place.expect_type();
        let setter = global_symbol(&db, file, "setter").place.expect_type();
        let property = PropertyInstanceType::new(&db, Some(getter), Some(setter), None);
        let deprecations = Type::PropertyInstance(property)
            .property_deprecations(&db)
            .ok_or_else(|| anyhow::anyhow!("expected a deprecated getter"))?;
        assert_eq!(deprecations.functions(&db, ast::ExprContext::Load).len(), 1);
        assert_eq!(
            CallableDescription::from_overload(
                &db,
                deprecations.functions(&db, ast::ExprContext::Load)[0],
            )
            .name(),
            "getter"
        );
        assert!(
            deprecations
                .functions(&db, ast::ExprContext::Store)
                .is_empty()
        );

        let [Type::FunctionLiteral(getter), Type::FunctionLiteral(setter)] = [getter, setter]
        else {
            anyhow::bail!("expected accessor functions");
        };
        [getter.as_id(), setter.as_id()]
    };
    let events = db.take_salsa_events();
    for accessor in accessor_ids {
        assert_function_query_was_not_run_by_name(
            &db,
            "FunctionType < 'db >::literal_signature_",
            Some(accessor),
            &events,
        );
    }
    Ok(())
}

#[test]
fn bounded_intersection_preserves_late_union_elements() {
    let db = setup_db();
    let db = &db;
    let env = db.program_environment();
    let wide = UnionType::from_elements(db, &env, (1..=6).map(Type::int_literal));
    let narrow = UnionType::from_elements(db, &env, (5..=7).map(Type::int_literal));
    let expected = UnionType::from_elements(db, &env, (5..=6).map(Type::int_literal));

    // The first union exceeds the budget, but its last two elements survive the intersection.
    for elements in [[wide, narrow], [narrow, wide]] {
        assert_eq!(
            IntersectionType::bounded_from_elements(db, &env, elements),
            Some(expected)
        );
    }

    // A narrowing factor applies before union distribution even when it appears last.
    let literal = Type::int_literal(5);
    for elements in [
        [wide, narrow, literal],
        [narrow, wide, literal],
        [literal, wide, narrow],
    ] {
        assert_eq!(
            IntersectionType::bounded_from_elements(db, &env, elements),
            Some(literal)
        );
    }
}

#[test]
fn bounded_intersection_returns_none_when_budget_exhausted() {
    let db = setup_db();
    let db = &db;
    let env = db.program_environment();
    let wide = UnionType::from_elements(db, &env, (1..=6).map(Type::int_literal));

    // A single union requires no distribution and is returned exactly, regardless of its size.
    assert_eq!(
        IntersectionType::bounded_from_elements(db, &env, [wide]),
        Some(wide)
    );
    // Exceeding the budget must return `None`, not a partial intersection.
    assert_eq!(
        IntersectionType::bounded_from_elements(db, &env, [wide, wide]),
        None
    );
}

#[test]
fn bounded_intersection_limits_negated_alias_expansion() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented(
        "/src/aliases.py",
        r#"
        from typing import Literal
        from ty_extensions import Intersection, Not

        class A: ...
        class B: ...
        class C: ...
        class D: ...
        class E: ...
        class F: ...

        type First = Intersection[A, B]
        type Second = Intersection[C, D]
        type Third = Intersection[E, F]
        type Excluded = Not[int]
        type ExcludedLiteral = Not[Literal[5]]
        "#,
    )?;
    let db = &db;
    let env = db.program_environment();
    let file = system_path_to_file(db, "/src/aliases.py")?;
    let file = ProgramFile::new(db, file, env.program(db));
    let mut exclusions = Vec::new();
    for name in ["First", "Second", "Third"] {
        let ty = global_symbol(db, file, name).place.expect_type();
        let Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)) = ty else {
            anyhow::bail!("expected `{name}` to be a type alias");
        };
        exclusions.push(Type::TypeAlias(alias).negate(db, &env));
    }

    // De Morgan's law expands these negated intersections into a product of unions.
    assert!(IntersectionType::bounded_from_elements(db, &env, &exclusions[..2]).is_some());
    assert!(IntersectionType::bounded_from_elements(db, &env, &exclusions).is_none());

    // A narrowing factor prunes these alternatives before they can exhaust the budget,
    // regardless of where it appears among the negated aliases.
    let literal = Type::int_literal(5);
    for position in 0..=exclusions.len() {
        let mut elements = exclusions.clone();
        elements.insert(position, literal);
        assert_eq!(
            IntersectionType::bounded_from_elements(db, &env, elements),
            Some(literal)
        );
    }

    // Double negation of a literal is also a narrowing factor, not a disjunction.
    let excluded_literal = global_symbol(db, file, "ExcludedLiteral")
        .place
        .expect_type();
    let Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)) = excluded_literal else {
        anyhow::bail!("expected `ExcludedLiteral` to be a type alias");
    };
    exclusions.push(Type::TypeAlias(alias).negate(db, &env));
    assert_eq!(
        IntersectionType::bounded_from_elements(db, &env, exclusions),
        Some(Type::LiteralValue(LiteralValueType::unpromotable(5)))
    );

    // A double negation introduces no alternatives and must not consume the first-union exemption.
    let excluded = global_symbol(db, file, "Excluded").place.expect_type();
    let Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)) = excluded else {
        anyhow::bail!("expected `Excluded` to be a type alias");
    };
    let integer = Type::TypeAlias(alias).negate(db, &env);
    let wide = UnionType::from_elements(db, &env, (1..=6).map(Type::int_literal));
    for elements in [[integer, wide], [wide, integer]] {
        assert_eq!(
            IntersectionType::bounded_from_elements(db, &env, elements),
            Some(wide)
        );
    }
    Ok(())
}

/// Explicitly test for Python version <3.13 and >=3.13, to ensure that
/// the fallback to `typing_extensions` is working correctly.
/// See [`KnownClass::canonical_module`] for more information.
#[test_case(PythonVersion::PY312)]
#[test_case(PythonVersion::PY313)]
fn no_default_type_is_singleton(python_version: PythonVersion) {
    let db = TestDbBuilder::new()
        .with_python_version(python_version)
        .build()
        .unwrap();

    let env = db.program_environment();
    let no_default = KnownClass::NoDefaultType.to_instance(&db, &env);

    assert!(no_default.is_singleton(&db, &env));
}

#[test]
fn typing_vs_typeshed_no_default() {
    let db = TestDbBuilder::new()
        .with_python_version(PythonVersion::PY313)
        .build()
        .unwrap();

    let typing_no_default = typing_symbol(&db, &db.program_environment(), "NoDefault")
        .place
        .expect_type();
    let typing_extensions_no_default =
        typing_extensions_symbol(&db, &db.program_environment(), "NoDefault")
            .place
            .expect_type();

    assert_eq!(
        typing_no_default
            .display(&db, &db.program_environment())
            .to_string(),
        "NoDefault"
    );
    assert_eq!(
        typing_extensions_no_default
            .display(&db, &db.program_environment())
            .to_string(),
        "NoDefault"
    );
}

fn list_alias<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    argument: Type<'db>,
) -> GenericAlias<'db> {
    KnownClass::List
        .to_specialized_class_type(db, env, &[argument])
        .expect("`list` should accept one type argument")
        .into_generic_alias()
        .expect("a specialized `list` should be a generic alias")
}

fn oscillating_generic_alias_cycle_recover<'db>(
    db: &'db dyn Db,
    cycle: &salsa::Cycle,
    previous: &Type<'db>,
    current: Type<'db>,
    program: Program<'db>,
) -> Type<'db> {
    let env = ProgramEnvironment::from_program(program);
    current.cycle_normalized(db, &env, *previous, cycle)
}

#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, id, _, _| Type::divergent(id),
    cycle_fn=oscillating_generic_alias_cycle_recover,
)]
fn oscillating_generic_alias<'db>(db: &'db dyn Db, program: Program<'db>) -> Type<'db> {
    let env = ProgramEnvironment::from_program(program);
    let previous = oscillating_generic_alias(db, program);
    let argument = if let Type::GenericAlias(alias) = previous
        && alias.specialization(db).types(db) == [Type::unknown()]
    {
        KnownClass::Int.to_instance(db, &env)
    } else {
        Type::unknown()
    };

    list_alias(db, &env, argument).into()
}

#[test]
fn generic_alias_cycle_recovery_normalizes_same_origin_unknown_oscillation() {
    let db = setup_db();
    let Type::GenericAlias(alias) = oscillating_generic_alias(&db, db.program()) else {
        panic!("cycle recovery should preserve the generic alias");
    };

    assert_eq!(alias.specialization(&db).types(&db), &[Type::unknown()]);
}

#[test]
fn generic_alias_cycle_recovery_rejects_unsafe_merges() {
    let db = setup_db();
    let db = &db;
    let env = db.program_environment();
    let int = list_alias(db, &env, KnownClass::Int.to_instance(db, &env));
    let str = list_alias(db, &env, KnownClass::Str.to_instance(db, &env));
    assert!(str.merge_cycle_recovery(db, int).is_none());

    let generic_context = int.specialization(db).generic_context(db);
    let unknown_generic = Type::Dynamic(DynamicType::UnknownGeneric(generic_context));
    assert!(
        int.merge_cycle_recovery(db, list_alias(db, &env, unknown_generic))
            .is_none()
    );
}

/// All other tests also make sure that `Type::Todo` works as expected. This particular
/// test makes sure that we handle `Todo` types correctly, even if they originate from
/// different sources.
#[test]
fn todo_types() {
    let db = setup_db();
    let db = &db;
    let env = db.program_environment();

    let todo1 = todo_type!("1");
    let todo2 = todo_type!("2");

    let int = KnownClass::Int.to_instance(db, &env);

    assert!(int.is_assignable_to(db, &env, todo1));

    assert!(todo1.is_assignable_to(db, &env, int));

    // We lose information when combining several `Todo` types. This is an
    // acknowledged limitation of the current implementation. We cannot
    // easily store the meta information of several `Todo`s in a single
    // variant, as `TodoType` needs to implement `Copy`, meaning it can't
    // contain `Vec`/`Box`/etc., and can't be boxed itself.
    //
    // Lifting this restriction would require us to intern `TodoType` in
    // salsa, but that would mean we would have to pass in `db` everywhere.

    // A union of several `Todo` types collapses to a single `Todo` type:
    assert!(UnionType::from_elements(db, &env, [todo1, todo2]).is_todo());

    // And similar for intersection types:
    assert!(IntersectionType::from_elements(db, &env, [todo1, todo2]).is_todo());
    assert!(
        IntersectionBuilder::new(db, &env)
            .add_positive(todo1)
            .add_negative(todo2)
            .build()
            .is_todo()
    );
}

#[test]
fn unions_deduplicate_only_identical_divergent_markers() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let other = Type::divergent(salsa::plumbing::Id::from_bits(2));

    let both = UnionType::from_elements(db, &env, [div, other, div]);
    assert_eq!(both.expect_union().elements(db), [div, other]);
}

#[test]
fn unions_treat_materialized_divergent_markers_as_object_or_never() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let other = Type::divergent(salsa::plumbing::Id::from_bits(2));
    let top_div = div.top_materialization(db, &env);
    let bottom_div = div.bottom_materialization(db, &env);

    assert!(UnionType::from_elements(db, &env, [other, top_div]).is_object());
    assert_eq!(
        UnionType::from_elements(db, &env, [bottom_div, other]),
        other
    );
    assert_eq!(
        UnionType::from_elements(db, &env, [other, bottom_div]),
        other
    );
}

#[test]
fn materialization_makes_divergent_static_and_preserves_its_identity() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    assert!(div.is_dynamic());
    assert!(div.has_dynamic(db, &env));

    let visitor = ApplyTypeMappingVisitor::new(&env);
    let top_div = div.materialize(db, MaterializationKind::Top, &visitor);
    let bottom_div = div.materialize(db, MaterializationKind::Bottom, &visitor);
    assert_eq!(top_div, div.top_materialization(db, &env));
    assert_eq!(bottom_div, div.bottom_materialization(db, &env));
    assert!(top_div.is_divergent());
    assert!(bottom_div.is_divergent());
    assert!(!top_div.is_dynamic());
    assert!(!bottom_div.is_dynamic());
    assert!(!top_div.has_dynamic(db, &env));
    assert!(!bottom_div.has_dynamic(db, &env));
    assert!(top_div.is_object());
    assert!(!top_div.is_never());
    assert!(!bottom_div.is_object());
    assert!(bottom_div.is_never());
}

#[test]
fn negating_divergent_flips_only_its_materialization() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let top_div = div.top_materialization(db, &env);
    let bottom_div = div.bottom_materialization(db, &env);

    assert_eq!(top_div.negate(db, &env), bottom_div);
    assert_eq!(bottom_div.negate(db, &env), top_div);
    assert_eq!(
        IntersectionBuilder::new(db, &env).add_negative(div).build(),
        div
    );
    assert_eq!(
        IntersectionBuilder::new(db, &env)
            .add_negative(top_div)
            .build(),
        bottom_div
    );
    assert_eq!(
        IntersectionBuilder::new(db, &env)
            .add_negative(bottom_div)
            .build(),
        top_div
    );
}

#[test]
fn divergent_bounds_are_assignable_like_object_and_never() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let top_div = div.top_materialization(db, &env);
    let bottom_div = div.bottom_materialization(db, &env);
    let int = KnownClass::Int.to_instance(db, &env);

    assert!(int.is_assignable_to(db, &env, top_div));
    assert!(!top_div.is_assignable_to(db, &env, int));
    assert!(bottom_div.is_assignable_to(db, &env, int));
    assert!(!int.is_assignable_to(db, &env, bottom_div));
}

#[test]
fn top_divergent_supports_the_same_operations_as_object() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let top_div = div.top_materialization(db, &env);

    assert_eq!(
        top_div.member(db, &env, "__str__").place.expect_type(),
        Type::object()
            .member(db, &env, "__str__")
            .place
            .expect_type()
    );
    assert_eq!(
        top_div.member(db, &env, "__class__").place.expect_type(),
        Type::object().dunder_class(db, &env)
    );
    assert!(top_div.try_upcast_to_callable(db, &env).is_none());
    assert!(
        top_div
            .subscript(db, &env, Type::int_literal(0), ast::ExprContext::Load)
            .is_err()
    );
}

#[test]
fn recursive_normalization_recognizes_materialized_divergent_markers() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };
    let top_div = div.top_materialization(db, &env);
    let bottom_div = div.bottom_materialization(db, &env);

    assert_eq!(
        top_div.recursive_type_normalized_impl(db, &env, normalization, true),
        None
    );
    assert_eq!(
        bottom_div.recursive_type_normalized_impl(db, &env, normalization, true),
        None
    );
}

#[test]
fn unions_keep_divergent_alongside_unknown() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    // Losing the marker here would prevent ty from detecting a cycle in type inference.
    let union = UnionType::from_elements(db, &env, [Type::unknown(), div]);
    assert_eq!(union.display(db, &env).to_string(), "Unknown | Divergent");

    let union = UnionType::from_elements(db, &env, [div, Type::unknown()]);
    assert_eq!(union.display(db, &env).to_string(), "Divergent | Unknown");

    let union = UnionType::from_elements(db, &env, [div, Type::unknown(), todo_type!("1")]);
    assert_eq!(union.display(db, &env).to_string(), "Divergent | Unknown");
}

#[test]
fn divergent_is_neither_equivalent_to_nor_redundant_with_unknown() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    assert!(div.is_equivalent_to(db, &env, div));
    assert!(!div.is_equivalent_to(db, &env, Type::unknown()));
    assert!(!Type::unknown().is_equivalent_to(db, &env, div));
    assert!(!div.is_redundant_with(db, &env, Type::unknown()));
    assert!(!Type::unknown().is_redundant_with(db, &env, div));
}

#[test]
fn divergent_absorbs_other_dynamic_types_in_intersections() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    let divergent_intersection = IntersectionBuilder::new(db, &env)
        .add_positive(div)
        .add_positive(todo_type!("2"))
        .add_negative(todo_type!("3"))
        .build();
    assert_eq!(divergent_intersection, div);
    let divergent_intersection = IntersectionBuilder::new(db, &env)
        .add_positive(todo_type!("2"))
        .add_negative(todo_type!("3"))
        .add_positive(div)
        .build();
    assert_eq!(divergent_intersection, div);
}

#[test]
fn never_absorbs_divergent_in_intersections() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    let divergent_never_intersection = IntersectionBuilder::new(db, &env)
        .add_positive(div)
        .add_positive(Type::Never)
        .build();
    assert_eq!(divergent_never_intersection, Type::Never);
    let divergent_never_intersection = IntersectionBuilder::new(db, &env)
        .add_positive(Type::Never)
        .add_positive(div)
        .build();
    assert_eq!(divergent_never_intersection, Type::Never);

    let intersection = IntersectionType::from_elements(db, &env, [Type::Never, div]);
    assert_eq!(intersection.display(db, &env).to_string(), "Never");

    let intersection = IntersectionType::from_elements(db, &env, [div, Type::Never]);
    assert_eq!(intersection.display(db, &env).to_string(), "Never");
}

#[test]
fn object_absorbs_divergent_in_unions() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    // Even if the next iteration wraps the marker in a tuple, the union still
    // simplifies to `object`, so it is safe to drop the marker.
    let union = UnionType::from_elements(db, &env, [div, KnownClass::Object.to_instance(db, &env)]);
    assert_eq!(union.display(db, &env).to_string(), "object");

    let union = UnionType::from_elements(db, &env, [KnownClass::Object.to_instance(db, &env), div]);
    assert_eq!(union.display(db, &env).to_string(), "object");
}

#[test]
fn recursive_normalization_keeps_the_outer_list_around_divergent() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };

    let recursive = UnionType::from_elements(
        db,
        &env,
        [
            KnownClass::List.to_specialized_instance(db, &env, &[div]),
            Type::none(db, &env),
        ],
    );
    let nested_rec = KnownClass::List.to_specialized_instance(db, &env, &[recursive]);
    assert_eq!(
        nested_rec.display(db, &env).to_string(),
        "list[list[Divergent] | None]"
    );
    let normalized = nested_rec
        .recursive_type_normalized_impl(db, &env, normalization, false)
        .unwrap();
    assert_eq!(normalized.display(db, &env).to_string(), "list[Divergent]");
}

#[test]
fn recursive_normalization_preserves_shared_unions_from_other_cycles() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };
    let other = Type::divergent(salsa::plumbing::Id::from_bits(2));

    let list = |ty| KnownClass::List.to_specialized_instance(db, &env, &[ty]);
    let recursive = UnionType::from_elements(db, &env, [list(div), Type::none(db, &env)]);
    let shared = UnionType::from_elements(
        db,
        &env,
        [
            list(recursive),
            Type::heterogeneous_tuple(db, &env, [recursive]),
        ],
    );
    assert_eq!(
        shared.recursive_type_normalized_impl(db, &env, normalization, true),
        None
    );
    assert_eq!(
        shared.recursive_type_normalized_impl(
            db,
            &env,
            RecursiveTypeNormalization {
                replacement: other,
                is_cycle_marker: &|ty| ty.same_divergent_marker(other)
            },
            true
        ),
        Some(shared)
    );
}

#[test]
fn recursive_normalization_replaces_only_the_divergent_tuple_element() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };

    let int = KnownClass::Int.to_instance(db, &env);
    let str_type = KnownClass::Str.to_instance(db, &env);
    let tuple = |ty| {
        Type::heterogeneous_tuple(
            db,
            &env,
            [UnionType::from_elements(db, &env, [int, ty]), str_type],
        )
    };
    let recursive_tuple = tuple(tuple(div));
    let normalized = recursive_tuple
        .recursive_type_normalized_impl(db, &env, normalization, false)
        .unwrap();
    assert_eq!(
        normalized.display(db, &env).to_string(),
        "tuple[Divergent, str]"
    );
}

#[test]
fn recursive_normalization_replaces_only_the_divergent_dict_value() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };

    let int = KnownClass::Int.to_instance(db, &env);
    let str_type = KnownClass::Str.to_instance(db, &env);
    let dict = |ty| {
        KnownClass::Dict.to_specialized_instance(
            db,
            &env,
            &[str_type, UnionType::from_elements(db, &env, [int, ty])],
        )
    };
    let recursive_dict = dict(dict(div));
    let normalized = recursive_dict
        .recursive_type_normalized_impl(db, &env, normalization, false)
        .unwrap();
    assert_eq!(
        normalized.display(db, &env).to_string(),
        "dict[str, Divergent]"
    );
}

#[test]
fn divergent_satisfies_assignability_constraints_with_unknown_and_unions() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));

    let union = UnionType::from_elements(db, &env, [div, KnownClass::Int.to_instance(db, &env)]);
    for (source, target) in [(div, union), (div, Type::unknown()), (Type::unknown(), div)] {
        let when =
            source.when_constraint_set_assignable_to_owned(db, &env, target, TypeVarSet::All);
        assert!(when.query(|_builder, when| when.is_always_satisfied(db, &env, TypeVarSet::All)));
    }
}

#[test]
fn recursive_normalization_drops_divergent_from_a_top_level_union() {
    let db = &setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };

    let union = UnionType::from_elements(db, &env, [div, KnownClass::Int.to_instance(db, &env)]);
    assert_eq!(union.display(db, &env).to_string(), "Divergent | int");
    let normalized = union
        .recursive_type_normalized_impl(db, &env, normalization, false)
        .unwrap();
    assert_eq!(normalized.display(db, &env).to_string(), "int");
}

#[test]
fn pending_narrowing_intersections_are_order_independent() {
    let db = setup_db();
    let env = db.program_environment();
    let pending = Type::pending_narrowing();
    let recursive = Type::divergent(salsa::plumbing::Id::from_bits(1));

    for elements in [[pending, recursive], [recursive, pending]] {
        assert_eq!(
            IntersectionType::from_elements(&db, &env, elements),
            pending
        );
    }
    assert_eq!(
        IntersectionBuilder::new(&db, &env)
            .add_positive(recursive)
            .add_negative(pending)
            .build(),
        pending
    );
    assert_eq!(
        IntersectionBuilder::new(&db, &env)
            .add_negative(pending)
            .add_positive(recursive)
            .build(),
        pending
    );
}

#[test]
fn recursive_annotated_normalization() {
    let db = setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let normalization = RecursiveTypeNormalization {
        replacement: div,
        is_cycle_marker: &|ty| ty.same_divergent_marker(div),
    };
    let list_of = |ty| KnownClass::List.to_specialized_instance(&db, &env, &[ty]);
    let annotated =
        |ty| Type::KnownInstance(KnownInstanceType::Annotated(InternedType::new(&db, ty)));

    let recursive = annotated(div);
    assert_eq!(
        annotated(list_of(div)).recursive_type_normalized_impl(&db, &env, normalization, false),
        Some(recursive)
    );
    assert_eq!(
        annotated(list_of(list_of(div))).recursive_type_normalized_impl(
            &db,
            &env,
            normalization,
            false
        ),
        Some(recursive)
    );
    assert_eq!(
        annotated(recursive).recursive_type_normalized_impl(&db, &env, normalization, false),
        Some(recursive)
    );
    assert_eq!(
        annotated(list_of(div)).recursive_type_normalized_impl(&db, &env, normalization, true),
        None
    );
}

#[test]
fn recursive_normalization_retains_the_current_query_marker() {
    let db = setup_db();
    let env = db.program_environment();
    let own = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let foreign = Type::divergent(salsa::plumbing::Id::from_bits(2));
    let callable =
        |return_ty| Type::single_callable(&db, Signature::new(Parameters::empty(), return_ty));
    let expected = callable(own);
    let normalization = RecursiveTypeNormalization {
        replacement: own,
        is_cycle_marker: &|ty| ty.same_divergent_marker(own) || ty.same_divergent_marker(foreign),
    };
    let remaining = RecursiveTypeNormalization {
        replacement: own,
        is_cycle_marker: &|ty| ty.same_divergent_marker(own),
    };

    for return_ty in [
        foreign,
        UnionType::from_elements(&db, &env, [callable(own), foreign]),
        UnionType::from_elements(&db, &env, [foreign, callable(own)]),
    ] {
        let normalized =
            callable(return_ty).recursive_type_normalized_impl(&db, &env, normalization, false);
        assert_eq!(normalized, Some(expected));

        // Once the other query leaves the cycle, another recursive step still has a
        // back-reference to the surviving query, so it cannot grow another callable layer.
        assert_eq!(
            normalized.and_then(|normalized| {
                callable(normalized).recursive_type_normalized_impl(&db, &env, remaining, false)
            }),
            Some(expected)
        );
    }

    // A marker for a query outside the active cycle is an independent recursive value.
    assert_eq!(
        callable(foreign).recursive_type_normalized_impl(&db, &env, remaining, false),
        Some(callable(foreign))
    );

    let scalar = KnownClass::Int.to_instance(&db, &env);
    assert_eq!(
        UnionType::from_elements(&db, &env, [foreign, own, scalar]).recursive_type_normalized_impl(
            &db,
            &env,
            normalization,
            false
        ),
        Some(scalar)
    );
}

#[test]
fn recursive_annotated_relations() {
    let db = setup_db();
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let annotated =
        |ty| Type::KnownInstance(KnownInstanceType::Annotated(InternedType::new(&db, ty)));
    let recursive = annotated(div);
    let integer = annotated(KnownClass::Int.to_instance(&db, &env));
    let object = annotated(Type::object());

    for concrete in [integer, object, annotated(recursive)] {
        assert!(concrete.is_assignable_to(&db, &env, recursive));
        assert!(recursive.is_assignable_to(&db, &env, concrete));
        assert!(!concrete.is_subtype_of(&db, &env, recursive));
        assert!(!recursive.is_subtype_of(&db, &env, concrete));
        assert!(!concrete.is_disjoint_from(&db, &env, recursive));
        assert!(!recursive.is_disjoint_from(&db, &env, concrete));
    }
    assert!(!integer.is_assignable_to(&db, &env, object));
    assert!(!object.is_assignable_to(&db, &env, integer));
    assert!(integer.is_disjoint_from(&db, &env, object));
    assert!(object.is_disjoint_from(&db, &env, integer));
    assert!(!Type::int_literal(1).is_assignable_to(&db, &env, recursive));
    assert!(!recursive.is_assignable_to(&db, &env, KnownClass::Int.to_instance(&db, &env)));
}

#[test]
fn pending_narrowing_cycle_recovery_preserves_guarded_contributions() {
    let db = setup_db();
    let env = db.program_environment();
    let pending = Type::pending_narrowing();
    let recursive = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let int = KnownClass::Int.to_instance(&db, &env);
    let foreign = Type::divergent(salsa::plumbing::Id::from_bits(2));
    let is_cycle_marker = |ty: Type<'_>| ty.same_divergent_marker(recursive);
    let normalize =
        |ty| Type::pending_narrowing_normalized(ty, &db, &env, recursive, &is_cycle_marker);
    let list_of = |element| KnownClass::List.to_specialized_instance(&db, &env, &[element]);
    let callable_returning =
        |return_ty| Type::single_callable(&db, Signature::new(Parameters::empty(), return_ty));

    // A constructor must retain a recursive reference even when a union also contains a
    // resolved initializer. Otherwise, subsequent iterations can grow without a depth bound.
    let approximation = UnionType::from_elements(
        &db,
        &env,
        [
            pending,
            int,
            recursive,
            callable_returning(pending),
            foreign,
        ],
    );
    let normalized = normalize(approximation);
    assert_eq!(
        normalized,
        UnionType::from_elements(&db, &env, [int, callable_returning(recursive), foreign])
    );
    assert!(
        normalized
            .as_union()
            .is_some_and(|union| union.recursively_defined(&db) == RecursivelyDefined::No)
    );

    let unresolved = UnionType::from_elements(&db, &env, [pending, recursive]);
    assert_eq!(normalize(unresolved), pending);

    // Pending narrowing in an opaque bound invalidates the enclosing type argument.
    let pending_typevar = BoundTypeVarInstance::synthetic_self(
        &db,
        SelfTypeVarOrigin::ReceiverPlaceholder,
        pending,
        BindingContext::Synthetic(env.program(&db)),
    );
    assert_eq!(
        normalize(list_of(Type::TypeVar(pending_typevar))),
        list_of(recursive)
    );

    // Metadata not rewritten by recursive normalization must not retain pending narrowing.
    let typevar_object =
        Type::KnownInstance(KnownInstanceType::TypeVar(pending_typevar.typevar(&db)));
    assert_eq!(normalize(list_of(typevar_object)), recursive);
}

#[test]
fn pending_narrowing_cycle_recovery_checks_alias_arguments() -> anyhow::Result<()> {
    let mut db = setup_db();
    db.write_dedented("/src/aliases.py", "type Constant[T] = int")?;
    let env = db.program_environment();
    let file = system_path_to_file(&db, "/src/aliases.py")?;
    let file = ProgramFile::new(&db, file, env.program(&db));
    let pending = Type::pending_narrowing();
    let recursive = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let is_cycle_marker = |ty: Type<'_>| ty.same_divergent_marker(recursive);
    let normalize =
        |ty| Type::pending_narrowing_normalized(ty, &db, &env, recursive, &is_cycle_marker);
    let list_of = |element| KnownClass::List.to_specialized_instance(&db, &env, &[element]);

    // Stored arguments remain provisional even when the alias body does not use them.
    // An alias does not itself establish recursive structure, but an enclosing constructor does.
    let ty = global_symbol(&db, file, "Constant").place.expect_type();
    let Type::KnownInstance(KnownInstanceType::TypeAliasType(alias)) = ty else {
        anyhow::bail!("expected `Constant` to be a type alias");
    };
    let alias = Type::TypeAlias(
        alias.apply_specialization(&db, |context| context.repeat_specialization(&db, pending)),
    );
    assert_eq!(normalize(alias), pending);
    assert_eq!(normalize(list_of(alias)), list_of(recursive));
    Ok(())
}

#[test]
fn unrestricted_tuple_materialization_absorbs_divergent_approximations() {
    let db = setup_db();
    let db = &db;
    let env = db.program_environment();
    let div = Type::divergent(salsa::plumbing::Id::from_bits(1));
    let list_of = |tuple| KnownClass::List.to_specialized_instance(db, &env, &[tuple]);
    let approximation = |element| list_of(Type::heterogeneous_tuple(db, &env, [element]));
    let top = list_of(Type::homogeneous_tuple(db, &env, Type::any())).top_materialization(db, &env);

    // This fixed top absorbs every exact-tuple approximation, including a marker nested
    // more deeply in a later iteration. Removing the marker here therefore converges.
    let first = approximation(div);
    for candidate in [first, approximation(first)] {
        assert_eq!(UnionType::from_elements(db, &env, [candidate, top]), top);
        assert_eq!(UnionType::from_elements(db, &env, [top, candidate]), top);
    }

    // An unresolved marker is not itself an unrestricted gradual element type. Its
    // homogeneous tuple must not acquire the same family as `tuple[Any, ...]`.
    let divergent_top =
        list_of(Type::homogeneous_tuple(db, &env, div)).top_materialization(db, &env);
    let empty = list_of(Type::empty_tuple(db, &env));
    assert!(!empty.is_subtype_of(db, &env, divergent_top));
    assert!(!empty.is_redundant_with(db, &env, divergent_top));
}

#[test]
fn type_alias_variance() {
    use crate::db::tests::TestDb;
    use crate::place::global_symbol;

    fn get_type_alias<'db>(db: &'db TestDb, name: &str) -> PEP695TypeAliasType<'db> {
        let module = ruff_db::files::system_path_to_file(db, "/src/a.py").unwrap();
        let module = ProgramFile::new(db, module, db.program_environment().program(db));
        let ty = global_symbol(db, module, name).place.expect_type();
        let Type::KnownInstance(KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(
            type_alias,
        ))) = ty
        else {
            panic!("Expected `{name}` to be a type alias");
        };
        type_alias
    }
    fn get_bound_typevar_instance<'db>(
        db: &'db TestDb,
        type_alias: PEP695TypeAliasType<'db>,
    ) -> BoundTypeVarInstance<'db> {
        let generic_context = type_alias.generic_context(db).unwrap();
        generic_context.variables(db).next().unwrap()
    }

    fn get_bound_typevar<'db>(
        db: &'db TestDb,
        type_alias: PEP695TypeAliasType<'db>,
    ) -> BoundTypeVarIdentity<'db> {
        get_bound_typevar_instance(db, type_alias).identity(db)
    }

    fn assert_effective_variance<'db>(
        db: &'db TestDb,
        type_alias: PEP695TypeAliasType<'db>,
        expected: TypeVarVariance,
    ) {
        let typevar = get_bound_typevar_instance(db, type_alias);
        assert_eq!(typevar.variance(db), expected);
    }

    let mut db = setup_db();
    db.write_dedented(
        "/src/a.py",
        r#"
from typing import Callable, Concatenate

class Covariant[T]:
    def get(self) -> T:
        raise ValueError

class Contravariant[T]:
    def set(self, value: T):
        pass

class Invariant[T]:
    def get(self) -> T:
        raise ValueError
    def set(self, value: T):
        pass

class Bivariant[T]:
    pass

type CovariantAlias[T] = Covariant[T]
type ContravariantAlias[T] = Contravariant[T]
type InvariantAlias[T] = Invariant[T]
type BivariantAlias[T] = Bivariant[T]
type CovariantAliasAlias[T] = CovariantAlias[T]
type ContravariantAliasAlias[T] = ContravariantAlias[T]
type InvariantAliasAlias[T] = InvariantAlias[T]
type BivariantAliasAlias[T] = BivariantAlias[T]
type ParamSpecContravariantAlias[**P] = Callable[P, None]
type ParamSpecDefaultContravariantAlias[**P = [int, str]] = Callable[P, None]
type ParamSpecConcatenateAlias[**P] = Callable[Concatenate[int, P], None]
type ParamSpecBivariantAlias[**P] = int

type RecursiveAlias[T] = None | list[RecursiveAlias[T]]
type RecursiveAlias2[T] = None | list[T] | list[RecursiveAlias2[T]]
"#,
    )
    .unwrap();
    let db = &db;
    let env = db.program_environment();
    let covariant = get_type_alias(db, "CovariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(covariant))
            .variance_of(db, &env, get_bound_typevar(db, covariant))
            .evaluate(db),
        TypeVarVariance::Covariant
    );

    let contravariant = get_type_alias(db, "ContravariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(contravariant))
            .variance_of(db, &env, get_bound_typevar(db, contravariant))
            .evaluate(db),
        TypeVarVariance::Contravariant
    );

    let invariant = get_type_alias(db, "InvariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(invariant))
            .variance_of(db, &env, get_bound_typevar(db, invariant))
            .evaluate(db),
        TypeVarVariance::Invariant
    );

    let bivariant = get_type_alias(db, "BivariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(bivariant))
            .variance_of(db, &env, get_bound_typevar(db, bivariant))
            .evaluate(db),
        TypeVarVariance::Bivariant
    );

    let covariant_alias = get_type_alias(db, "CovariantAliasAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(covariant_alias))
            .variance_of(db, &env, get_bound_typevar(db, covariant_alias))
            .evaluate(db),
        TypeVarVariance::Covariant
    );

    let contravariant_alias = get_type_alias(db, "ContravariantAliasAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(contravariant_alias))
            .variance_of(db, &env, get_bound_typevar(db, contravariant_alias))
            .evaluate(db),
        TypeVarVariance::Contravariant
    );

    let invariant_alias = get_type_alias(db, "InvariantAliasAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(invariant_alias))
            .variance_of(db, &env, get_bound_typevar(db, invariant_alias))
            .evaluate(db),
        TypeVarVariance::Invariant
    );

    let bivariant_alias = get_type_alias(db, "BivariantAliasAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(bivariant_alias))
            .variance_of(db, &env, get_bound_typevar(db, bivariant_alias))
            .evaluate(db),
        TypeVarVariance::Bivariant
    );

    let paramspec_contravariant = get_type_alias(db, "ParamSpecContravariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(paramspec_contravariant))
            .variance_of(db, &env, get_bound_typevar(db, paramspec_contravariant))
            .evaluate(db),
        TypeVarVariance::Contravariant
    );

    let paramspec_default_contravariant = get_type_alias(db, "ParamSpecDefaultContravariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(paramspec_default_contravariant))
            .variance_of(
                db,
                &env,
                get_bound_typevar(db, paramspec_default_contravariant)
            )
            .evaluate(db),
        TypeVarVariance::Contravariant
    );

    let paramspec_concatenate = get_type_alias(db, "ParamSpecConcatenateAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(paramspec_concatenate))
            .variance_of(db, &env, get_bound_typevar(db, paramspec_concatenate))
            .evaluate(db),
        TypeVarVariance::Contravariant
    );

    let paramspec_bivariant = get_type_alias(db, "ParamSpecBivariantAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(paramspec_bivariant))
            .variance_of(db, &env, get_bound_typevar(db, paramspec_bivariant))
            .evaluate(db),
        TypeVarVariance::Bivariant
    );

    let recursive = get_type_alias(db, "RecursiveAlias");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(recursive))
            .variance_of(db, &env, get_bound_typevar(db, recursive))
            .evaluate(db),
        TypeVarVariance::Bivariant
    );

    let recursive2 = get_type_alias(db, "RecursiveAlias2");
    assert_eq!(
        KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(recursive2))
            .variance_of(db, &env, get_bound_typevar(db, recursive2))
            .evaluate(db),
        TypeVarVariance::Invariant
    );

    assert_effective_variance(db, covariant, TypeVarVariance::Covariant);
    assert_effective_variance(db, contravariant, TypeVarVariance::Contravariant);
    assert_effective_variance(db, invariant, TypeVarVariance::Invariant);
    assert_effective_variance(db, bivariant, TypeVarVariance::Covariant);
    assert_effective_variance(db, covariant_alias, TypeVarVariance::Covariant);
    assert_effective_variance(db, contravariant_alias, TypeVarVariance::Contravariant);
    assert_effective_variance(db, invariant_alias, TypeVarVariance::Invariant);
    assert_effective_variance(db, bivariant_alias, TypeVarVariance::Covariant);
    assert_effective_variance(db, paramspec_contravariant, TypeVarVariance::Contravariant);
    assert_effective_variance(
        db,
        paramspec_default_contravariant,
        TypeVarVariance::Contravariant,
    );
    assert_effective_variance(db, paramspec_concatenate, TypeVarVariance::Contravariant);
    assert_effective_variance(db, paramspec_bivariant, TypeVarVariance::Covariant);
    assert_effective_variance(db, recursive, TypeVarVariance::Covariant);
    assert_effective_variance(db, recursive2, TypeVarVariance::Invariant);

    let bivariant_typevar = get_bound_typevar_instance(db, bivariant);
    for polarity in [
        TypeVarVariance::Covariant,
        TypeVarVariance::Contravariant,
        TypeVarVariance::Invariant,
        TypeVarVariance::Bivariant,
    ] {
        assert_eq!(
            bivariant_typevar.variance_with_polarity(db, polarity),
            polarity
        );
    }
}

#[test]
fn eager_expansion() {
    use crate::db::tests::TestDb;
    use crate::place::global_symbol;

    fn get_type_alias<'db>(db: &'db TestDb, name: &str) -> Type<'db> {
        let module = ruff_db::files::system_path_to_file(db, "/src/a.py").unwrap();
        let module = ProgramFile::new(db, module, db.program_environment().program(db));
        let ty = global_symbol(db, module, name).place.expect_type();
        let Type::KnownInstance(KnownInstanceType::TypeAliasType(TypeAliasType::PEP695(
            type_alias,
        ))) = ty
        else {
            panic!("Expected `{name}` to be a type alias");
        };
        Type::TypeAlias(TypeAliasType::PEP695(type_alias))
    }

    let mut db = setup_db();
    db.write_dedented(
        "/src/a.py",
        r#"

type IntStr = int | str
type ListIntStr = list[IntStr]
type RecursiveList[T] = list[T | RecursiveList[T]]
type RecursiveIntList = RecursiveList[int]
type Itself = Itself
type A = B
type B = A
type G[T] = H[T]
type H[T] = G[T]
"#,
    )
    .unwrap();

    let int_str = get_type_alias(&db, "IntStr");
    assert_eq!(
        int_str
            .expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "int | str",
    );

    let list_int_str = get_type_alias(&db, "ListIntStr");
    assert_eq!(
        list_int_str
            .expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "list[int | str]",
    );

    let rec_list = get_type_alias(&db, "RecursiveList");
    assert_eq!(
        rec_list
            .expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "list[Divergent]",
    );

    let rec_int_list = get_type_alias(&db, "RecursiveIntList");
    assert_eq!(
        rec_int_list
            .expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "list[Divergent]",
    );

    let itself = get_type_alias(&db, "Itself");
    assert_eq!(
        itself
            .expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "Divergent",
    );

    let a = get_type_alias(&db, "A");
    assert_eq!(
        a.expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "Divergent",
    );

    let b = get_type_alias(&db, "B");
    assert_eq!(
        b.expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "Divergent",
    );

    let g = get_type_alias(&db, "G");
    assert_eq!(
        g.expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "Divergent",
    );

    let h = get_type_alias(&db, "H");
    assert_eq!(
        h.expand_eagerly(&db, &db.program_environment())
            .display(&db, &db.program_environment())
            .to_string(),
        "Divergent",
    );
}
