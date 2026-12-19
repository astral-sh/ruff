//! Routines and types to list all members present on a given type or in a given scope.
//!
//! These two concepts are closely related, since listing all members of a given
//! module-literal type requires listing all members in the module's scope, and
//! listing all members on a nominal-instance type or a class-literal type requires
//! listing all members in the class's body scope.

use std::cmp::Ordering;

use itertools::{Either, Itertools};
use ruff_python_ast::name::Name;
use rustc_hash::FxHashSet;

use crate::{
    Db,
    place::{
        Place, PlaceWithDefinition, imported_symbol, place_from_bindings, place_from_declarations,
    },
    reachability::ReachabilityConstraintsExtension,
    types::{
        ClassBase, ClassLiteral, KnownClass, ProgramEnvironment, StaticClassLiteral,
        SubclassOfInner, Type, TypeVarBoundOrConstraints, UnionType, class::CodeGeneratorKind,
        dedicated::django, function::FunctionType, infer_definition_types, may_exist_at_runtime,
    },
};
use ty_python_core::{
    ProgramFile, attribute_scopes, definition::Definition, global_scope, place_table,
    scope::ScopeId, semantic_index, use_def_map,
};

/// Iterate over all declarations and bindings that exist at the end
/// of the given scope.
pub(crate) fn all_end_of_scope_members<'db>(
    db: &'db dyn Db,
    scope_id: ScopeId<'db>,
) -> impl Iterator<Item = MemberWithDefinition<'db>> + 'db {
    end_of_scope_members_matching(db, scope_id, NameFilter::All)
}

fn end_of_scope_members_matching<'a, 'db: 'a>(
    db: &'db dyn Db,
    scope_id: ScopeId<'db>,
    filter: NameFilter<'a>,
) -> impl Iterator<Item = MemberWithDefinition<'db>> + 'a {
    let env = ProgramEnvironment::from_scope(scope_id);

    let use_def_map = use_def_map(db, scope_id);
    let table = place_table(db, scope_id);
    let bindings_ctx = env.clone();

    use_def_map
        .all_end_of_scope_symbol_declarations()
        .filter_map(move |(symbol_id, declarations)| {
            let symbol = table.symbol(symbol_id);
            if !filter.matches(symbol.name()) {
                return None;
            }
            let place_result = place_from_declarations(db, &env, declarations);
            let first_reachable_definition = place_result.first_declaration?;
            let ty = place_result
                .ignore_conflicting_declarations()
                .place
                .ignore_possibly_undefined()?;
            let member = Member {
                name: symbol.name().clone(),
                ty,
                is_type_check_only: false,
            };
            Some(MemberWithDefinition {
                member,
                first_reachable_definition,
            })
        })
        .chain(use_def_map.all_end_of_scope_symbol_bindings().filter_map(
            move |(symbol_id, bindings)| {
                let symbol = table.symbol(symbol_id);
                if !filter.matches(symbol.name()) {
                    return None;
                }
                let PlaceWithDefinition {
                    place,
                    first_definition,
                } = place_from_bindings(db, &bindings_ctx, bindings);

                let first_reachable_definition = first_definition?;
                let ty = place.ignore_possibly_undefined()?;

                let member = Member {
                    name: symbol.name().clone(),
                    ty,
                    is_type_check_only: false,
                };
                Some(MemberWithDefinition {
                    member,
                    first_reachable_definition,
                })
            },
        ))
}

/// Which names to resolve in a scope.
#[derive(Clone, Copy)]
pub(crate) enum MemberNames<'a> {
    All,
    Only(&'a [&'a str]),
}

