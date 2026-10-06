use crate::ProgramEnvironment;
use std::fmt::Write;

use crate::{
    Db, FxOrderSet,
    types::{
        ApplyTypeMappingVisitor, BindingContext, BoundTypeVarIdentity, BoundTypeVarInstance,
        DivergentFlags, GenericContext, KnownClass, KnownInstanceType, MaterializationKind,
        RecursiveType, Type, TypeContext, TypeMapping, TypeRecursionContext, TypingModule,
        UnionType, VarianceTerm,
        cyclic::CycleDetector,
        definition_expression_type,
        display::qualified_name_components_from_scope,
        factory_name_argument,
        generics::{
            AliasPolicy, ApplySpecialization, Specialization, bind_typevar,
            walk_specialization_types,
        },
        variance::{VarianceInferable, VarianceOrigin},
        visitor,
    },
};
use ty_python_core::{
    definition::{Definition, DefinitionKind},
    semantic_index,
};

use ruff_db::parsed::parsed_module;
use ruff_python_ast::name::Name;
use ruff_python_ast::{self as ast};

impl<'db> Type<'db> {
    /// Returns whether expanding aliases, unions, and intersections can return to the same alias
    /// without entering another type. For example, `type A = int | A` is invalid, but
    /// `type A = int | list[A]` is a valid recursive alias.
    pub(super) fn has_unguarded_alias_cycle(self, db: &'db dyn Db) -> bool {
        AliasCycleSummary::from_type(db, self, None).cycle.is_some()
    }
}

/// An alias's cycles and the type variables exposed outside containers and other enclosing types.
/// Only arguments substituted for these variables can introduce an unguarded cycle.
#[derive(Clone, Debug, Default, PartialEq, Eq, salsa::SalsaValue, get_size2::GetSize)]
pub(super) struct AliasCycleSummary<'db> {
    /// The divergent marker or unbound reference that closes an unguarded cycle.
    cycle: Option<Type<'db>>,
    typevars: Box<[BoundTypeVarInstance<'db>]>,
}

impl<'db> AliasCycleSummary<'db> {
    /// Inspect a body without specializing it; `scope` resolves variables in an open graph body.
    pub(super) fn from_type(
        db: &'db dyn Db,
        ty: Type<'db>,
        scope: Option<RecursiveType<'db>>,
    ) -> Self {
        let mut typevars = FxOrderSet::default();
        let cycle = Self::collect(db, ty, &mut typevars, scope);
        Self {
            cycle,
            typevars: typevars.into_iter().collect(),
        }
    }

    fn collect(
        db: &'db dyn Db,
        ty: Type<'db>,
        typevars: &mut FxOrderSet<BoundTypeVarInstance<'db>>,
        scope: Option<RecursiveType<'db>>,
    ) -> Option<Type<'db>> {
        match ty {
            Type::RecursiveVar(variable) => {
                let Some(scope) = scope else {
                    return Some(ty);
                };
                let recursive = scope.reference(db, variable);
                let summary = recursive.cycle_summary(db);
                summary.cycle.or_else(|| {
                    summary.collect_exposed_arguments(
                        db,
                        recursive.arguments(db),
                        typevars,
                        Some(scope),
                    )
                })
            }
            Type::TypeAlias(alias) => {
                // Inspect the definition independently of its arguments. Nested applications like
                // `Recursive[Recursive[int]]` can be finite even when `Recursive` has growing
                // recursive references beneath a container.
                let summary = alias.cycle_summary(db);
                if summary.cycle.is_some() {
                    return summary.cycle;
                }
                let specialization = alias.specialization(db).or_else(|| {
                    alias
                        .generic_context(db)
                        .map(|context| context.default_specialization(db, None))
                });

                summary.collect_exposed_arguments(db, specialization, typevars, scope)
            }
            Type::Recursive(recursive) => {
                let summary = recursive.cycle_summary(db);
                if summary.cycle.is_some() {
                    return summary.cycle;
                }
                summary.collect_exposed_arguments(db, recursive.arguments(db), typevars, scope)
            }
            Type::TypeVar(typevar) => {
                typevars.insert(typevar);
                None
            }
            Type::Union(union) => union
                .elements(db)
                .iter()
                .find_map(|&element| Self::collect(db, element, typevars, scope)),
            Type::Intersection(intersection) => intersection
                .positive(db)
                .iter()
                .chain(intersection.negative(db))
                .find_map(|&element| Self::collect(db, element, typevars, scope)),
            Type::Divergent(divergent)
                if divergent.flags.contains(DivergentFlags::FROM_TYPE_ALIAS) =>
            {
                Some(ty)
            }
            _ => None,
        }
    }

    /// Follow only arguments exposed outside containers in the completed constructor summary.
    fn collect_exposed_arguments(
        &self,
        db: &'db dyn Db,
        specialization: Option<Specialization<'db>>,
        typevars: &mut FxOrderSet<BoundTypeVarInstance<'db>>,
        scope: Option<RecursiveType<'db>>,
    ) -> Option<Type<'db>> {
        self.typevars.iter().find_map(|&typevar| {
            if let Some(argument) =
                specialization.and_then(|specialization| specialization.get(db, typevar))
                && argument != Type::TypeVar(typevar)
            {
                Self::collect(db, argument, typevars, scope)
            } else {
                typevars.insert(typevar);
                None
            }
        })
    }
}

