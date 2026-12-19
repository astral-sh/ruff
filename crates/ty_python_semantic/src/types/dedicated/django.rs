use ruff_db::parsed::parsed_module;
use ruff_python_ast::name::Name;
use ruff_python_stdlib::identifiers::is_identifier;
use ty_module_resolver::KnownModule;
use ty_python_core::{
    definition::{Definition, DefinitionKind},
    place_table, semantic_index, use_def_map,
};

use crate::place::{known_module_symbol, place_from_bindings};
use crate::types::attribute_write::{DescriptorSetterDomain, descriptor_setter_domain};
use crate::types::infer::nearest_enclosing_class;
use crate::types::member::class_member;
use crate::types::{
    BindingContext, BoundTypeVarInstance, ClassBase, ClassType, GenericContext, KnownClass,
    MemberLookupPolicy, Parameter, Parameters, PropertyInstanceType, SelfTypeVarOrigin, Signature,
    Specialization, StaticClassLiteral, Type, UnionType, binding_type, definition_expression_type,
};
use crate::{Db, ProgramEnvironment};

/// Returns whether `class` is a subclass of Django's `Model`.
fn is_model<'db>(db: &'db dyn Db, class: StaticClassLiteral<'db>) -> bool {
    class
        .iter_mro(db, None)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .any(|base| base.is_known(db, KnownClass::DjangoModel))
}

/// Returns whether `class` uses a nested `Meta` class for configuration.
pub(in crate::types) fn uses_meta_options<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> bool {
    class
        .iter_mro(db, None)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .any(|base| {
            matches!(
                base.known(db),
                Some(
                    KnownClass::DjangoModel
                        | KnownClass::DjangoModelForm
                        | KnownClass::DjangoModelSerializer
                )
            )
        })
}

/// The type of a Django model field, and metadata extracted from the field construction.
///
/// For example, `isbn` is a `CharField` with `metadata.primary_key` set to `true`.
/// ```py
/// class Book(models.Model):
///     isbn = CharField(max_length=13, primary_key=True)
/// ```
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct Field<'db> {
    name: Name,
    ty: Type<'db>,
    metadata: FieldMetadata,
}

impl<'db> Field<'db> {
    /// Non-nullable `DateField` subclasses, including `DateTimeField`, support date navigation.
    fn has_date_navigation_methods(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> bool {
        !self.metadata.null && is_field_type(db, env, self.ty, KnownClass::DjangoDateField)
    }

    /// Create a field by extracting the metadata from its definition.
    fn from_definition(
        db: &'db dyn Db,
        name: Name,
        ty: Type<'db>,
        definition: Definition<'db>,
    ) -> Self {
        let mut field = Field {
            name,
            ty,
            metadata: FieldMetadata::default(),
        };
        let module = parsed_module(db, definition.python_file(db)).load(db);
        let kind = definition.kind(db);
        let value = match &kind {
            DefinitionKind::Assignment(assignment) => assignment.value(&module),
            DefinitionKind::AnnotatedAssignment(assignment) => {
                let Some(value) = assignment.value(&module) else {
                    return field;
                };
                value
            }
            _ => return field,
        };
        let Some(call) = value.as_call_expr() else {
            return field;
        };

        if let Some(name) = call.arguments.find_keyword("name")
            && let Some(name) =
                definition_expression_type(db, definition, &name.value).as_string_literal()
            && !name.value(db).is_empty()
        {
            field.name = Name::new(name.value(db));
        }

        field.metadata.primary_key =
            call.arguments
                .find_keyword("primary_key")
                .is_some_and(|primary_key| {
                    definition_expression_type(db, definition, &primary_key.value)
                        == Type::bool_literal(true)
                });
        field.metadata.has_choices =
            call.arguments
                .find_keyword("choices")
                .is_some_and(|choices| {
                    !definition_expression_type(db, definition, &choices.value).is_none(db)
                });
        field.metadata.null = call.arguments.find_keyword("null").is_some_and(|null| {
            definition_expression_type(db, definition, &null.value).as_bool_literal() == Some(true)
        });
        field.metadata.to_field = call
            .arguments
            .find_keyword("to_field")
            .and_then(|to_field| {
                definition_expression_type(db, definition, &to_field.value)
                    .as_string_literal()
                    .map(|name| Name::new(name.value(db)))
            });
        field
    }
}

/// Metadata extracted from a Django field's construction.
#[derive(Debug, Clone, Default, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct FieldMetadata {
    primary_key: bool,
    has_choices: bool,
    null: bool,
    to_field: Option<Name>,
}