/// Iterate over declarations and bindings for the requested names that are
/// reachable anywhere in the given scope.
pub(crate) fn reachable_members<'db>(
    db: &'db dyn Db,
    scope_id: ScopeId<'db>,
    names: MemberNames<'_>,
) -> impl Iterator<Item = MemberWithDefinition<'db>> {
    let env = ProgramEnvironment::from_scope(scope_id);

    let use_def_map = use_def_map(db, scope_id);
    let table = place_table(db, scope_id);

    let symbols = match names {
        MemberNames::Only(names) => Either::Left(names.iter().filter_map(move |name| {
            let id = table.symbol_id(name)?;
            Some((
                id,
                use_def_map.reachable_symbol_declarations(id),
                use_def_map.reachable_symbol_bindings(id),
            ))
        })),
        MemberNames::All => Either::Right(use_def_map.all_reachable_symbols()),
    };

    symbols
        .flat_map(move |(symbol_id, declarations, bindings)| {
            let symbol = table.symbol(symbol_id);

            let declaration_place_result = place_from_declarations(db, &env, declarations);
            let declaration =
                declaration_place_result
                    .first_declaration
                    .and_then(|first_reachable_definition| {
                        let ty = declaration_place_result
                            .ignore_conflicting_declarations()
                            .place
                            .ignore_possibly_undefined()?;
                        let member = Member {
                            name: symbol.name().clone(),
                            ty,
                            is_type_check_only: false,
                        };
                        Some(MemberWithDefinition {
                            member,
                            first_reachable_definition,
                        })
                    });

            let place_with_definition = place_from_bindings(db, &env, bindings);
            let binding =
                place_with_definition
                    .first_definition
                    .and_then(|first_reachable_definition| {
                        let ty = place_with_definition.place.ignore_possibly_undefined()?;
                        let member = Member {
                            name: symbol.name().clone(),
                            ty,
                            is_type_check_only: false,
                        };
                        Some(MemberWithDefinition {
                            member,
                            first_reachable_definition,
                        })
                    });

            [declaration, binding]
        })
        .flatten()
}

// `__init__`, `__repr__`, `__eq__`, `__ne__` and `__hash__` are always included via `object`,
// so we don't need to list them here.
const SYNTHETIC_DATACLASS_ATTRIBUTES: &[&str] = &[
    "__attrs_attrs__",
    "__attrs_init__",
    "__lt__",
    "__le__",
    "__gt__",
    "__ge__",
    "__replace__",
    "__setattr__",
    "__delattr__",
    "__slots__",
    "__weakref__",
    "__match_args__",
    "__dataclass_fields__",
    "__dataclass_params__",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemberAccess {
    Class,
    Instance,
}

/// Which member names to include when collecting attributes.
#[derive(Clone, Copy)]
pub(crate) enum NameFilter<'a> {
    All,
    Matching(&'a dyn Fn(&str) -> bool),
}

impl NameFilter<'_> {
    fn matches(self, name: &str) -> bool {
        match self {
            Self::All => true,
            Self::Matching(predicate) => predicate(name),
        }
    }
}

/// Collects the names and types of attributes that can be accessed on an object
/// of type `receiver`.
struct MemberCollector<'a, 'db> {
    db: &'db dyn Db,
    env: &'a ProgramEnvironment<'db>,
    receiver: Type<'db>,
    members: &'a mut FxHashSet<Member<'db>>,
    filter: NameFilter<'a>,
}

