//! Abstract member discovery and diagnostics shared by class validation and constructor calls.

use itertools::Itertools;
use ruff_db::{
    diagnostic::{Annotation, Span, SubDiagnostic, SubDiagnosticSeverity},
    parsed::parsed_module,
};
use ruff_python_ast::name::Name;
use ty_python_core::{
    definition::{Definition, DefinitionKind},
    place_table, use_def_map,
};

use crate::{
    Db, FxIndexMap, ProgramEnvironment, TypeQualifiers,
    diagnostic::format_enumeration,
    place::{DefinedPlace, Place, place_from_bindings, place_from_declarations},
    reachability::binding_reachability,
    types::{
        CallArguments, ClassBase, ClassLiteral, ClassType, LintDiagnosticGuard, MemberLookupPolicy,
        Parameters, Signature, Type, TypeContext, binding_type,
        callable::CallableTypeKind,
        diagnostic::{AbstractMethodAnnotationPolicy, abstract_method_span},
        function::AbstractMethodKind,
        infer::{function_known_decorators, infer_definition_types},
        protocol_class::excluded_from_proto_members,
        typevar::TypeVarDomain,
    },
};

/// The unimplemented members of a class, with the first one singled out for diagnostics.
#[derive(Debug, Clone, Copy)]
pub(super) struct AbstractMembers<'db> {
    class: ClassType<'db>,
    members: &'db FxIndexMap<Name, AbstractMember<'db>>,
    first: (&'db Name, &'db AbstractMember<'db>),
    pub(super) noun: &'static str,
}

impl<'db> AbstractMembers<'db> {
    /// Returns the abstract methods and required protocol attributes that remain unimplemented
    /// after resolving overrides in the MRO of `class`. Returns `None` if all are implemented.
    pub(super) fn of_class(db: &'db dyn Db, class: ClassType<'db>) -> Option<Self> {
        let members = class.abstract_members(db);
        let first = members.first()?;
        let noun = match members
            .values()
            .map(|member| member.method_kind.is_some())
            .all_equal_value()
        {
            Ok(true) => "method",
            Ok(false) => "attribute",
            Err(_) => "member",
        };
        Some(Self {
            class,
            members,
            first,
            noun,
        })
    }

