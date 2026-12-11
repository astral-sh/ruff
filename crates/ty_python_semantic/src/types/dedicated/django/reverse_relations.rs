//! Django installs reverse descriptors on the target of a relation. The target need
//! not import the source, so looking up a member can require discovering other apps.

use ruff_python_ast::{ExprCall, name::Name};
use ty_module_resolver::{
    KnownModule, ModuleName, ModuleResolveMode, file_to_module, first_party_module_candidates,
    resolve_module_confident,
};
use ty_python_core::{
    Program, ProgramFile,
    definition::{Definition, DefinitionKind},
    global_scope, semantic_index, use_def_map,
};

use super::{model_metadata, own_model_fields};
use crate::place::{explicit_global_symbol, known_module_symbol};
use crate::types::{
    ClassBase, ClassLiteral, KnownClass, StaticClassLiteral, Type, binding_type,
    definition_expression_type,
};
use crate::{Db, FxIndexMap, FxIndexSet, ProgramEnvironment};

type Descriptors<'db> = FxIndexMap<Name, Type<'db>>;
type ReverseRelations<'db> = FxIndexMap<StaticClassLiteral<'db>, Descriptors<'db>>;

pub(super) fn reverse_descriptors<'db>(
    db: &'db dyn Db,
    class: StaticClassLiteral<'db>,
) -> impl Iterator<Item = &'db Descriptors<'db>> {
    let file = class.program_file(db);
    let program = file.program(db);
    // Also handle models defined together outside a conventional Django app.
    let local = (!model_files(db, program).contains(&file)).then(|| module_relations(db, file));
    project_relations(db, program)
        .get(&class)
        .into_iter()
        .chain(local.and_then(|relations| relations.get(&class)))
}

/// Django imports each installed app's `models` module. Without evaluating settings,
/// consider first-party modules named `models` and their submodules.
#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
fn model_files<'db>(db: &'db dyn Db, program: Program<'db>) -> FxIndexSet<ProgramFile<'db>> {
    let mut files = FxIndexSet::default();
    let env = program.resolver_environment(db);
    let mut modules: Vec<_> = first_party_module_candidates(db, env, "models")
        .into_iter()
        .filter_map(|name| resolve_module_confident(db, env, &name))
        .collect();
    while let Some(module) = modules.pop() {
        let first_party = match module.search_path(db) {
            Some(path) => path.is_first_party(),
            // A namespace package can span multiple search paths.
            None => module
                .package_directories(db, ModuleResolveMode::Typing)
                .is_some_and(|dirs| {
                    program
                        .search_paths(db)
                        .first_party_roots()
                        .any(|root| dirs.iter().any(|dir| dir.starts_with(root)))
                }),
        };
        if !first_party {
            continue;
        }
        if module.kind(db).is_package() {
            modules.extend_from_slice(module.all_submodules(db));
        }
        if let Some(file) = module.file(db) {
            files.insert(program.program_file(db, file));
        }
    }
    files
}

// Inferring a field can itself require looking up a reverse relation.
#[salsa::tracked(returns(ref), cycle_initial=|_, _, _, _| ReverseRelations::default(), heap_size=ruff_memory_usage::heap_size)]
fn project_relations<'db>(db: &'db dyn Db, program: Program<'db>) -> ReverseRelations<'db> {
    let mut relations = ReverseRelations::default();
    for &file in model_files(db, program) {
        for (&target, fields) in module_relations(db, file) {
            relations
                .entry(target)
                .or_default()
                .extend(fields.iter().map(|(name, ty)| (name.clone(), *ty)));
        }
    }
    relations
}

/// A field on an abstract model contributes a relation for each concrete subclass.
#[salsa::tracked(returns(ref), cycle_initial=|_, _, _, _| ReverseRelations::default(), heap_size=ruff_memory_usage::heap_size)]
fn module_relations<'db>(db: &'db dyn Db, file: ProgramFile<'db>) -> ReverseRelations<'db> {
    let mut relations = ReverseRelations::default();
    // An app's `models.py` or `models/__init__.py` can expose models defined elsewhere.
    // We already scan each submodule for classes, so avoid inferring all of its imports.
    let include_imports = file_to_module(db, file.resolver_file(db))
        .is_some_and(|module| module.name(db).last_component() == "models");
    let definitions = use_def_map(db, global_scope(db, file))
        .all_end_of_scope_symbol_bindings()
        .flat_map(|(_, bindings)| bindings.filter_map(|binding| binding.binding.definition()));
    for definition in definitions {
        match definition.kind(db) {
            DefinitionKind::Class(_) => {}
            DefinitionKind::ImportFrom(_) if include_imports => {}
            _ => continue,
        }
        let Some(model) = binding_type(db, definition)
            .as_class_literal()
            .and_then(ClassLiteral::as_static)
        else {
            continue;
        };
        if !model.is_django_model(db) || model_metadata(db, model).is_abstract {
            continue;
        }
        let fields = model
            .iter_mro(db, None)
            .filter_map(ClassBase::into_class)
            .take_while(|base| !base.is_known(db, KnownClass::DjangoModel))
            .filter_map(|base| base.static_class_literal(db))
            .filter(|&base| base == model || model_metadata(db, base).is_abstract)
            .flat_map(|base| own_model_fields(db, base));
        for relation in fields.filter_map(|field| field.relation.as_deref()) {
            if let Some((target, name, descriptor)) = relation.descriptor(db, model) {
                relations
                    .entry(target)
                    .or_default()
                    .insert(name, descriptor);
            }
        }
    }
    relations
}