impl<'db> MemberCollector<'_, 'db> {
    /// Add members to the same set, using `receiver` for attribute lookups.
    /// For example, when following a type alias, we look up attributes on the aliased type.
    fn extend_with_type(&mut self, receiver: Type<'db>) {
        MemberCollector {
            db: self.db,
            env: self.env,
            receiver,
            members: self.members,
            filter: self.filter,
        }
        .collect();
    }

    fn collect(&mut self) {
        let db = self.db;
        let env = self.env;
        let ty = self.receiver;
        match ty {
            Type::RecursiveVar(_) => {
                unreachable!("semantic operation on an unbound recursive variable")
            }
            Type::Union(union) => {
                fn is_dynamic(db: &dyn Db, ty: Type<'_>) -> bool {
                    // We don't need to use recursion here because
                    // `Type` guarantees that unions/intersections
                    // are kept in DNF (i.e., they are flattened).
                    ty.is_dynamic()
                        || match ty {
                            Type::Intersection(intersection) => {
                                intersection.positive(db).iter().any(Type::is_dynamic)
                            }
                            _ => false,
                        }
                }

                let union = match union.filter(db, |&ty| !is_dynamic(db, ty)) {
                    Type::Union(union) => union,
                    ty => return self.extend_with_type(ty),
                };
                self.members.extend(
                    union
                        .elements(db)
                        .iter()
                        .map(|ty| all_members(db, env, *ty))
                        .reduce(|acc, members| acc.intersection(&members).cloned().collect())
                        .unwrap_or_default(),
                );
            }

            Type::Intersection(intersection) => {
                // Narrowing can leave a single source of members, as in `T & ~AlwaysFalsy`.
                let types = match intersection.iter_positive(db).exactly_one() {
                    Ok(ty) => return self.extend_with_type(ty),
                    Err(types) => types,
                };

                self.members.extend(
                    types
                        .map(|ty| all_members(db, env, ty))
                        .reduce(|acc, members| acc.union(&members).cloned().collect())
                        .unwrap_or_default(),
                );
            }

            Type::EnumComplement(complement) => {
                self.extend_with_type(complement.to_intersection(db, env));
            }

            Type::NominalInstance(instance) => {
                let class = instance.class(db, env).class_literal(db);
                // For dynamic classes, we can't enumerate instance members (requires body scope),
                // but we can still add synthetic members for dataclass-like classes.
                if let Some(static_class) = class.as_static() {
                    self.extend_with_instance_members(static_class);
                }
                self.extend_with_synthetic_members(class);
            }

            Type::NewTypeInstance(newtype) => {
                self.extend_with_type(newtype.concrete_base_type(db));
            }

            Type::ClassLiteral(class_literal) if class_literal.is_typed_dict(db) => {
                self.extend_with_type(KnownClass::TypedDictFallback.to_class_literal(db, env));
            }

            Type::GenericAlias(generic_alias) if generic_alias.is_typed_dict(db) => {
                self.extend_with_type(KnownClass::TypedDictFallback.to_class_literal(db, env));
            }

            Type::SubclassOf(subclass_of_type) if subclass_of_type.is_typed_dict(db, env) => {
                self.extend_with_type(KnownClass::TypedDictFallback.to_class_literal(db, env));
            }

            Type::ClassLiteral(class) => self.extend_with_class_object(class),
            Type::GenericAlias(alias) => self.extend_with_class_object(alias.origin(db).into()),

            Type::SubclassOf(subclass_of_type) => match subclass_of_type.subclass_of() {
                SubclassOfInner::Dynamic(_) => {
                    self.extend_with_type(KnownClass::Type.to_instance(db, env));
                }
                SubclassOfInner::Protocol(protocol) => {
                    if let Some(class_literal) = protocol
                        .class_origin(db)
                        .and_then(|origin| origin.static_class_literal(db))
                    {
                        self.extend_with_class_members(ClassLiteral::Static(class_literal));
                        self.extend_with_synthetic_members(ClassLiteral::Static(class_literal));
                    }
                    // A structural implementation can use any metaclass, so only members of
                    // `type` itself are guaranteed in addition to the protocol interface.
                    self.extend_with_type(KnownClass::Type.to_instance(db, env));
                }
                _ => {
                    if let Some(class_type) = subclass_of_type.subclass_of().into_class(db, env)
                        && let Some(class_literal) = class_type.static_class_literal(db)
                    {
                        let static_class = ClassLiteral::Static(class_literal);
                        self.extend_with_class_members(static_class);
                        self.extend_with_synthetic_members(static_class);
                        self.extend_with_metaclass_members(
                            class_type.inferred_metaclass(db).for_inheritance(db, env),
                        );
                    }
                }
            },

            Type::Dynamic(_)
            | Type::Divergent(_)
            | Type::Never
            | Type::AlwaysTruthy
            | Type::AlwaysFalsy
            | Type::TypeForm(_) => {
                self.extend_with_type(Type::object());
            }

            Type::TypeAlias(alias) => {
                self.extend_with_type(alias.value_type(db));
            }

            Type::Recursive(recursive) => {
                let unfolded = recursive.unfold(db, env).unwrap_or_else(Type::object);
                self.extend_with_type(unfolded);
            }

            Type::TypeVar(bound_typevar) => {
                match bound_typevar.require_bound_or_constraints(db, env) {
                    TypeVarBoundOrConstraints::UpperBound(bound) => {
                        self.extend_with_type(bound);
                    }
                    TypeVarBoundOrConstraints::Constraints(constraints) => {
                        let types: &[Type<'db>] = constraints.elements(db);
                        if let [ty] = types {
                            return self.extend_with_type(*ty);
                        }

                        self.members.extend(
                            types
                                .iter()
                                .map(|ty| all_members(db, env, *ty))
                                .reduce(|acc, members| {
                                    acc.intersection(&members).cloned().collect()
                                })
                                .unwrap_or_default(),
                        );
                    }
                }
            }

            Type::LiteralValue(_)
            | Type::PropertyInstance(_)
            | Type::SlotDescriptor(_)
            | Type::FunctionLiteral(_)
            | Type::BoundMethod(_)
            | Type::KnownBoundMethod(_)
            | Type::WrapperDescriptor(_)
            | Type::DataclassDecorator(_)
            | Type::DataclassTransformer(_)
            | Type::Callable(_)
            | Type::ProtocolInstance(_)
            | Type::SpecialForm(_)
            | Type::KnownInstance(_)
            | Type::BoundSuper(_)
            | Type::TypeIs(_)
            | Type::TypeGuard(_) => match ty.to_meta_type(db, env) {
                Type::ClassLiteral(class_literal) => {
                    self.extend_with_class_members(class_literal);
                }
                Type::SubclassOf(subclass_of) => {
                    if let Some(class) = subclass_of.subclass_of().into_class(db, env)
                        && let Some(class_literal) = class.static_class_literal(db)
                    {
                        self.extend_with_class_members(ClassLiteral::Static(class_literal));
                    }
                }
                Type::GenericAlias(generic_alias) => {
                    let class_literal = generic_alias.origin(db);
                    self.extend_with_class_members(ClassLiteral::Static(class_literal));
                }
                _ => {}
            },

            Type::TypedDict(_) => {
                if let Type::ClassLiteral(class_literal) = ty.to_meta_type(db, env) {
                    self.extend_with_class_members(class_literal);
                }

                if let Type::ClassLiteral(ClassLiteral::Static(class)) =
                    KnownClass::TypedDictFallback.to_class_literal(db, env)
                {
                    self.extend_with_instance_members(class);
                }
            }

            Type::ModuleLiteral(literal) => {
                let module = literal.module(db);
                // Looking up `__file__` on `types.ModuleType` will not give as precise a type
                // as we infer in type inference, but it's confusing if autocomplete etc.
                // shows a different type in the tooltip to the one inferred by the type checker.
                if self.filter.matches("__file__") {
                    let dunder_file_type = if module.file(db).is_some() {
                        KnownClass::Str.to_instance(db, env)
                    } else {
                        Type::none(db, env)
                    };
                    self.members.insert(Member {
                        name: Name::new_static("__file__"),
                        ty: dunder_file_type,
                        is_type_check_only: false,
                    });
                }

                self.extend_with_type(KnownClass::ModuleType.to_instance(db, env));

                let Some(file) = module.file(db) else {
                    return;
                };
                let program_file = ProgramFile::new(db, file, env.program(db));

                let module_scope = global_scope(db, program_file);
                let use_def_map = use_def_map(db, module_scope);
                let place_table = place_table(db, module_scope);

                for (symbol_id, _) in use_def_map.all_end_of_scope_symbol_declarations() {
                    let symbol_name = place_table.symbol(symbol_id).name();
                    if !self.filter.matches(symbol_name) {
                        continue;
                    }
                    let Place::Defined(defined) =
                        imported_symbol(db, env, Some(program_file), symbol_name, None).place
                    else {
                        continue;
                    };

                    self.members.insert(Member {
                        name: symbol_name.clone(),
                        ty: defined.ty,
                        is_type_check_only: defined
                            .provenance
                            .definition()
                            .is_some_and(|definition| !may_exist_at_runtime(db, definition)),
                    });
                }

                self.members
                    .extend(literal.available_submodule_attributes(db).filter_map(
                        |submodule_name| {
                            if !self.filter.matches(&submodule_name) {
                                return None;
                            }
                            let ty = literal
                                .member_lookup(db)
                                .resolve_submodule(db, &submodule_name)?;
                            let name = submodule_name.clone();
                            Some(Member {
                                name,
                                ty,
                                is_type_check_only: false,
                            })
                        },
                    ));
            }
        }
    }

    /// Add the members accessible on the class object itself, including inherited
    /// and synthesized members. Since the class is an instance of its metaclass,
    /// it also exposes members of the metaclass.
    fn extend_with_class_object(&mut self, class: ClassLiteral<'db>) {
        self.extend_with_class_members(class);
        self.extend_with_synthetic_members(class);
        self.extend_with_metaclass_members(class.metaclass(self.db));
    }

    /// Add members from `class_literal` (including following its
    /// parent classes).
    ///
    /// `self.receiver` should be the original type that we're adding members for.
    /// For example, in:
    ///
    /// ```text
    /// class Meta(type):
    ///     @property
    ///     def meta_attr(self) -> int:
    ///         return 0
    ///
    /// class C(metaclass=Meta): ...
    ///
    /// C.<CURSOR>
    /// ```
    ///
    /// then `class_literal` might be `Meta`, but `self.receiver` should be the
    /// type of `C`. This ensures that the descriptor protocol is
    /// correctly used (or not used) to get the type of each member of
    /// `C`.
    fn extend_with_class_members(&mut self, class_literal: ClassLiteral<'db>) {
        self.extend_with_mro_members(class_literal, MemberAccess::Class);
    }

    fn extend_with_instance_members(&mut self, class_literal: StaticClassLiteral<'db>) {
        self.extend_with_mro_members(class_literal.into(), MemberAccess::Instance);
    }

    fn extend_with_mro_members(&mut self, class_literal: ClassLiteral<'db>, access: MemberAccess) {
        let db = self.db;
        for parent in class_literal
            .iter_mro(db)
            .filter_map(ClassBase::into_class)
            .filter_map(|class| class.static_class_literal(db))
        {
            self.extend_with_slot_members(parent);

            if matches!(access, MemberAccess::Instance) {
                self.extend_with_instance_attributes(parent);
            }

            let parent_scope = parent.body_scope(db);
            for memberdef in end_of_scope_members_matching(db, parent_scope, self.filter) {
                self.insert_if_defined(memberdef.member.name, memberdef.member.is_type_check_only);
            }

            // Only check for synthesized Django members if we encounter
            // `django.db.models.Model` as a base class. This avoids an extra
            // MRO traversal for non-Django classes.
            if parent.is_known(db, KnownClass::DjangoModel) {
                for name in django::synthesized_member_names(db, self.env, self.receiver) {
                    self.add_candidate(name);
                }
            }
        }
    }

    /// Includes slot descriptors that are generated outside the class-body symbol table.
    ///
    /// ```python
    /// class Example:
    ///     __slots__ = ("value",)
    /// ```
    ///
    /// Both `Example` and `Example()` expose `value` even without an explicit attribute binding.
    fn extend_with_slot_members(&mut self, class_literal: StaticClassLiteral<'db>) {
        let db = self.db;
        let Some(slots) = class_literal.slot_names(db) else {
            return;
        };

        for name in slots {
            self.add_candidate(name.clone());
        }
    }

    /// Extend a class object's members with members set by its metaclass.
    ///
    /// A static metaclass can also assign attributes onto the class objects that it creates,
    /// so those implicit instance members are available on the class object as well.
    fn extend_with_metaclass_members(&mut self, metaclass: Type<'db>) {
        let db = self.db;
        let Some(metaclass) = metaclass.to_class_type(db) else {
            return;
        };

        let metaclass = metaclass.class_literal(db);
        self.extend_with_class_members(metaclass);
        if let Some(metaclass) = metaclass.as_static() {
            self.extend_with_instance_members(metaclass);
        }
    }

    /// Add attributes assigned on instances in method bodies.
    fn extend_with_instance_attributes(&mut self, class_literal: StaticClassLiteral<'db>) {
        let db = self.db;
        let class_body_scope = class_literal.body_scope(db);
        let program_file = class_body_scope.program_file(db);
        let index = semantic_index(db, program_file);

        for function_scope_id in attribute_scopes(db, class_body_scope) {
            for place_expr in index.place_table(function_scope_id).members() {
                let Some(name) = place_expr.as_instance_attribute() else {
                    continue;
                };
                self.add_candidate(name);
            }
        }
    }

    fn extend_with_synthetic_members(&mut self, class_literal: ClassLiteral<'db>) {
        let db = self.db;
        match CodeGeneratorKind::from_class(db, class_literal) {
            Some(CodeGeneratorKind::NamedTuple) => {
                if self.receiver.is_nominal_instance() {
                    self.extend_with_type(KnownClass::NamedTupleFallback.to_instance(db, self.env));
                } else {
                    self.extend_with_type(
                        KnownClass::NamedTupleFallback.to_class_literal(db, self.env),
                    );
                }
            }
            Some(CodeGeneratorKind::TypedDict) => {}
            Some(kind @ (CodeGeneratorKind::DataclassLike(_) | CodeGeneratorKind::Pydantic(_))) => {
                let synthetic_attributes: &[&str] = if kind.is_pydantic() {
                    &["__replace__"]
                } else {
                    SYNTHETIC_DATACLASS_ATTRIBUTES
                };

                for &attr in synthetic_attributes {
                    self.add_candidate(Name::new_static(attr));
                }
            }
            None => {}
        }
    }

    fn add_candidate(&mut self, name: impl AsRef<str> + Into<Name>) {
        if self.filter.matches(name.as_ref()) {
            self.insert_if_defined(name, false);
        }
    }

    /// Look up a name that has already passed the filter.
    fn insert_if_defined(&mut self, name: impl AsRef<str> + Into<Name>, is_type_check_only: bool) {
        let result = self.receiver.member(self.db, self.env, name.as_ref());
        if let Some(ty) = result.place.ignore_possibly_undefined() {
            self.members.insert(Member {
                name: name.into(),
                ty,
                is_type_check_only,
            });
        }
    }
}