/// All fields defined on this Django model (not including base class fields).
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn own_model_fields<'db>(db: &'db dyn Db, class: StaticClassLiteral<'db>) -> Box<[Field<'db>]> {
    let env = ProgramEnvironment::from_scope(class.body_scope(db));
    let table = place_table(db, class.body_scope(db));
    use_def_map(db, class.body_scope(db))
        .all_end_of_scope_symbol_bindings()
        .flat_map(|(symbol_id, bindings)| {
            let name = table.symbol(symbol_id).name();
            bindings.filter_map(move |binding| {
                binding
                    .binding
                    .definition()
                    .map(|definition| (name, definition))
            })
        })
        .filter_map(|(name, definition)| {
            let field_ty = binding_type(db, definition);
            let is_field = field_ty.nominal_class(db, &env).is_some_and(|class| {
                class
                    .iter_mro(db)
                    .filter_map(ClassBase::into_class)
                    .any(|base| base.is_known(db, KnownClass::DjangoField))
            });
            if !is_field {
                return None;
            }
            Some(Field::from_definition(
                db,
                name.clone(),
                field_ty,
                definition,
            ))
        })
        .collect()
}

/// Metadata extracted from a Django model's `Meta` configuration.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
struct ModelMetadata {
    is_abstract: bool,
}

#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn model_metadata<'db>(db: &'db dyn Db, class: StaticClassLiteral<'db>) -> ModelMetadata {
    let env = ProgramEnvironment::from_scope(class.body_scope(db));
    // Subclasses do not inherit `abstract = True`, so only inspect this model's own Meta.
    let Some(meta) = own_meta(db, class) else {
        return ModelMetadata::default();
    };

    for meta_base in meta.iter_mro(db, None).filter_map(ClassBase::into_class) {
        let Some(meta_base) = meta_base.static_class_literal(db) else {
            return ModelMetadata::default();
        };
        // Django resets an abstract model's Meta.abstract to False during model creation.
        // A child can inherit other options from that Meta, but must set abstract=True itself.
        let enclosing_scope = meta_base.definition(db).scope(db);
        if let Some(owner) = nearest_enclosing_class(
            db,
            semantic_index(db, enclosing_scope.program_file(db)),
            enclosing_scope,
        ) && owner != class
            && is_model(db, owner)
            && own_meta(db, owner) == Some(meta_base)
        {
            return ModelMetadata::default();
        }

        let scope = meta_base.body_scope(db);
        let Some(symbol) = place_table(db, scope).symbol_id("abstract") else {
            continue;
        };
        // The public type is widened to `bool`, so read the bindings' literal values instead.
        let Some(abstract_flag) = place_from_bindings(
            db,
            &env,
            use_def_map(db, scope).end_of_scope_symbol_bindings(symbol),
        )
        .place
        .ignore_possibly_undefined() else {
            continue;
        };
        return ModelMetadata {
            is_abstract: abstract_flag == Type::bool_literal(true),
        };
    }
    ModelMetadata::default()
}

fn own_meta<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> Option<StaticClassLiteral<'db>> {
    let meta = class_member(db, class.body_scope(db), "Meta")
        .ignore_possibly_undefined()?
        .as_class_literal()?
        .as_static()?;
    (meta.name(db).as_str() == "Meta" && meta.definition(db).scope(db) == class.body_scope(db))
        .then_some(meta)
}