    /// Annotates the diagnostic with the unimplemented members and points to the first
    /// member's declaration.
    ///
    /// The concise message starts with `concise_prefix` (e.g., "Cannot instantiate `C` with"),
    /// followed by a space and a description of the unimplemented members.
    pub(super) fn annotate_diagnostic(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        diagnostic: &mut LintDiagnosticGuard,
        concise_prefix: impl std::fmt::Display,
    ) {
        let (name, member) = self.first;
        let count = self.members.len();
        let noun = self.noun;
        if count == 1 {
            diagnostic.set_primary_annotation_message(format_args!("`{name}` is unimplemented"));
            diagnostic.set_concise_message(format_args!(
                "{concise_prefix} unimplemented abstract {noun} `{name}`",
            ));
        } else {
            let limit = if db.verbose() { count } else { 3 };
            let names = format_enumeration(self.members.keys().take(limit));
            if count > limit {
                diagnostic.set_primary_annotation_message(format_args!(
                    "{count} abstract {noun}s are unimplemented, including {names}",
                ));
                diagnostic.info(format_args!(
                    "Use `--verbose` to see all {count} unimplemented abstract {noun}s",
                ));
                diagnostic.set_concise_message(format_args!(
                    "{concise_prefix} {count} unimplemented abstract {noun}s, including {names}",
                ));
            } else {
                diagnostic.set_primary_annotation_message(format_args!(
                    "Abstract {noun}s {names} are unimplemented"
                ));
                diagnostic.set_concise_message(format_args!(
                    "{concise_prefix} unimplemented abstract {noun}s {names}",
                ));
            }
        }

        let AbstractMember {
            defining_class,
            definition,
            method_kind,
        } = member;
        let defining_class_name = defining_class.name(db);
        let declaration_span = || {
            let module = parsed_module(db, definition.python_file(db)).load(db);
            Span::from(definition.focus_range(db, &module))
        };
        let Some(kind) = method_kind else {
            diagnostic.annotate(
                Annotation::secondary(declaration_span()).message(format_args!(
                    "Protocol `{defining_class_name}` declares `{name}` without a default",
                )),
            );
            return;
        };

        let secondary_span = if let Type::FunctionLiteral(function) = binding_type(db, *definition)
        {
            let policy = if kind.is_explicit() {
                AbstractMethodAnnotationPolicy::ExcludeVerboseBody
            } else {
                AbstractMethodAnnotationPolicy::AlwaysIncludeBody
            };
            abstract_method_span(db, function, policy)
        } else {
            declaration_span()
        };
        let secondary_annotation = Annotation::secondary(secondary_span);
        diagnostic.annotate(if *defining_class == self.class {
            secondary_annotation.message(format_args!("`{name}` declared as abstract"))
        } else {
            secondary_annotation.message(format_args!(
                "`{name}` declared as abstract on superclass `{defining_class_name}`",
            ))
        });

        if !kind.is_explicit() {
            let mut sub = SubDiagnostic::new(
                SubDiagnosticSeverity::Info,
                format_args!(
                    "`{defining_class_name}.{name}` is implicitly abstract \
                        because `{defining_class_name}` is a `Protocol` class \
                        and `{name}` lacks an implementation",
                ),
            );
            sub.annotate(
                Annotation::secondary(defining_class.definition_span(db))
                    .message(format_args!("`{defining_class_name}` declared here")),
            );
            diagnostic.sub(sub);

            // If the implicitly abstract method is defined in first-party code
            // and the return type is assignable to `None`, they may not have intended
            // for it to be implicitly abstract; add a clarificatory note:
            if kind.is_implicit_due_to_stub_body() && db.should_check_file(definition.file(db)) {
                let function_type_as_callable = infer_definition_types(db, *definition)
                    .binding_type(*definition)
                    .try_upcast_to_callable(db, env);

                if let Some(callables) = function_type_as_callable
                    && Type::function_like_callable(
                        db,
                        Signature::new(Parameters::gradual_form(), Type::none(db, env)),
                    )
                    .is_assignable_to(db, env, callables.to_type(db, env))
                {
                    diagnostic.help(format_args!(
                        "Change the body of `{name}` to `return` \
                            or `return None` if it was not intended to be abstract"
                    ));
                }
            }
        }

        let mut annotation_override = None;

        for superclass in self
            .class
            .iter_mro(db)
            .filter_map(ClassBase::into_class)
            .take_while(|superclass| superclass != defining_class)
        {
            let Some(literal) = superclass.class_literal(db).as_static() else {
                continue;
            };
            let scope = literal.body_scope(db);
            let Some(symbol_id) = place_table(db, scope).symbol_id(name) else {
                continue;
            };
            let use_def_map = use_def_map(db, scope);
            let bindings = use_def_map.end_of_scope_symbol_bindings(symbol_id);
            if !place_from_bindings(db, env, bindings).place.is_undefined() {
                continue;
            }
            let declarations = place_from_declarations(
                db,
                env,
                use_def_map.end_of_scope_symbol_declarations(symbol_id),
            );
            if let Some(first_declaration) = declarations.first_declaration
                && !declarations
                    .ignore_conflicting_declarations()
                    .is_class_var()
            {
                annotation_override = Some((superclass, first_declaration));
            }
        }

        if let Some((overriding_class, declaration)) = annotation_override {
            if overriding_class == self.class {
                diagnostic.info(format_args!(
                    "The instance-attribute annotation for `{name}` \
                    does not override the abstract method",
                ));
            } else {
                diagnostic.info(format_args!(
                    "The instance-attribute annotation for `{name}` on superclass `{}` \
                    does not override the abstract method",
                    overriding_class.name(db)
                ));
            }

            // Adding `ClassVar` to a protocol declaration would still leave the method abstract.
            if db.should_check_file(declaration.file(db)) && !overriding_class.is_protocol(db) {
                let mut sub = SubDiagnostic::new(
                    SubDiagnosticSeverity::Help,
                    "Either assign a value or add `ClassVar` to this declaration",
                );
                let declaration_module = parsed_module(db, declaration.python_file(db)).load(db);
                sub.annotate(
                    Annotation::secondary(Span::from(
                        declaration.focus_range(db, &declaration_module),
                    ))
                    .message("Instance-attribute declaration"),
                );
                diagnostic.sub(sub);
            }
        }
    }
}