/// A member of a type or scope, with the first reachable definition of that member.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MemberWithDefinition<'db> {
    pub(crate) member: Member<'db>,
    pub(crate) first_reachable_definition: Definition<'db>,
}

/// A member of a type or scope.
///
/// In the context of the `all_members` routine, this represents
/// a single item in (ideally) the list returned by `dir(object)`.
///
/// The equality, comparison and hashing traits implemented for
/// this type are done so by taking only the name into account. At
/// present, this is because we assume the name is enough to uniquely
/// identify each attribute on an object. This is perhaps complicated
/// by overloads, but they only get represented by one member for
/// now. Moreover, it is convenient to be able to sort collections of
/// members, and a [`Type`] currently (as of 2025-07-09) has no way to do
/// ordered comparisons.
///
/// The `name` and `ty` fields are deliberately public so that third-party
/// users of this crate can read the members returned by [`all_members`].
#[derive(Clone, Debug)]
pub struct Member<'db> {
    pub name: Name,
    pub ty: Type<'db>,
    /// Whether this member is known to exist only during type checking.
    pub(crate) is_type_check_only: bool,
}

impl<'db> Member<'db> {
    /// Pairs source methods with the alternatives that remain in this member's exposed type.
    ///
    /// Keeping definitions separate lets callers apply exclusions without exempting other
    /// definitions of the same name. Alternatives absorbed by a wider type, such as `object`,
    /// no longer contribute a method signature.
    pub(super) fn local_function_bindings(
        &self,
        db: &'db dyn Db,
        scope: ScopeId<'db>,
    ) -> impl Iterator<Item = (FunctionType<'db>, Type<'db>)> {
        let env = ProgramEnvironment::from_scope(scope);
        let functions = self.local_functions(db, scope);
        let retained = self.local_functions_from_type(db, scope);
        let exposed = self.ty;
        functions
            .into_iter()
            .chain(retained)
            .unique()
            .filter_map(move |function| {
                let definition = function.definition(db);
                let binding = infer_definition_types(db, definition)
                    .binding_type(definition)
                    .resolve_type_alias(db);
                let exposed_union = exposed.as_union_like(db);
                let exposed_alternatives = exposed_union
                    .map_or(std::slice::from_ref(&exposed), |union| union.elements(db));
                let binding_union = binding.as_union_like(db);
                let binding_alternatives = binding_union
                    .map_or(std::slice::from_ref(&binding), |union| union.elements(db));
                let retained = UnionType::from_elements(
                    db,
                    &env,
                    binding_alternatives
                        .iter()
                        .copied()
                        .filter(|ty| exposed_alternatives.contains(ty)),
                );
                (!retained.is_never()).then_some((function, retained))
            })
    }

