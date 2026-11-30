use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_python_ast::name::Name;
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use ty_module_resolver::KnownModule;
use ty_python_core::{
    definition::{Definition, DefinitionKind},
    place_table, semantic_index, use_def_map,
};

use crate::place::{known_module_symbol, place_from_bindings};
use crate::types::infer::nearest_enclosing_class;
use crate::types::member::class_member;
use crate::types::{
    BindingContext, BoundTypeVarInstance, ClassBase, GenericContext, KnownClass, Parameter,
    Parameters, SelfTypeVarOrigin, Signature, Specialization, StaticClassLiteral, Type, UnionType,
    binding_type, definition_expression_type,
};
use crate::{Db, ProgramEnvironment};

/// Returns whether `class` is a subclass of Django's `Model`.
pub(in crate::types) fn is_model<'db>(db: &'db dyn Db, class: StaticClassLiteral<'db>) -> bool {
    class
        .iter_mro(db, None)
        .skip(1)
        .filter_map(ClassBase::into_class)
        .any(|base| base.is_known(db, KnownClass::DjangoModel))
}

/// Infer a constructor keyword only when it is present. Bindings such as aliases
/// to previously constructed fields have no constructor keywords of their own.
fn constructor_keyword_type<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    module: &ParsedModuleRef,
    name: &str,
) -> Option<Type<'db>> {
    let value = match definition.kind(db) {
        DefinitionKind::Assignment(assignment) => assignment.value(module),
        DefinitionKind::AnnotatedAssignment(assignment) => assignment.value(module)?,
        _ => return None,
    };
    let keyword = value.as_call_expr()?.arguments.find_keyword(name)?;
    Some(definition_expression_type(db, definition, &keyword.value))
}

/// A Django model field. Each synthesized member reads only the constructor
/// keywords it needs from the field's definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
struct Field<'db> {
    definition: Definition<'db>,
    ty: Type<'db>,
}

#[salsa::tracked]
impl<'db> Field<'db> {
    fn from_definition(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        definition: Definition<'db>,
    ) -> Option<Self> {
        let ty = binding_type(db, definition);
        ty.nominal_class(db, env)?
            .iter_mro(db)
            .filter_map(ClassBase::into_class)
            .any(|base| base.is_known(db, KnownClass::DjangoField))
            .then_some(Self { definition, ty })
    }

    #[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
    fn keyword_type(self, db: &'db dyn Db, name: &'static str) -> Option<Type<'db>> {
        let module = parsed_module(db, self.definition.python_file(db)).load(db);
        constructor_keyword_type(db, self.definition, &module, name)
    }

    fn is_nullable(self, db: &'db dyn Db) -> bool {
        self.keyword_type(db, "null") == Some(Type::bool_literal(true))
    }
}

/// The bindings visible at the end of this class body, in symbol order.
fn own_bindings<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> impl Iterator<Item = (&'db Name, Definition<'db>)> {
    let table = place_table(db, class.body_scope(db));
    use_def_map(db, class.body_scope(db))
        .all_end_of_scope_symbol_bindings()
        .flat_map(move |(symbol_id, bindings)| {
            let name = table.symbol(symbol_id).name();
            bindings.filter_map(move |binding| {
                binding
                    .binding
                    .definition()
                    .map(|definition| (name, definition))
            })
        })
}

/// Index live bindings by their effective Django name without inferring every field.
/// Only an explicit `name=` can change the assignment name. Keep candidates in
/// binding order so that lookup finds the first one that is a Django field.
#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
fn own_field_definitions<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> FxHashMap<Name, SmallVec<[Definition<'db>; 1]>> {
    let module = parsed_module(db, class.body_scope(db).python_file(db)).load(db);
    let mut by_name = FxHashMap::default();
    for (name, definition) in own_bindings(db, class) {
        let name = constructor_keyword_type(db, definition, &module, "name")
            .and_then(Type::as_string_literal)
            .map(|name| name.value(db))
            .filter(|name| !name.is_empty())
            .unwrap_or(name);
        by_name
            .entry(Name::new(name))
            .or_insert_with(SmallVec::new)
            .push(definition);
    }
    by_name
}

/// Find a field by its effective name in this class body.
fn own_field<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
    name: &str,
) -> Option<Field<'db>> {
    let env = ProgramEnvironment::from_scope(class.body_scope(db));
    own_field_definitions(db, class)
        .get(name)?
        .iter()
        .find_map(|&definition| Field::from_definition(db, &env, definition))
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
        let Some((meta_base, _)) = meta_base.static_class_literal(db) else {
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

/// Provides synthesized attributes and methods for Django models.
pub(in crate::types) fn synthesized_member<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    // A quick filter on the name, so that we can return quickly for almost all attribute names.
    if !(matches!(name, "id" | "pk")
        || name.ends_with("_id")
        || name.starts_with("get_") && name.ends_with("_display")
        || name.starts_with("get_next_by_")
        || name.starts_with("get_previous_by_"))
    {
        return None;
    }
    if !is_model(db, class) {
        return None;
    }
    match name {
        "id" | "pk" => primary_key_member(db, env, class, specialization, name),
        _ => display_method(db, env, class, specialization, name)
            .or_else(|| date_navigation_method(db, env, class, specialization, name))
            .or_else(|| foreign_key_id_member(db, env, class, specialization, name)),
    }
}