/// List the names that Django generates for a model.
pub(in crate::types) fn synthesized_member_names<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    receiver: Type<'db>,
) -> Vec<Name> {
    let Some(class) = (match receiver {
        Type::NominalInstance(instance) => Some(instance.class(db, env)),
        Type::SubclassOf(subclass) => subclass.subclass_of().into_class(db, env),
        _ => receiver.to_class_type(db),
    }) else {
        return Vec::new();
    };

    let mut names = vec![Name::new_static("id"), Name::new_static("pk")];
    for base in class
        .iter_mro(db)
        .filter_map(ClassBase::into_class)
        .take_while(|base| !base.is_known(db, KnownClass::DjangoModel))
    {
        let Some(literal) = base.static_class_literal(db) else {
            continue;
        };
        for field in own_model_fields(db, literal) {
            let name = field.name.as_str();
            if field.metadata.has_choices {
                names.push(Name::concat(&["get_", name, "_display"]));
            }
            if field.has_date_navigation_methods(db, env) {
                names.push(Name::concat(&["get_next_by_", name]));
                names.push(Name::concat(&["get_previous_by_", name]));
            }
            let field_ty = base.specialize_type(db, field.ty);
            if is_field_type(db, env, field_ty, KnownClass::DjangoForeignKey) {
                names.push(Name::concat(&[name, "_id"]));
            }
        }
    }

    names.retain(|name| {
        if !is_identifier(name) {
            return false;
        }

        !class
            .class_member(db, env, name, MemberLookupPolicy::REQUIRE_CONCRETE)
            .place
            .is_undefined()
    });
    names
}

fn is_field_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
    kind: KnownClass,
) -> bool {
    let Some(field_class) = kind.try_to_class_literal(db, env) else {
        return false;
    };
    ty.nominal_class(db, env)
        .is_some_and(|class| class.is_subtype_of_class_literal(db, field_class.into()))
}

/// Provides synthesized attributes and methods for Django models.
pub(in crate::types) fn synthesized_member<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    // A quick filter on the name, so that we can return quickly for almost all attribute names.
    if !may_synthesize_member(name) {
        return None;
    }
    if !is_model(db, class) {
        return None;
    }
    let model = || class.apply_optional_specialization(db, specialization);
    if matches!(name, "id" | "pk") {
        let field = primary_key_field(db, env, class, specialization, name)?;
        return if name == "pk" {
            primary_key_property(db, env, Type::instance(db, env, model()), field)
        } else {
            Some(field)
        };
    }

    let find_field = |name: &str| {
        own_model_fields(db, class)
            .iter()
            .find(|field| field.name == name)
    };
    if let Some(field) = name
        .strip_circumfix("get_", "_display")
        .and_then(find_field)
        && field.metadata.has_choices
    {
        return Some(display_method(db, env, model()));
    }
    if let Some(field) = name
        .strip_prefix("get_next_by_")
        .or_else(|| name.strip_prefix("get_previous_by_"))
        .and_then(find_field)
        && field.has_date_navigation_methods(db, env)
    {
        return Some(date_navigation_method(db, env, model()));
    }

    let field = find_field(name.strip_suffix("_id")?)?;
    if has_explicit_member(db, class, specialization, name) {
        return None;
    }
    let field_ty = field.ty.apply_optional_specialization(db, specialization);
    foreign_key_id_type(db, env, model(), field_ty, &field.metadata)
}

/// Django exposes `Model.pk` as a writable property. Its getter and setter delegate to the
/// primary key field, which may accept more types than it returns.
fn primary_key_property<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    instance: Type<'db>,
    field: Type<'db>,
) -> Option<Type<'db>> {
    let read_ty =
        field.class_variable_read_type(db, env, Some(instance), instance.to_meta_type(db, env))?;
    let write_ty = field_write_type(db, env, instance, field, read_ty);
    Some(writable_property(db, env, instance, read_ty, write_ty))
}