#[salsa::tracked]
impl<'db> ClassType<'db> {
    /// Only explicitly abstract methods prevent instantiation at runtime with `ABCMeta`.
    pub(super) fn has_explicit_abstract_methods(self, db: &'db dyn Db) -> bool {
        self.abstract_members(db).values().any(|member| {
            member
                .method_kind
                .is_some_and(AbstractMethodKind::is_explicit)
        })
    }

    /// A bare protocol annotation doesn't shadow a value from another base, even
    /// when the protocol comes first in the MRO, as in `class Concrete(HasValue, Mixin)`.
    fn missing_protocol_attributes(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> FxIndexMap<Name, AbstractMember<'db>> {
        let mut missing = FxIndexMap::default();
        let classes = self.iter_mro(db).filter_map(ClassBase::into_class);
        for class in classes.clone() {
            let Some((literal, _)) = class.static_class_literal(db) else {
                continue;
            };
            if !literal.is_protocol(db) {
                continue;
            }
            for (name, qualifiers, definition) in literal.own_annotated_qualifiers(db) {
                if excluded_from_proto_members(name) || !is_bare_annotation(db, *definition) {
                    continue;
                }
                let is_class_var = qualifiers.contains(TypeQualifiers::CLASS_VAR);
                if classes
                    .clone()
                    .any(|base| base.provides_protocol_attribute(db, env, name, is_class_var))
                    || (!is_class_var && self.provides_dynamic_attribute(db, env, name))
                {
                    continue;
                }
                missing.entry(name.clone()).or_insert(AbstractMember {
                    defining_class: class,
                    definition: *definition,
                    method_kind: None,
                });
            }
        }
        missing
    }

    /// Ordinary lookup sees the inherited annotation. Check whether dynamic access
    /// can supply that type on reads and accept it on writes.
    fn provides_dynamic_attribute(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &Name,
    ) -> bool {
        let instance = Type::instance(db, env, self);
        let Ok(fallback) = instance.fallback_to_getattr(
            db,
            env,
            name,
            Place::Undefined.into(),
            MemberLookupPolicy::default(),
        ) else {
            return false;
        };
        let Some(actual) = fallback.member(db).ignore_possibly_undefined() else {
            return false;
        };
        let Some(expected) = instance.member(db, env, name).ignore_possibly_undefined() else {
            return false;
        };
        if actual.is_never() || !actual.is_assignable_to(db, env, expected) {
            return false;
        }
        let args = CallArguments::positional([Type::string_literal(db, name), expected]);
        instance
            .try_call_dunder(db, env, "__setattr__", args, TypeContext::default())
            .is_ok_and(|bindings| !bindings.return_type(db, env).is_never())
    }

    fn provides_protocol_attribute(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: &str,
        is_class_var: bool,
    ) -> bool {
        let Some((literal, _)) = self.static_class_literal(db) else {
            return !self.own_class_member(db, env, None, name).is_undefined();
        };
        if literal.has_own_slot_descriptor(db, name) {
            return !is_class_var;
        }
        if literal.provides_receiver_attribute(db, name, is_class_var) {
            return true;
        }

        // Class lookup includes bare class-body declarations and generated members.
        // Outside protocols we trust these declarations, subject to the ClassVar check.
        let scope = literal.body_scope(db);
        let symbol = place_table(db, scope).symbol_id(name);
        if !literal.is_protocol(db) {
            let class_member = self.own_class_member(db, env, None, name);
            if !is_class_var || class_member.inner.is_class_var() || symbol.is_none() {
                return !class_member.is_undefined();
            }
        }

        // A protocol must supply a value. Likewise, an ordinary instance annotation
        // cannot implement a ClassVar. Stubs treat bare annotations as bindings.
        let Some(symbol) = symbol else {
            return false;
        };
        let use_def = use_def_map(db, scope);
        use_def.end_of_scope_symbol_bindings(symbol).any(|binding| {
            binding
                .binding
                .is_defined_and(|definition| !is_bare_annotation(db, definition))
                && binding_reachability(db, use_def, &binding).may_be_true()
        })
    }