/// Remove unguarded recursive edges while retaining the other union alternatives.
struct AliasCycleRecovery<'a, 'db> {
    env: &'a ProgramEnvironment<'db>,
    context: Option<&'a TypeRecursionContext<'db>>,
    cycle: Type<'db>,
    visitor: CycleDetector<'db, AliasCycleSummary<'db>, Type<'db>, Option<Type<'db>>, 1>,
}

impl<'db> AliasCycleRecovery<'_, 'db> {
    fn recover(&self, db: &'db dyn Db, ty: Type<'db>) -> Option<Type<'db>> {
        if ty == self.cycle {
            return None;
        }
        match ty {
            Type::TypeAlias(alias) => self.visitor.visit(db, ty, || {
                let value = alias.raw_value_type(db);
                let value = alias
                    .specialization_or_default(db)
                    .map_or(value, |specialization| {
                        apply_type_alias_specialization(db, value, specialization, self.context)
                    });
                self.recover(db, value)
            }),
            Type::Recursive(recursive) => self.visitor.visit(db, ty, || {
                self.recover(db, recursive.unfold(db, self.env).into_unfolded()?)
            }),
            Type::Union(union) => {
                let elements: Vec<_> = union
                    .elements(db)
                    .iter()
                    .filter_map(|&element| self.recover(db, element))
                    .collect();
                (!elements.is_empty())
                    .then(|| UnionType::from_elements_leave_aliases(db, self.env, elements))
            }
            _ => Some(ty),
        }
    }
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct PEP695TypeAliasType<'db> {
    #[returns(ref)]
    pub name: Name,

    #[returns(copy)]
    definition: Definition<'db>,

    #[returns(copy)]
    pub(super) specialization: Option<Specialization<'db>>,

    /// Keeps recursive references stable while their alias body is materialized lazily.
    #[returns(copy)]
    pub(super) materialization_kind: Option<MaterializationKind>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for PEP695TypeAliasType<'_> {}

fn walk_pep_695_type_alias<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    type_alias: PEP695TypeAliasType<'db>,
    visitor: &V,
) {
    visitor.visit_type(db, TypeAliasType::PEP695(type_alias).value_type(db));
}

#[salsa::tracked]
impl<'db> PEP695TypeAliasType<'db> {
    /// The alias at its declaration, without specialization or pending materialization.
    pub(super) fn unspecialized(self, db: &'db dyn Db) -> Self {
        if self.specialization(db).is_none() && self.materialization_kind(db).is_none() {
            return self;
        }
        Self::new(db, self.name(db), self.definition(db), None, None)
    }