fn field_write_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    instance: Type<'db>,
    field: Type<'db>,
    read_ty: Type<'db>,
) -> Type<'db> {
    match descriptor_setter_domain(db, env, field, instance) {
        DescriptorSetterDomain::Known(ty) => ty,
        DescriptorSetterDomain::Missing => read_ty,
        DescriptorSetterDomain::Deferred => Type::unknown(),
    }
}

fn writable_property<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    instance: Type<'db>,
    read_ty: Type<'db>,
    write_ty: Type<'db>,
) -> Type<'db> {
    let receiver =
        Parameter::positional_only(Some(Name::new_static("self"))).with_annotated_type(instance);
    let getter = Type::single_callable(
        db,
        Signature::new(Parameters::standard([receiver.clone()]), read_ty),
    );
    let setter = Type::single_callable(
        db,
        Signature::new(
            Parameters::standard([
                receiver,
                Parameter::positional_only(Some(Name::new_static("value")))
                    .with_annotated_type(write_ty),
            ]),
            Type::none(db, env),
        ),
    );
    Type::PropertyInstance(PropertyInstanceType::new(
        db,
        Some(getter),
        Some(setter),
        None,
    ))
}

/// Explicit declarations take precedence over synthesized primary and foreign key attributes.
fn has_explicit_member<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> bool {
    class
        .iter_mro(db, specialization)
        .filter_map(ClassBase::into_class)
        .filter_map(|base| base.static_class_literal(db))
        .filter(|base| !base.is_known(db, KnownClass::DjangoModel))
        .any(|base| !class_member(db, base.body_scope(db), name).is_undefined())
}

/// Find the field backing a synthesized `id` or `pk` attribute.
///
/// Without an explicit primary key, both `id` and `pk` have type `int`:
/// ```py
/// class Book(models.Model):
///     title = models.CharField(max_length=200)
///
/// # Book().id and Book().pk have type int.
/// ```
///
/// With an explicit primary key, `pk` has that field's value type and no automatic `id` is added:
/// ```py
/// class Book(models.Model):
///     isbn = models.CharField(max_length=13, primary_key=True)
///
/// # Book().id does not exist; Book().pk has type str.
/// ```
fn primary_key_field<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    if has_explicit_member(db, class, specialization, name) {
        return None;
    }

    for base in class
        .iter_mro(db, specialization)
        .filter_map(ClassBase::into_class)
        .take_while(|base| !base.is_known(db, KnownClass::DjangoModel))
    {
        if let Some(literal) = base.static_class_literal(db)
            && let Some(field) = own_primary_key(db, literal)
        {
            return (name == "pk").then(|| {
                let field_ty = base.specialize_type(db, field.ty);
                let model = class.apply_optional_specialization(db, specialization);
                foreign_key_id_type(db, env, model, field_ty, &field.metadata).unwrap_or(field_ty)
            });
        }
    }

    // Abstract models do not have an automatic primary key.
    if model_metadata(db, class).is_abstract {
        return None;
    }

    known_module_symbol(db, env, KnownModule::DjangoDbModelsFields, "AutoField")
        .place
        .ignore_possibly_undefined()?
        .to_instance_approximation(db, env)
}

/// Find a field constructed with `primary_key=True` in this class body.
fn own_primary_key<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> Option<&'db Field<'db>> {
    own_model_fields(db, class)
        .iter()
        .find(|field| field.metadata.primary_key)
}