/// Synthesize `id` and `pk` attributes for Django models.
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
fn primary_key_member<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    // Explicit `id` or `pk` attributes on base classes take precedence over a synthesized
    // attribute on this model.
    if class
        .iter_mro(db, specialization)
        .filter_map(ClassBase::into_class)
        .filter_map(|base| base.static_class_literal(db))
        .filter(|(base, _)| !base.is_known(db, KnownClass::DjangoModel))
        .any(|(base, _)| !class_member(db, base.body_scope(db), name).is_undefined())
    {
        return None;
    }

    for (base, specialization) in class
        .iter_mro(db, specialization)
        .filter_map(ClassBase::into_class)
        .filter_map(|base| base.static_class_literal(db))
    {
        if base.is_known(db, KnownClass::DjangoModel) {
            break;
        }
        if let Some(field) = own_primary_key(db, base) {
            return (name == "pk").then(|| {
                foreign_key_id_type(db, env, field, specialization)
                    .unwrap_or_else(|| field.ty.apply_optional_specialization(db, specialization))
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

/// Find the first field constructed with `primary_key=True` in this class body.
///
/// Check for the keyword before inferring the binding so that looking up `.pk` or `.id`
/// doesn't require inferring unrelated fields.
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn own_primary_key<'db>(db: &'db dyn Db, class: StaticClassLiteral<'db>) -> Option<Field<'db>> {
    let scope = class.body_scope(db);
    let env = ProgramEnvironment::from_scope(scope);
    let module = parsed_module(db, scope.python_file(db)).load(db);
    own_bindings(db, class).find_map(|(_, definition)| {
        if constructor_keyword_type(db, definition, &module, "primary_key")?
            != Type::bool_literal(true)
        {
            return None;
        }
        Field::from_definition(db, &env, definition)
    })
}

/// Synthesize `<field>_id` attributes for foreign keys using the referenced field's type.
///
/// For example, `Book().author_id` has type `int`, matching `Author`'s automatic primary key:
/// ```py
/// class Author(models.Model):
///     pass
///
/// class Book(models.Model):
///     author = models.ForeignKey(Author, on_delete=models.CASCADE)
/// ```
fn foreign_key_id_member<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    let field_name = name.strip_suffix("_id")?;
    let field = own_field(db, class, field_name)?;
    foreign_key_id_type(db, env, field, specialization)
}

/// Return a relation field's stored ID type, used by both `<field>_id` and `pk`.
fn foreign_key_id_type<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    field: Field<'db>,
    specialization: Option<Specialization<'db>>,
) -> Option<Type<'db>> {
    let field_ty = field.ty.apply_optional_specialization(db, specialization);
    let foreign_key = KnownClass::DjangoForeignKey.try_to_class_literal(db, env)?;
    if !field_ty
        .nominal_class(db, env)?
        .is_subtype_of_class_literal(db, foreign_key.into())
    {
        return None;
    }

    // django-types represents a foreign key declared with `null=True` as
    // `ForeignKey[Author | None]`, so its `related_model` attribute has type
    // `type[Author | None]`. Remove `None` from the instance type before looking up `pk`
    // (or `to_field`) on `Author`. If `null=True`, add `None` to the
    // resulting ID type: for example, an integer primary key becomes `int | None`.
    let related_model = field_ty
        .member(db, env, "related_model")
        .place
        .ignore_possibly_undefined()?
        .to_instance_approximation(db, env)?
        .filter_union(db, env, |ty| !ty.is_none(db));
    let target_name = field
        .keyword_type(db, "to_field")
        .and_then(Type::as_string_literal)
        .map_or("pk", |name| name.value(db));
    let id_ty = related_model
        .member(db, env, target_name)
        .place
        .ignore_possibly_undefined()?;
    Some(if field.is_nullable(db) {
        UnionType::from_elements(db, env, [id_ty, Type::none(db, env)])
    } else {
        id_ty
    })
}

/// Synthesize `get_<field>_display()` for fields with `choices` defined.
fn display_method<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    let field_name = name.strip_circumfix("get_", "_display")?;
    let field = own_field(db, class, field_name)?;
    if field.keyword_type(db, "choices")?.is_none(db) {
        return None;
    }

    // Construct `def get_<field>_display(self: MyModel) -> str`.
    let self_ty = Type::instance(
        db,
        env,
        class.apply_optional_specialization(db, specialization),
    );
    let signature = Signature::new(
        Parameters::standard([
            Parameter::positional_or_keyword(Name::new_static("self")).with_annotated_type(self_ty)
        ]),
        KnownClass::Str.to_instance(db, env),
    );
    Some(Type::function_like_callable(db, signature))
}

/// Synthesize `get_next_by_<field>()` and `get_previous_by_<field>()` for non-nullable date fields.
fn date_navigation_method<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    specialization: Option<Specialization<'db>>,
    name: &str,
) -> Option<Type<'db>> {
    let field_name = name
        .strip_prefix("get_next_by_")
        .or_else(|| name.strip_prefix("get_previous_by_"))?;
    let field = own_field(db, class, field_name)?;
    // We add these methods for all field types that inherit from `DateField`, like `DateTimeField`.
    let date_field = KnownClass::DjangoDateField.try_to_class_literal(db, env)?;
    let field_class = field.ty.nominal_class(db, env)?;
    if !field_class.is_subtype_of_class_literal(db, date_field.into()) || field.is_nullable(db) {
        return None;
    }

    // Construct `def get_{next,previous}_by_<field>(self: Self, /, **kwargs: Any) -> Self`.
    let self_typevar = BoundTypeVarInstance::synthetic_self(
        db,
        SelfTypeVarOrigin::Class(class.into()),
        Type::instance(
            db,
            env,
            class.apply_optional_specialization(db, specialization),
        ),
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
    Some(Type::function_like_callable(db, signature))
}