    /// The RHS type of a PEP-695 style type alias with specialization applied.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, id, _, _| Type::divergent_alias(id),
        cycle_fn=|db: &'db dyn Db, cycle, previous: &Type<'db>, value: Type<'db>, alias: PEP695TypeAliasType<'db>| {
            let env = ProgramEnvironment::from_definition(alias.definition(db));
            value.cycle_normalized(db, &env, *previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size
    )]
    fn value_type(self, db: &'db dyn Db) -> Type<'db> {
        TypeAliasType::PEP695(self).specialized_value_type(db, None)
    }

    /// The RHS type of a PEP-695 style type alias with *no* specialization applied.
    /// Returns `Divergent` if the type alias is defined cyclically.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, id, _, _| Type::divergent_alias(id),
        cycle_fn=|db: &'db dyn Db, cycle, previous: &Type<'db>, value: Type<'db>, alias: PEP695TypeAliasType<'db>| {
            let env = ProgramEnvironment::from_definition(alias.definition(db));
            value.cycle_normalized(db, &env, *previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size
    )]
    pub(super) fn raw_value_type(self, db: &'db dyn Db) -> Type<'db> {
        let definition = self.definition(db);
        let DefinitionKind::TypeAlias(type_alias_stmt_node) = definition.kind(db) else {
            return Type::unknown();
        };
        let module = parsed_module(db, definition.python_file(db)).load(db);
        definition_expression_type(db, definition, &type_alias_stmt_node.node(&module).value)
    }

    fn apply_specialization(
        self,
        db: &'db dyn Db,
        f: impl FnOnce(GenericContext<'db>) -> Specialization<'db>,
    ) -> PEP695TypeAliasType<'db> {
        match self.generic_context(db) {
            None => self,

            Some(generic_context) => {
                // Note that at runtime, a specialized type alias is an instance of `typing.GenericAlias`.
                // However, the `GenericAlias` type in ty is heavily special cased to refer to specialized
                // class literals, so we instead represent specialized type aliases as instances of
                // `typing.TypeAliasType` internally, and pass the specialization through to the value type,
                // except when resolving to an instance of the type alias, or its display representation.
                let specialization = f(generic_context);
                PEP695TypeAliasType::new(
                    db,
                    self.name(db),
                    self.definition(db),
                    Some(specialization),
                    self.materialization_kind(db),
                )
            }
        }
    }

    #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
    pub(crate) fn generic_context(self, db: &'db dyn Db) -> Option<GenericContext<'db>> {
        let definition = self.definition(db);
        let DefinitionKind::TypeAlias(type_alias_stmt_node) = definition.kind(db) else {
            return None;
        };
        let parsed = parsed_module(db, definition.python_file(db)).load(db);
        let type_params = type_alias_stmt_node.node(&parsed).type_params.as_ref()?;
        let index = semantic_index(db, definition.program_file(db));
        GenericContext::from_type_params(db, index, definition, type_params)
    }
}

/// Find the `name` and `value` arguments to `TypeAliasType`. If either is supplied
/// twice, use the positional argument for error recovery.
pub(super) fn type_alias_arguments(arguments: &ast::Arguments) -> Option<(&ast::Expr, &ast::Expr)> {
    let name = factory_name_argument(arguments)?;
    let value = arguments.args.get(1).or_else(|| {
        arguments
            .find_keyword("value")
            .map(|keyword| &keyword.value)
    })?;
    Some((name, value))
}

/// A PEP 695 `types.TypeAliasType` created by manually calling the constructor.
///
/// The value type is computed lazily via [`ManualPEP695TypeAliasType::value_type()`]
/// to avoid cycle non-convergence for mutually recursive definitions.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct ManualPEP695TypeAliasType<'db> {
    #[returns(ref)]
    pub name: Name,
    #[returns(copy)]
    pub definition: Definition<'db>,

    #[returns(copy)]
    pub(super) typing_module: TypingModule,

    #[returns(copy)]
    pub(super) specialization: Option<Specialization<'db>>,

    /// Keeps recursive references stable while their alias body is materialized lazily.
    #[returns(copy)]
    pub(super) materialization_kind: Option<MaterializationKind>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for ManualPEP695TypeAliasType<'_> {}

fn walk_manual_pep_695_type_alias<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    type_alias: ManualPEP695TypeAliasType<'db>,
    visitor: &V,
) {
    visitor.visit_type(db, TypeAliasType::ManualPEP695(type_alias).value_type(db));
}

#[salsa::tracked]
impl<'db> ManualPEP695TypeAliasType<'db> {
    /// The value type of this manual type alias.
    ///
    /// Computed lazily from the definition with specialization applied.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, id, _, _| Type::divergent_alias(id),
        cycle_fn=|db: &'db dyn Db, cycle, previous: &Type<'db>, value: Type<'db>, alias: ManualPEP695TypeAliasType<'db>| {
            let env = ProgramEnvironment::from_definition(alias.definition(db));
            value.cycle_normalized(db, &env, *previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size
    )]
    fn value_type(self, db: &'db dyn Db) -> Type<'db> {
        TypeAliasType::ManualPEP695(self).specialized_value_type(db, None)
    }

    /// The value type of this manual type alias with no specialization applied.
    ///
    /// Computed lazily from the definition to avoid including the value in the interned
    /// struct's identity. Returns `Divergent` if the type alias is defined cyclically.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, id, _, _| Type::divergent_alias(id),
        cycle_fn=|db: &'db dyn Db, cycle, previous: &Type<'db>, value: Type<'db>, alias: ManualPEP695TypeAliasType<'db>| {
            let env = ProgramEnvironment::from_definition(alias.definition(db));
            value.cycle_normalized(db, &env, *previous, cycle)
        },
        heap_size=ruff_memory_usage::heap_size
    )]
    pub(crate) fn raw_value_type(self, db: &'db dyn Db) -> Type<'db> {
        let definition = self.definition(db);
        let module = parsed_module(db, definition.python_file(db)).load(db);
        let DefinitionKind::Assignment(assignment) = definition.kind(db) else {
            return Type::unknown();
        };
        let value_node = assignment.value(&module);
        let ast::Expr::Call(call) = value_node else {
            return Type::unknown();
        };
        let Some((_, value_arg)) = type_alias_arguments(&call.arguments) else {
            return Type::unknown();
        };
        definition_expression_type(db, definition, value_arg)
    }

    fn apply_specialization(
        self,
        db: &'db dyn Db,
        f: impl FnOnce(GenericContext<'db>) -> Specialization<'db>,
    ) -> Self {
        let Some(generic_context) = self.generic_context(db) else {
            return self;
        };

        Self::new(
            db,
            self.name(db),
            self.definition(db),
            self.typing_module(db),
            Some(f(generic_context)),
            self.materialization_kind(db),
        )
    }

    #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
    pub(crate) fn generic_context(self, db: &'db dyn Db) -> Option<GenericContext<'db>> {
        let definition = self.definition(db);
        let file = definition.program_file(db);
        let env = ProgramEnvironment::from_file(file);
        let module = parsed_module(db, file.python_file(db)).load(db);
        let DefinitionKind::Assignment(assignment) = definition.kind(db) else {
            return None;
        };
        let ast::Expr::Call(call) = assignment.value(&module) else {
            return None;
        };
        let type_params = call
            .arguments
            .find_argument_value("type_params", 2)?
            .as_tuple_expr()?;
        let index = semantic_index(db, file);

        let mut variables = FxOrderSet::default();
        for element in &type_params.elts {
            let typevar = match definition_expression_type(db, definition, element) {
                Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) => bind_typevar(
                    db,
                    index,
                    definition.file_scope(db),
                    Some(definition),
                    typevar,
                )?,
                _ => return None,
            };
            if typevar.binding_context(db) != BindingContext::Definition(definition) {
                return None;
            }
            variables.insert(typevar);
        }

        GenericContext::try_from_typevar_instances(db, &env, variables)
    }
}

fn apply_type_alias_specialization<'db>(
    db: &'db dyn Db,
    ty: Type<'db>,
    specialization: Specialization<'db>,
    recursion_context: Option<&TypeRecursionContext<'db>>,
) -> Type<'db> {
    let env = ProgramEnvironment::from_program(specialization.generic_context(db).program(db));
    let type_mapping = match specialization.materialization_kind(db) {
        None => TypeMapping::ApplySpecialization(ApplySpecialization::TypeAlias(specialization)),
        Some(materialization_kind) => TypeMapping::ApplySpecializationWithMaterialization {
            specialization: ApplySpecialization::TypeAlias(specialization),
            materialization_kind,
        },
    };

    ty.apply_type_mapping_impl(
        db,
        &type_mapping,
        TypeContext::default(),
        &ApplyTypeMappingVisitor::new(&env).with_recursion_context(recursion_context),
    )
}

/// Reuse the substitution for repeated references to the same specialized alias. Keeping the
/// inferred body in the key leaves its inference and unguarded cycle recovery in the caller.
#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, id, _, _, _| Type::divergent(id),
    cycle_fn=|db, cycle, previous: &Type<'db>, value: Type<'db>, specialization: Specialization<'db>, _| {
        let env = ProgramEnvironment::from_program(specialization.generic_context(db).program(db));
        value.cycle_normalized_impl(db, &env, *previous, cycle)
    },
    heap_size=ruff_memory_usage::heap_size
)]
fn specialize_alias_body<'db>(
    db: &'db dyn Db,
    specialization: Specialization<'db>,
    value: Type<'db>,
) -> Type<'db> {
    apply_type_alias_specialization(db, value, specialization, None)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub enum TypeAliasType<'db> {
    /// A type alias defined using the PEP 695 `type` statement.
    PEP695(PEP695TypeAliasType<'db>),
    /// A type alias defined by manually instantiating the PEP 695 `types.TypeAliasType`.
    ManualPEP695(ManualPEP695TypeAliasType<'db>),
}

/// Visit an alias's type arguments without evaluating its value.
/// This includes arguments for parameters that the alias's value does not use.
pub(super) fn walk_type_alias_arguments<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    type_alias: TypeAliasType<'db>,
    visitor: &V,
) {
    if let Some(specialization) = type_alias.specialization(db) {
        walk_specialization_types(db, specialization, visitor);
    }
}