/// Model a relation's stored ID as a writable property for both `<field>_id` and `pk`.
///
/// Django installs a `ForeignKeyDeferredAttribute` for `<field>_id`. Its stub accepts and
/// returns `Any`, so we use a property to express the target field's distinct read and write types.
///
/// For example, `Book().author_id` has type `int`, matching `Author`'s automatic primary key:
/// ```py
/// class Author(models.Model):
///     pass
///
/// class Book(models.Model):
///     author = models.ForeignKey(Author, on_delete=models.CASCADE)
/// ```
fn foreign_key_id_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
    field_ty: Type<'db>,
    metadata: &FieldMetadata,
) -> Option<Type<'db>> {
    if !is_field_type(db, env, field_ty, KnownClass::DjangoForeignKey) {
        return None;
    }

    // Read the descriptor on an instance to recover the concrete related model.
    // Look up the target on the non-None part and preserve nullability on the ID.
    let instance = Type::instance(db, env, class);
    let related_model = field_ty
        .try_call_dunder_get(db, env, Some(instance), instance.to_meta_type(db, env))
        .ok()??
        .return_type
        .filter_union(db, env, |ty| !ty.is_none(db));

    // When `to_field` names another relation, its `<field>_id` attribute holds the stored
    // value. Inspect the field before descriptor binding turns it into a model instance.
    let target_field = |name: &str| {
        related_model
            .class_member(db, env, name)
            .place
            .ignore_possibly_undefined()
    };

    let mut name = metadata
        .to_field
        .clone()
        .unwrap_or_else(|| Name::new_static("pk"));
    let mut field = target_field(&name);
    if field.is_some_and(|ty| is_field_type(db, env, ty, KnownClass::DjangoForeignKey)) {
        name = Name::concat(&[&name, "_id"]);
        field = target_field(&name);
    }
    let read_ty = related_model
        .member(db, env, &name)
        .place
        .ignore_possibly_undefined()?;
    let write_ty = field.map_or(read_ty, |field| {
        field_write_type(db, env, related_model, field, read_ty)
    });

    let with_nullability = |ty: Type<'db>| {
        if metadata.null {
            UnionType::from_elements(db, env, [ty, Type::none(db, env)])
        } else {
            ty.filter_union(db, env, |ty| !ty.is_none(db))
        }
    };
    Some(writable_property(
        db,
        env,
        instance,
        with_nullability(read_ty),
        with_nullability(write_ty),
    ))
}

/// Synthesize `get_<field>_display()` for fields with `choices` defined.
fn display_method<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
) -> Type<'db> {
    // Construct `def get_<field>_display(self: MyModel) -> str`.
    let self_ty = Type::instance(db, env, class);
    let signature = Signature::new(
        Parameters::standard([
            Parameter::positional_or_keyword(Name::new_static("self")).with_annotated_type(self_ty)
        ]),
        KnownClass::Str.to_instance(db, env),
    );
    Type::function_like_callable(db, signature)
}

/// Synthesize `get_next_by_<field>()` and `get_previous_by_<field>()` for non-nullable date fields.
fn date_navigation_method<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: ClassType<'db>,
) -> Type<'db> {
    // Construct `def get_{next,previous}_by_<field>(self: Self, /, **kwargs: Any) -> Self`.
    let self_typevar = BoundTypeVarInstance::synthetic_self(
        db,
        SelfTypeVarOrigin::Class(class.class_literal(db)),
        Type::instance(db, env, class),
        BindingContext::Synthetic(env.program(db)),
    );
    let self_ty = Type::TypeVar(self_typevar);
    let generic_context = GenericContext::from_typevar_instances(db, env, [self_typevar]);
    let signature = Signature::new_generic(
        Some(generic_context),
        Parameters::standard([
            Parameter::positional_only(Some(Name::new_static("self"))).with_annotated_type(self_ty),
            Parameter::keyword_variadic(Name::new_static("kwargs"))
                .with_annotated_type(Type::any()),
        ]),
        self_ty,
    );
    Type::function_like_callable(db, signature)
}

pub(in crate::types) fn may_synthesize_member(name: &str) -> bool {
    matches!(name, "id" | "pk")
        || name.ends_with("_id")
        || name.starts_with("get_") && name.ends_with("_display")
        || name.starts_with("get_next_by_")
        || name.starts_with("get_previous_by_")
}