fn relation_target<'db>(
    db: &'db dyn Db,
    source: StaticClassLiteral<'db>,
    to: Type<'db>,
) -> Option<StaticClassLiteral<'db>> {
    let Some(literal) = to.as_string_literal() else {
        return to.as_class_literal()?.as_static();
    };
    let name = literal.value(db);
    if name == "self" {
        return Some(source);
    }

    // Approximate an app label by its import name.
    let file = source.program_file(db);
    let (file, name) = if let Some((app, name)) = name.split_once('.') {
        let module = resolve_module_confident(
            db,
            file.program(db).resolver_environment(db),
            &ModuleName::new(&format!("{app}.models"))?,
        )?;
        (file.program(db).program_file(db, module.file(db)?), name)
    } else {
        (file, name)
    };
    explicit_global_symbol(db, semantic_index(db, file), name)
        .place
        .ignore_possibly_undefined()?
        .as_class_literal()?
        .as_static()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
enum Kind {
    ForeignKey,
    OneToOne,
    ManyToMany,
}

#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct Relation<'db> {
    kind: Kind,
    to: Type<'db>,
    related_name: Option<Name>,
}

impl<'db> Relation<'db> {
    pub(super) fn from_call(
        db: &'db dyn Db,
        field: Definition<'db>,
        call: &ExprCall,
    ) -> Option<Self> {
        let class = definition_expression_type(db, field, &call.func)
            .as_class_literal()?
            .as_static()?;
        let kind = match class.name(db).as_str() {
            "ForeignKey" => Kind::ForeignKey,
            "OneToOneField" => Kind::OneToOne,
            "ManyToManyField" => Kind::ManyToMany,
            _ => return None,
        };
        if !file_to_module(db, class.program_file(db).resolver_file(db))?
            .is_known(db, KnownModule::DjangoDbModelsFieldsRelated)
        {
            return None;
        }
        let to =
            definition_expression_type(db, field, call.arguments.find_argument_value("to", 0)?);
        let related_name = if let Some(keyword) = call.arguments.find_keyword("related_name") {
            let name = definition_expression_type(db, field, &keyword.value)
                .as_string_literal()?
                .value(db);
            if name.ends_with('+') {
                return None;
            }
            Some(Name::new(name))
        } else {
            None
        };
        Some(Self {
            kind,
            to,
            related_name,
        })
    }

    fn descriptor(
        &self,
        db: &'db dyn Db,
        source: StaticClassLiteral<'db>,
    ) -> Option<(StaticClassLiteral<'db>, Name, Type<'db>)> {
        let target = relation_target(db, source, self.to)?;
        let name = self.related_name.clone().unwrap_or_else(|| {
            let mut name = source.name(db).to_lowercase();
            if self.kind != Kind::OneToOne {
                name.push_str("_set");
            }
            Name::new(name)
        });

        // Let django-stubs handle descriptor binding for both class and instance access.
        let env = &ProgramEnvironment::from_scope(source.body_scope(db));
        let source = Type::instance(db, env, source.default_specialization(db));
        let (descriptor, args) = match self.kind {
            Kind::ForeignKey => ("ReverseManyToOneDescriptor", [Some(source), None]),
            Kind::ManyToMany => ("ManyToManyDescriptor", [Some(source), None]),
            Kind::OneToOne => {
                let target = Type::instance(db, env, target.default_specialization(db));
                ("ReverseOneToOneDescriptor", [Some(target), Some(source)])
            }
        };
        let descriptor = known_module_symbol(
            db,
            env,
            KnownModule::DjangoDbModelsFieldsRelatedDescriptors,
            descriptor,
        )
        .place
        .ignore_possibly_undefined()?
        .as_class_literal()?;
        // Use the stubs' defaults for any remaining type parameters, such as the queryset.
        let class = descriptor.apply_specialization(db, |context| {
            context.specialize_partial(
                db,
                (0..context.len(db)).map(|i| args.get(i).copied().flatten()),
            )
        });
        Some((target, name, Type::instance(db, env, class)))
    }
}