pub(super) fn walk_type_alias_type<'db, V: visitor::TypeVisitor<'db> + ?Sized>(
    db: &'db dyn Db,
    type_alias: TypeAliasType<'db>,
    visitor: &V,
) {
    if !visitor.should_visit_lazy_type_attributes() {
        visitor.notify_skipped_lazy_type_attributes();
        return;
    }
    match type_alias {
        TypeAliasType::PEP695(type_alias) => {
            walk_pep_695_type_alias(db, type_alias, visitor);
        }
        TypeAliasType::ManualPEP695(type_alias) => {
            walk_manual_pep_695_type_alias(db, type_alias, visitor);
        }
    }
}

#[salsa::tracked]
impl<'db> TypeAliasType<'db> {
    /// Summarize an alias's raw definition once, sharing the result across references.
    /// Specializations reuse this summary and check their exposed arguments separately.
    fn cycle_summary(self, db: &'db dyn Db) -> &'db AliasCycleSummary<'db> {
        #[salsa::tracked(
            returns(ref),
            cycle_initial=|_, id, _, _, ()| AliasCycleSummary { cycle: Some(Type::divergent_alias(id)), ..AliasCycleSummary::default() },
            heap_size=ruff_memory_usage::heap_size
        )]
        fn cycle_summary<'db>(
            db: &'db dyn Db,
            alias: TypeAliasType<'db>,
            (): (),
        ) -> AliasCycleSummary<'db> {
            AliasCycleSummary::from_type(db, alias.raw_value_type(db), None)
        }

        cycle_summary(db, self.unspecialized(db), ())
    }

    pub(super) fn known_class(self, db: &'db dyn Db) -> KnownClass {
        match self {
            TypeAliasType::PEP695(_) => KnownClass::TypeAliasType,
            TypeAliasType::ManualPEP695(type_alias) => {
                type_alias.typing_module(db).type_alias_class()
            }
        }
    }

    pub(crate) fn name(self, db: &'db dyn Db) -> &'db str {
        match self {
            TypeAliasType::PEP695(type_alias) => type_alias.name(db),
            TypeAliasType::ManualPEP695(type_alias) => type_alias.name(db),
        }
    }

    pub(crate) fn definition(self, db: &'db dyn Db) -> Definition<'db> {
        match self {
            TypeAliasType::PEP695(type_alias) => type_alias.definition(db),
            TypeAliasType::ManualPEP695(type_alias) => type_alias.definition(db),
        }
    }

    pub fn value_type(self, db: &'db dyn Db) -> Type<'db> {
        if let Some(materialization_kind) = self.materialization_kind(db) {
            return self.materialized_value_type(db, materialization_kind);
        }

        match self {
            TypeAliasType::PEP695(type_alias) => type_alias.value_type(db),
            TypeAliasType::ManualPEP695(type_alias) => type_alias.value_type(db),
        }
    }

    /// Resolve this specialization while preserving the marker of an unguarded cycle.
    fn specialized_value_type(
        self,
        db: &'db dyn Db,
        context: Option<&TypeRecursionContext<'db>>,
    ) -> Type<'db> {
        if let Some(cycle) = AliasCycleSummary::from_type(db, Type::TypeAlias(self), None).cycle {
            let env = ProgramEnvironment::from_definition(self.definition(db));
            return AliasCycleRecovery {
                env: &env,
                context,
                cycle,
                visitor: CycleDetector::new(None),
            }
            .recover(db, Type::TypeAlias(self))
            .unwrap_or(cycle);
        }
        let value = self.raw_value_type(db);
        let Some(specialization) = self.specialization_or_default(db) else {
            return value;
        };
        match context {
            Some(context) => {
                apply_type_alias_specialization(db, value, specialization, Some(context))
            }
            None => specialize_alias_body(db, specialization, value),
        }
    }

    /// Resolve this alias while preserving active recursion guards.
    ///
    /// During meta-type projection, results can depend on which aliases or type variables are
    /// already being projected and must stay out of the materialization cache. The raw alias body
    /// is still inferred independently by Salsa. Other operations retain ordinary caching unless
    /// their recursion state also requires context-dependent expansion.
    pub(super) fn value_type_with_recursion(
        self,
        db: &'db dyn Db,
        context: Option<&TypeRecursionContext<'db>>,
    ) -> Type<'db> {
        let Some(context) = context.filter(|context| context.meta_type.is_active()) else {
            return self.value_type(db);
        };

        let alias = self.with_materialization_kind(db, None);
        let value_type = alias.specialized_value_type(db, Some(context));

        let Some(materialization_kind) = self.materialization_kind(db) else {
            return value_type;
        };
        let env = ProgramEnvironment::from_definition(alias.definition(db));
        value_type.materialize(
            db,
            materialization_kind,
            &ApplyTypeMappingVisitor::new(&env).with_recursion_context(Some(context)),
        )
    }

    /// Materialize the alias body lazily, keeping this alias as the recursive fallback.
    ///
    /// Comparing a recursive specialization with its materialization can request this same body
    /// before it has finished materializing. Returning the already-marked alias closes that cycle
    /// without losing its materialization polarity.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, _, _, alias: TypeAliasType<'db>, _| Type::TypeAlias(alias),
        heap_size=ruff_memory_usage::heap_size
    )]
    fn materialized_value_type(
        self,
        db: &'db dyn Db,
        materialization_kind: MaterializationKind,
    ) -> Type<'db> {
        let value_type = self.with_materialization_kind(db, None).value_type(db);
        let env = ProgramEnvironment::from_definition(self.definition(db));
        value_type.materialize(
            db,
            materialization_kind,
            &ApplyTypeMappingVisitor::new(&env),
        )
    }

    pub(crate) fn raw_value_type(self, db: &'db dyn Db) -> Type<'db> {
        match self {
            TypeAliasType::PEP695(type_alias) => type_alias.raw_value_type(db),
            TypeAliasType::ManualPEP695(type_alias) => type_alias.raw_value_type(db),
        }
    }

    /// Returns the alias without an applied specialization or pending materialization.
    pub(super) fn unspecialized(self, db: &'db dyn Db) -> Self {
        match self {
            TypeAliasType::PEP695(alias) => TypeAliasType::PEP695(alias.unspecialized(db)),
            TypeAliasType::ManualPEP695(alias) => {
                if alias.specialization(db).is_none() && alias.materialization_kind(db).is_none() {
                    return self;
                }
                TypeAliasType::ManualPEP695(ManualPEP695TypeAliasType::new(
                    db,
                    alias.name(db),
                    alias.definition(db),
                    alias.typing_module(db),
                    None,
                    None,
                ))
            }
        }
    }

    pub(super) fn materialization_kind(self, db: &'db dyn Db) -> Option<MaterializationKind> {
        match self {
            TypeAliasType::PEP695(alias) => alias.materialization_kind(db),
            TypeAliasType::ManualPEP695(alias) => alias.materialization_kind(db),
        }
    }

    fn with_materialization_kind(
        self,
        db: &'db dyn Db,
        materialization_kind: Option<MaterializationKind>,
    ) -> Self {
        if self.materialization_kind(db) == materialization_kind {
            return self;
        }

        match self {
            TypeAliasType::PEP695(alias) => TypeAliasType::PEP695(PEP695TypeAliasType::new(
                db,
                alias.name(db),
                alias.definition(db),
                alias.specialization(db),
                materialization_kind,
            )),
            TypeAliasType::ManualPEP695(alias) => {
                TypeAliasType::ManualPEP695(ManualPEP695TypeAliasType::new(
                    db,
                    alias.name(db),
                    alias.definition(db),
                    alias.typing_module(db),
                    alias.specialization(db),
                    materialization_kind,
                ))
            }
        }
    }

    pub(crate) fn as_pep_695_type_alias(self) -> Option<PEP695TypeAliasType<'db>> {
        match self {
            TypeAliasType::PEP695(type_alias) => Some(type_alias),
            TypeAliasType::ManualPEP695(_) => None,
        }
    }

    pub(crate) fn generic_context(self, db: &'db dyn Db) -> Option<GenericContext<'db>> {
        match self {
            TypeAliasType::PEP695(type_alias) => type_alias.generic_context(db),
            TypeAliasType::ManualPEP695(type_alias) => type_alias.generic_context(db),
        }
    }

    pub(crate) fn specialization(self, db: &'db dyn Db) -> Option<Specialization<'db>> {
        match self {
            TypeAliasType::PEP695(type_alias) => type_alias.specialization(db),
            TypeAliasType::ManualPEP695(type_alias) => type_alias.specialization(db),
        }
    }

    fn specialization_or_default(self, db: &'db dyn Db) -> Option<Specialization<'db>> {
        let context = self.generic_context(db)?;
        Some(
            self.specialization(db)
                .unwrap_or_else(|| context.default_specialization(db, None)),
        )
    }

    pub(super) const MAX_RECURSIVE_STEPS: usize = 8;

    /// Return a bounded specialization for recursive references and the original arguments.
    /// Keep fixed arguments and short permutations so that, for example, swapping `object` and
    /// `U` still simplifies their union to `object`. Generalizing the other arguments independently
    /// can overestimate dependencies, but avoids exploring unboundedly many specializations.
    pub(super) fn generalize_recursive_arguments(
        self,
        db: &'db dyn Db,
    ) -> Option<(Specialization<'db>, Specialization<'db>)> {
        let arguments = self.specialization_or_default(db)?;
        let recursive = self.recursive_specializations(db);
        if recursive.is_empty() {
            return None;
        }
        let context = arguments.generic_context(db);
        let env = ProgramEnvironment::from_definition(self.definition(db));
        let common_argument = |parameter| {
            let mut values = recursive
                .iter()
                .map(|reference| reference.and_then(|reference| reference.get(db, parameter)));
            let first = values.next()??;
            values.all(|value| value == Some(first)).then_some(first)
        };

        // Keep a permutation only when all recursive edges forward the same parameters.
        // Disjoint cycles can have an enormous joint period. Each distinct specialization
        // adds a nested query, so only retain parameters that return together in a few steps.
        let joint_period = |parameter, period| {
            let mut source = parameter;
            for steps in 1..=Self::MAX_RECURSIVE_STEPS {
                source = common_argument(source)?.as_typevar()?;
                if source == parameter && steps.is_multiple_of(period) {
                    return Some(steps);
                }
            }
            None
        };
        let mut period = 1;
        let types: Box<[_]> = context
            .variables(db)
            .zip(arguments.types(db))
            .map(|(parameter, &argument)| {
                if let Some(next_period) = joint_period(parameter, period) {
                    period = next_period;
                    return argument;
                }
                // Mixing forwarding and resets across edges can produce every subset of
                // reset arguments. Keep a reset only when every edge uses the same closed type.
                if common_argument(parameter) == Some(argument)
                    && !visitor::any_over_type_including_alias_arguments(
                        db,
                        &env,
                        argument,
                        Type::is_type_var,
                    )
                {
                    argument
                } else {
                    Type::TypeVar(parameter)
                }
            })
            .collect();
        let stable =
            Specialization::new(db, context, types, arguments.materialization_kind(db), None);
        (stable != arguments).then_some((stable, arguments))
    }

    /// Apply a mapping, retaining the alias's identity when its mapped body is unchanged.
    pub(super) fn apply_type_mapping_impl<'a>(
        self,
        db: &'db dyn Db,
        type_mapping: &TypeMapping<'a, 'db>,
        tcx: TypeContext<'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Type<'db> {
        let ty = Type::TypeAlias(self);
        match type_mapping {
            TypeMapping::ApplyRecursiveSubstitution(_)
            | TypeMapping::WidenRecursiveInference(_) => {
                Type::TypeAlias(self.map_stored_specialization(db, type_mapping, visitor))
            }
            TypeMapping::ApplySpecialization(ApplySpecialization::Single(
                ..,
                AliasPolicy::Preserve,
            )) => Type::TypeAlias(self.apply_specialization(db, |context| {
                self.specialization(db)
                    .unwrap_or_else(|| context.default_specialization(db, None))
                    .apply_type_mapping_impl(db, type_mapping, &[], visitor)
            })),
            TypeMapping::FreshenBoundTypeVars { .. } => {
                visitor.visit(db, ty, type_mapping, || {
                    // Stored arguments account for the alias's own parameters, but its
                    // definition can also capture outer typevars. Expand only when those
                    // captures change; changing arguments alone must retain the alias.
                    let raw = self.raw_value_type(db);
                    let previous = visitor.freshening_expanded_alias.get();
                    let mapped = raw.apply_type_mapping_impl(db, type_mapping, tcx, visitor);
                    // The raw value was only inspected for captures.
                    visitor.freshening_expanded_alias.set(previous);
                    if mapped == raw || mapped == ty {
                        Type::TypeAlias(self.map_stored_specialization(db, type_mapping, visitor))
                    } else {
                        visitor.freshening_expanded_alias.set(true);
                        self.value_type_with_recursion(db, visitor.recursion_context)
                            .apply_type_mapping_impl(db, type_mapping, tcx, visitor)
                    }
                })
            }
            TypeMapping::Materialize(_) if self.materialization_kind(db).is_some() => ty,
            TypeMapping::EagerExpansion if self.materialization_kind(db).is_some() => self
                .value_type_with_recursion(db, visitor.recursion_context)
                .expand_eagerly(db, visitor.env),
            // For EagerExpansion, expand the raw value type. This path relies on Salsa's cycle
            // detection rather than the visitor's cycle detection, because the visitor tracks
            // Type values and `RecursiveList` is different from `RecursiveList[T]`.
            TypeMapping::EagerExpansion => self.raw_value_type(db).expand_eagerly(db, visitor.env),
            // When specializing a generic type alias, instead of specializing the expanded type, the type alias itself is specialized.
            // Without this special handling, recursive type aliases would result in cycles, returning an unspecialized fallback type.
            TypeMapping::ApplySpecialization(specialization)
            | TypeMapping::ApplySpecializationWithMaterialization { specialization, .. }
                if let Some(mut current_specialization) = specialization.as_specialization(db) =>
            {
                if let TypeMapping::ApplySpecializationWithMaterialization {
                    materialization_kind,
                    ..
                } = type_mapping
                {
                    current_specialization = current_specialization
                        .with_materialization_kind(db, Some(*materialization_kind));
                }
                Type::TypeAlias(self.apply_specialization(db, |generic_context| {
                    self.specialization(db)
                        .unwrap_or_else(|| generic_context.default_specialization(db, None))
                        .apply_specialization_impl(
                            db,
                            current_specialization,
                            specialization.specialize_self_domain(),
                            visitor,
                        )
                }))
            }
            _ => {
                // IMPORTANT: All processing must happen inside a single visitor.visit() call so that if we encounter
                // this same TypeAlias again (e.g., in `type RecursiveT = int | tuple[RecursiveT, ...]`), the visitor
                // will detect the cycle and return the fallback value.
                visitor.visit(db, ty, type_mapping, || {
                    let mapped = self
                        .value_type_with_recursion(db, visitor.recursion_context)
                        .apply_type_mapping_impl(db, type_mapping, tcx, visitor);

                    // If the type mapping does not result in any change to this type alias, keep the
                    // alias node instead of eagerly expanding it. A recursive backedge also returns
                    // the alias itself, and fully static aliases must retain their original identity.
                    if mapped == ty
                        || self.value_type_with_recursion(db, visitor.recursion_context) == mapped
                    {
                        ty
                    } else if let TypeMapping::Materialize(materialization_kind) = type_mapping
                        && self.is_recursive(db)
                    {
                        Type::TypeAlias(
                            self.with_materialization_kind(db, Some(*materialization_kind)),
                        )
                    } else {
                        mapped
                    }
                })
            }
        }
    }

    /// Rewrite stored arguments without evaluating the alias's definition or defaults.
    pub(super) fn map_stored_specialization(
        self,
        db: &'db dyn Db,
        mapping: &TypeMapping<'_, 'db>,
        visitor: &ApplyTypeMappingVisitor<'_, 'db>,
    ) -> Self {
        let Some(specialization) = self.specialization(db) else {
            return self;
        };
        let mapped = specialization.apply_type_mapping_impl(db, mapping, &[], visitor);
        if mapped == specialization {
            return self;
        }
        match self {
            Self::PEP695(alias) => Self::PEP695(PEP695TypeAliasType::new(
                db,
                alias.name(db),
                alias.definition(db),
                Some(mapped),
                alias.materialization_kind(db),
            )),
            Self::ManualPEP695(alias) => Self::ManualPEP695(ManualPEP695TypeAliasType::new(
                db,
                alias.name(db),
                alias.definition(db),
                alias.typing_module(db),
                Some(mapped),
                alias.materialization_kind(db),
            )),
        }
    }

    pub(crate) fn apply_specialization(
        self,
        db: &'db dyn Db,
        f: impl FnOnce(GenericContext<'db>) -> Specialization<'db>,
    ) -> Self {
        match self {
            TypeAliasType::PEP695(type_alias) => {
                TypeAliasType::PEP695(type_alias.apply_specialization(db, f))
            }
            TypeAliasType::ManualPEP695(type_alias) => {
                TypeAliasType::ManualPEP695(type_alias.apply_specialization(db, f))
            }
        }
    }

    /// Returns a struct that can display the fully qualified name of this type alias.
    pub(crate) fn qualified_name(self, db: &'db dyn Db) -> QualifiedTypeAliasName<'db> {
        QualifiedTypeAliasName::new(db, self.definition(db), self.name(db))
    }
}

impl<'db> VarianceInferable<'db> for TypeAliasType<'db> {
    fn variance_of(
        self,
        db: &'db dyn Db,
        _: &ProgramEnvironment<'db>,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> VarianceTerm<'db> {
        VarianceTerm::variable(db, VarianceOrigin::TypeAlias(self), typevar)
    }
}

#[salsa::tracked]
impl<'db> TypeAliasType<'db> {
    /// Measure the alias's own parameters in its raw RHS, and external parameters through its
    /// specialization arguments. For `type Items[T] = list[T]`, querying `Items[int]` for its
    /// formal `T` still describes `list[T]`, not the specialized `list[int]`.
    #[salsa::tracked(
        returns(copy),
        cycle_initial=|_, _, _, _, _| VarianceTerm::BIVARIANT,
        heap_size=ruff_memory_usage::heap_size
    )]
    pub(in crate::types) fn variance_equation(
        self,
        db: &'db dyn Db,
        typevar: BoundTypeVarIdentity<'db>,
    ) -> VarianceTerm<'db> {
        let env = ProgramEnvironment::from_definition(self.definition(db));
        let Some(generic_context) = self.generic_context(db) else {
            return self.value_type(db).variance_of(db, &env, typevar);
        };

        // Applying specialization here can re-enter variance inference for the same alias.
        if generic_context
            .variables(db)
            .any(|alias_typevar| alias_typevar.identity(db) == typevar)
        {
            return self.raw_value_type(db).variance_of(db, &env, typevar);
        }

        let raw_value_type = self.raw_value_type(db);
        let specialization = self
            .specialization(db)
            .unwrap_or_else(|| generic_context.default_specialization(db, None));

        // For external typevars, variance flows through the specialization arguments. Expanding
        // the specialized alias body here can create ever-larger recursive alias applications.
        let variances = generic_context
            .variables(db)
            .zip(specialization.types(db))
            .map(|(alias_typevar, argument_ty)| {
                raw_value_type
                    .variance_of(db, &env, alias_typevar.identity(db))
                    .compose_thunk(db, || argument_ty.variance_of(db, &env, typevar))
            });
        VarianceTerm::join(db, variances)
    }
}

// N.B. It would be incorrect to derive `Eq`, `PartialEq`, or `Hash` for this struct,
// because two `QualifiedTypeAliasName` instances might refer to different type aliases but
// have the same components. You'd expect them to compare equal, but they'd compare
// unequal if `PartialEq`/`Eq` were naively derived.
#[derive(Clone, Copy)]
pub(crate) struct QualifiedTypeAliasName<'db> {
    db: &'db dyn Db,
    definition: Definition<'db>,
    name: &'db str,
}

impl<'db> QualifiedTypeAliasName<'db> {
    /// Qualify an alias name using the scope in which it was defined.
    pub(super) fn new(db: &'db dyn Db, definition: Definition<'db>, name: &'db str) -> Self {
        Self {
            db,
            definition,
            name,
        }
    }

    /// Returns the components of the qualified name of this type alias, excluding the alias itself.
    ///
    /// For example, calling this method on a type alias `D` inside a class `C` in module `a.b`
    /// would return `["a.b", "C"]`.
    pub(crate) fn components_excluding_self(&self) -> Vec<String> {
        qualified_name_components_from_scope(self.db, self.definition.scope_id(self.db))
    }
}

impl std::fmt::Display for QualifiedTypeAliasName<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for parent in self.components_excluding_self() {
            f.write_str(&parent)?;
            f.write_char('.')?;
        }
        f.write_str(self.name)
    }
}