    /// Members that still need an implementation before this class can be instantiated.
    // Inferring class members can call constructors that query abstractness again.
    // Start with no abstract members while resolving these cycles.
    #[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size, cycle_initial=|_, _, _, _| FxIndexMap::default())]
    fn abstract_members(self, db: &'db dyn Db) -> FxIndexMap<Name, AbstractMember<'db>> {
        fn type_as_abstract_method<'db>(
            db: &'db dyn Db,
            ty: Type<'db>,
            defining_class: ClassType<'db>,
        ) -> Option<AbstractMethodKind> {
            match ty {
                Type::FunctionLiteral(function) => function.as_abstract_method(db, defining_class),
                Type::BoundMethod(method) => {
                    type_as_abstract_method(db, method.func(db), defining_class)
                }
                Type::PropertyInstance(property) => {
                    // A property is abstract if any of its accessors is abstract.
                    property
                        .getter(db)
                        .and_then(|getter| type_as_abstract_method(db, getter, defining_class))
                        .or_else(|| {
                            property.setter(db).and_then(|setter| {
                                type_as_abstract_method(db, setter, defining_class)
                            })
                        })
                        .or_else(|| {
                            property.deleter(db).and_then(|deleter| {
                                type_as_abstract_method(db, deleter, defining_class)
                            })
                        })
                }
                _ => None,
            }
        }

        let env = &ProgramEnvironment::from_file(self.class_literal(db).program_file(db));
        let mut abstract_methods: FxIndexMap<Name, _> = FxIndexMap::default();
        let mut has_protocol = false;

        // Iterate through the MRO in reverse order, skipping `object`, which has no abstract methods.
        for class in self
            .iter_mro(db)
            .rev()
            .skip(1)
            .filter_map(ClassBase::into_class)
        {
            // Dynamic classes can override abstract methods, but we don't discover new ones on them.
            let ClassLiteral::Static(class_literal) = class.class_literal(db) else {
                abstract_methods
                    .retain(|name, _| class.own_class_member(db, env, None, name).is_undefined());
                continue;
            };

            let scope = class_literal.body_scope(db);
            let place_table = place_table(db, scope);
            let use_def_map = use_def_map(db, scope);
            let is_protocol = class_literal.is_protocol(db);
            has_protocol |= is_protocol;
            let is_stub = class_literal.file(db).is_stub(db);
            let can_be_implicitly_abstract = is_protocol && !is_stub;

            // Synthesized methods and non-protocol ClassVar declarations override abstract methods.
            abstract_methods.retain(|name, _| {
                if class_literal
                    .own_synthesized_member(db, env, None, None, name)
                    .is_some()
                {
                    return false;
                }
                is_protocol
                    || place_table.symbol_id(name).is_none_or(|symbol_id| {
                        let declarations = use_def_map.end_of_scope_symbol_declarations(symbol_id);
                        !place_from_declarations(db, env, declarations)
                            .ignore_conflicting_declarations()
                            .is_class_var()
                    })
            });

            for (symbol_id, bindings_iterator) in use_def_map.all_end_of_scope_symbol_bindings() {
                let symbol = place_table.symbol(symbol_id);
                let name = symbol.name();
                // Avoid inferring signatures for methods that cannot introduce abstractness.
                // Inspect all reachable definitions: an earlier overload can be abstract even
                // when the final implementation is concrete.
                if !can_be_implicitly_abstract
                    && !abstract_methods.contains_key(name)
                    && use_def_map
                        .reachable_symbol_bindings(symbol_id)
                        .filter_map(|binding| binding.binding.definition())
                        .all(|definition| {
                            // A function definition always declares the symbol. Other bindings
                            // can alias abstract methods and still need regular inference.
                            symbol.is_declared() && !might_be_explicitly_abstract(db, definition)
                        })
                {
                    continue;
                }
                let place_and_definition = place_from_bindings(db, env, bindings_iterator);
                let Place::Defined(DefinedPlace { ty, .. }) = place_and_definition.place else {
                    continue;
                };
                let Some(definition) = place_and_definition.first_definition else {
                    continue;
                };
                // A bare protocol annotation in a stub is a binding, but cannot implement a method.
                if is_stub && is_protocol && is_bare_annotation(db, definition) {
                    continue;
                }
                if let Some(kind) = type_as_abstract_method(db, ty, class) {
                    let abstract_method = AbstractMember {
                        defining_class: class,
                        definition,
                        method_kind: Some(kind),
                    };
                    abstract_methods.insert(name.clone(), abstract_method);
                } else {
                    abstract_methods.shift_remove(name);
                }
            }

            // Slot descriptors override abstract properties. Dataclass-generated slots can also
            // replace abstract properties defined in this class's body.
            abstract_methods.retain(|name, _| !class_literal.has_own_slot_descriptor(db, name));
        }

        if has_protocol {
            let mut members = self.missing_protocol_attributes(db, env);
            if !members.is_empty() {
                // An abstract method takes precedence over a same-named protocol annotation.
                members.extend(abstract_methods);
                members.shrink_to_fit();
                return members;
            }
        }
        abstract_methods.shrink_to_fit();
        abstract_methods
    }
}