    /// Recover local functions retained in the exposed type, including aliases and property accessors.
    /// Unlike [`Self::local_functions`], this does not recover definitions replaced by decorators.
    fn local_functions_from_type(
        &self,
        db: &'db dyn Db,
        scope: ScopeId<'db>,
    ) -> smallvec::SmallVec<[FunctionType<'db>; 1]> {
        let mut functions = smallvec::SmallVec::<[FunctionType<'db>; 1]>::new();
        let mut types: smallvec::SmallVec<[Type<'db>; 1]> = smallvec::smallvec![self.ty];
        let mut index = 0;

        while let Some(ty) = types.get(index).copied() {
            index += 1;
            match ty {
                Type::PropertyInstance(property) => {
                    for accessor in [
                        property.getter(db),
                        property.setter(db),
                        property.deleter(db),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        functions.extend(extract_underlying_functions(db, accessor));
                    }
                }
                Type::Union(union) => {
                    types.extend(union.elements(db).iter().copied());
                }
                _ => functions.extend(extract_underlying_functions(db, ty)),
            }
        }

        functions
            .into_iter()
            .filter(|function| function.definition(db).scope(db) == scope)
            .collect()
    }

    /// Recover source methods for a class member, including retained property accessors.
    ///
    /// The exposed type and the source functions serve different purposes: decorators can replace
    /// a function's type while its definition still carries exclusions or diagnostic locations.
    /// Functions recovered from the type must belong to this member, so aliases and replacements
    /// from another class are not treated as local method definitions.
    pub(super) fn local_functions(
        &self,
        db: &'db dyn Db,
        scope: ScopeId<'db>,
    ) -> smallvec::SmallVec<[FunctionType<'db>; 1]> {
        let mut member_functions = self.local_functions_from_type(db, scope);
        member_functions.retain(|function| function.name(db) == &self.name);
        let mut functions = smallvec::SmallVec::<[FunctionType<'db>; 1]>::new();
        for definition in end_of_scope_function_definitions(db, scope, &self.name) {
            let function = member_functions
                .iter()
                .copied()
                .find(|function| function.contains_definition(db, definition))
                .or_else(|| infer_definition_types(db, definition).function_type(definition));

            if let Some(function) = function
                && !functions.contains(&function)
            {
                functions.push(function);
            }
        }

        // A property can retain a getter even though only its setter is an end-of-scope binding.
        for function in member_functions {
            if !functions.contains(&function) {
                functions.push(function);
            }
        }
        functions
    }
}

impl std::hash::Hash for Member<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl Eq for Member<'_> {}

impl<'db> PartialEq for Member<'db> {
    fn eq(&self, rhs: &Member<'db>) -> bool {
        self.name == rhs.name
    }
}

impl<'db> Ord for Member<'db> {
    fn cmp(&self, rhs: &Member<'db>) -> Ordering {
        self.name.cmp(&rhs.name)
    }
}

impl<'db> PartialOrd for Member<'db> {
    fn partial_cmp(&self, rhs: &Member<'db>) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

/// Return reachable function definitions that bind `member_name` at the end of `subclass_scope`.
fn end_of_scope_function_definitions<'db>(
    db: &'db dyn Db,
    subclass_scope: ScopeId<'db>,
    member_name: &Name,
) -> smallvec::SmallVec<[Definition<'db>; 1]> {
    let table = place_table(db, subclass_scope);
    let Some(symbol_id) = table.symbol_id(member_name) else {
        return smallvec::smallvec![];
    };

    let use_def = use_def_map(db, subclass_scope);
    let predicates = use_def.predicates();
    let reachability_constraints = use_def.reachability_constraints();
    use_def
        .end_of_scope_symbol_bindings(symbol_id)
        .filter_map(|binding| {
            let definition = binding.binding.definition()?;
            let reachability =
                reachability_constraints.evaluate(db, predicates, binding.reachability_constraint);
            if reachability.is_always_false() || !definition.kind(db).is_function_def() {
                return None;
            }

            Some(definition)
        })
        .collect()
}

/// Extract callable functions represented by a type.
/// These may be defined in files other than the one being checked.
pub(super) fn extract_underlying_functions<'db>(
    db: &'db dyn Db,
    ty: Type<'db>,
) -> smallvec::SmallVec<[FunctionType<'db>; 1]> {
    match ty {
        Type::FunctionLiteral(function) => smallvec::smallvec_inline![function],
        Type::BoundMethod(method) => extract_underlying_functions(db, method.func(db)),
        Type::PropertyInstance(property) => property.getter(db).map_or_else(
            || smallvec::smallvec![],
            |getter| extract_underlying_functions(db, getter),
        ),
        Type::Union(union) => {
            let mut functions = smallvec::smallvec![];
            for member in union.elements(db) {
                functions.extend(extract_underlying_functions(db, *member));
            }
            functions
        }
        _ => smallvec::smallvec![],
    }
}

/// List all members of a given type: anything that would be valid when accessed
/// as an attribute on an object of the given type.
///
/// This function is deliberately public so that third-party users of this crate
/// can call it.
pub fn all_members<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> FxHashSet<Member<'db>> {
    members_matching(db, env, ty, NameFilter::All)
}

pub(crate) fn members_matching<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    filter: NameFilter<'_>,
) -> FxHashSet<Member<'db>> {
    let mut members = FxHashSet::default();
    MemberCollector {
        db,
        env,
        receiver: ty,
        members: &mut members,
        filter,
    }
    .collect();

    // Some branches combine unfiltered member sets. Members compare by name alone,
    // so the set sizes can determine which type we keep for a shared name. Filter
    // the combined result so typing a prefix doesn't change which type we show.
    if let NameFilter::Matching(predicate) = filter {
        members.retain(|member| predicate(&member.name));
    }

    members
}