/// Returns `true` if we can cheaply rule out any overload of the decorator turning
/// a concrete member into an explicitly abstract one.
///
/// This check is only an optimization. If every decorator passes, abstract-method
/// discovery can skip inferring the decorated member's type. When proving concreteness
/// would be expensive, we can conservatively return `false` and let inference proceed.
///
/// To check whether a class can be instantiated, ty looks for abstract methods throughout
/// its MRO. Skipping inference for methods with identity decorators sped up checks of
/// usort and Fixit (LibCST's `@mark_no_op`) and Flask-PyMongo (`@pymongo._csot.apply`).
/// Recognizing that both overloads of `contextlib.contextmanager` return a `Callable`
/// also sped up checks of code that instantiates Click's `CliRunner`.
pub(super) fn decorator_preserves_concreteness<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    decorator: Type<'db>,
) -> bool {
    let signatures = match decorator {
        Type::FunctionLiteral(function) if function.known(db).is_none() => function.signature(db),
        Type::Callable(callable) if callable.kind(db) == CallableTypeKind::Regular => {
            callable.signatures(db)
        }
        _ => return false,
    };

    // Specializing a nominal instance or a callable cannot produce a function literal,
    // bound method, or property carrying `@abstractmethod`.
    let stays_concrete = |ty| matches!(ty, Type::NominalInstance(_) | Type::Callable(_));

    signatures.overloads.iter().all(|signature| {
        let Type::TypeVar(variable) = signature.return_ty else {
            return stays_concrete(signature.return_ty);
        };

        // If the decorator is generic in `T` and takes `f: T`, we infer `T` from the
        // member itself. With `f: Callable[..., T]`, the decorated function's return
        // type would supply `T` and could be the type of an abstract method.
        //
        // Inference can also select a constraint or fall back to a bound or default.
        let typevar = variable.typevar(db);
        variable.domain(db) == TypeVarDomain::Type
            && signature
                .generic_context
                .is_some_and(|context| context.contains(db, variable.identity(db)))
            && signature
                .parameters()
                .get_positional(0)
                .is_some_and(|parameter| parameter.annotated_type() == signature.return_ty)
            && !typevar.is_constrained(db)
            && typevar.upper_bound(db, env).is_none_or(stays_concrete)
            && typevar.default_type(db, env).is_none_or(stays_concrete)
    })
}

/// Whether a binding could resolve to a method marked with `@abstractmethod`.
///
/// Keep the definition dependency in this query so unrelated edits to a superclass's module do
/// not invalidate abstract-method discovery for all of its subclasses. Use cached decorator
/// metadata to avoid reloading ASTs that were discarded after checking their files.
#[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| true)]
fn might_be_explicitly_abstract<'db>(db: &'db dyn Db, definition: Definition<'db>) -> bool {
    let DefinitionKind::Function(function) = definition.kind(db) else {
        return true;
    };
    if !function.has_decorators() {
        return false;
    }
    function_known_decorators(db, definition).may_produce_abstract_method()
}

#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct AbstractMember<'db> {
    defining_class: ClassType<'db>,
    definition: Definition<'db>,
    /// `None` for a protocol attribute.
    method_kind: Option<AbstractMethodKind>,
}

// Keep the dependency on the definition's AST local to this query.
#[salsa::tracked(returns(copy))]
fn is_bare_annotation<'db>(db: &'db dyn Db, definition: Definition<'db>) -> bool {
    matches!(definition.kind(db), DefinitionKind::AnnotatedAssignment(assignment) if !assignment.has_value())
}
