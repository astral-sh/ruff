//! Resolve an individual bundled stub function without loading its syntax tree.
//! Syntax-dependent operations (docstrings, source spans, default expressions)
//! can still ask for the ordinary index using the same source identities.

use ruff_python_ast::name::Name;
use ty_python_core::interface::{InterfaceParameterKind, interface_scope, module_interface};
use ty_python_core::scope::ScopeId;
use ty_python_core::{FileScopeId, ProgramFile};

use crate::place::{Place, implicit_builtins_symbol};
use crate::types::function::{
    FunctionDecorators, FunctionLiteral, FunctionType, KnownFunction, OverloadLiteral,
};
use crate::types::infer::InferenceFlags;
use crate::types::{KnownClass, Parameter, Parameters, Signature, Type};
use crate::{Db, ProgramEnvironment};

pub(crate) fn import<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    name: &str,
) -> Option<Place<'db>> {
    let entry = module_interface(db, file)?.function(name)?;
    let global = interface_scope(db, file, FileScopeId::global());
    let definition = entry.source.definition(db, global);
    if KnownFunction::try_from_definition_and_name(db, definition, name).is_some() {
        return None;
    }
    let body = interface_scope(db, file, FileScopeId::from_u32(entry.body));
    let overload = OverloadLiteral::new(
        db,
        Name::new_static(entry.name),
        None,
        body,
        FunctionDecorators::empty(),
        None,
        None,
        true,
    );
    let literal = FunctionLiteral::from_interface(db, overload);
    tracing::debug!(path = %file.file(db).path(db), name, "compiled stub import");
    Some(
        Place::declared(Type::FunctionLiteral(FunctionType::new(db, literal, None)))
            .with_definition(definition),
    )
}

fn annotation<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    global: ScopeId<'db>,
    name: &str,
) -> Option<Type<'db>> {
    let expected = match name {
        "None" => return Some(Type::none(db, env)),
        "bool" => KnownClass::Bool,
        "bytes" => KnownClass::Bytes,
        "complex" => KnownClass::Complex,
        "float" => KnownClass::Float,
        "int" => KnownClass::Int,
        "object" => KnownClass::Object,
        "str" => KnownClass::Str,
        _ => return None,
    };
    // A project can override implicit builtins. Resolve them in this program
    // and only lower a signature directly when the expected class is visible.
    let place = implicit_builtins_symbol(db, env, name).place;
    if !place.is_definitely_bound() {
        return None;
    }
    let ty = place.ignore_possibly_undefined()?;
    if ty.as_class_literal()?.known(db)? != expected {
        return None;
    }
    ty.in_type_expression(db, global, None, InferenceFlags::empty())
        .ok()
}

pub(super) fn signature<'db>(
    db: &'db dyn Db,
    overload: OverloadLiteral<'db>,
    file: ProgramFile<'db>,
) -> Option<Signature<'db>> {
    let entry = module_interface(db, file)?.function(overload.name(db))?;
    let body = overload.body_scope(db);
    if body.file_scope_id(db).as_u32() != entry.body || overload.known(db).is_some() {
        return None;
    }
    let global = interface_scope(db, file, FileScopeId::global());
    let definition = entry.source.definition(db, global);
    let env = ProgramEnvironment::from_file(file);
    let returns = annotation(db, &env, global, entry.returns)?;
    let parameters = entry
        .parameters
        .iter()
        .map(|p| {
            let name = Name::new_static(p.name);
            let definition = p.source.definition(db, body);
            let mut parameter = match p.kind {
                InterfaceParameterKind::PositionalOnly => Parameter::positional_only(Some(name)),
                InterfaceParameterKind::PositionalOrKeyword => {
                    Parameter::positional_or_keyword(name)
                }
                InterfaceParameterKind::KeywordOnly => Parameter::keyword_only(name),
            }
            .with_definition(Some(definition))
            .with_annotated_type(annotation(db, &env, global, p.annotation)?);
            if p.has_default {
                parameter = parameter.with_deferred_default(definition);
            }
            Some(parameter)
        })
        .collect::<Option<Vec<_>>>()?;
    tracing::debug!(path = %file.file(db).path(db), name = entry.name, "compiled stub signature");
    Some(
        Signature::new(Parameters::from_source(db, parameters), returns)
            .with_definition(Some(definition)),
    )
}

#[cfg(test)]
mod tests {
    use ruff_db::files::{system_path_to_file, vendored_path_to_file};
    use ruff_db::parsed::parsed_module;
    use ruff_db::testing::assert_function_query_was_not_run;
    use ruff_python_ast::PythonVersion;
    use ty_python_core::platform::PythonPlatform;
    use ty_python_core::{global_scope, semantic_index};

    use super::*;
    use crate::db::tests::TestDbBuilder;
    use crate::place::{ConsideredDefinitions, symbol};
    use crate::types::check_types;
    use crate::types::signatures::ReturnCallableTypeVarScope;

    fn builder() -> TestDbBuilder<'static> {
        TestDbBuilder::new()
            .with_python_version(PythonVersion::PY311)
            .with_python_platform(PythonPlatform::Identifier("linux".into()))
    }

    #[test]
    fn real_import_and_call_leave_stub_unparsed() -> anyhow::Result<()> {
        let mut db = builder()
            .with_file(
                "/src/main.py",
                "from keyword import iskeyword\nx: bool = iskeyword('class')\n",
            )
            .build()?;
        let main = system_path_to_file(&db, "/src/main.py")?;
        let keyword = vendored_path_to_file(&db, "stdlib/keyword.pyi")?;
        let diagnostics = check_types(&db, db.program_file(main));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let events = db.take_salsa_events();
        let file = db.program_file(keyword);
        assert_function_query_was_not_run(&db, semantic_index, file, &events);
        assert_function_query_was_not_run(&db, parsed_module, file.python_file(&db), &events);
        Ok(())
    }

    #[test]
    fn compiled_entries_match_full_lookup_and_source_signatures() -> anyhow::Result<()> {
        let db = builder().build()?;
        let mut checked = 0;
        for module in ty_vendored::interfaces() {
            let file = db.program_file(vendored_path_to_file(&db, module.path)?);
            for entry in module.functions {
                let Some(direct) = import(&db, file, entry.name) else {
                    continue;
                };
                let function = direct
                    .ignore_possibly_undefined()
                    .unwrap()
                    .as_function_literal()
                    .unwrap();
                let overload = function.literal(&db).last_definition;
                let direct_signature = signature(&db, overload, file).unwrap();
                let full = symbol(
                    &db,
                    global_scope(&db, file),
                    entry.name,
                    ConsideredDefinitions::EndOfScope,
                );
                assert_eq!(direct, full.place, "{} {}", module.path, entry.name);
                assert!(full.qualifiers.is_empty());
                let full_signature =
                    overload.raw_signature(&db, ReturnCallableTypeVarScope::Public);
                assert_eq!(
                    direct_signature, full_signature,
                    "{} {}",
                    module.path, entry.name
                );
                checked += 1;
            }
        }
        assert!(checked > 0);
        Ok(())
    }

    #[test]
    fn nonmatching_files_environments_and_names_fall_back() -> anyhow::Result<()> {
        for setup in [
            builder().with_python_version(PythonVersion::PY312),
            builder().with_python_platform(PythonPlatform::Identifier("win32".into())),
        ] {
            let db = setup.build()?;
            let file = db.program_file(vendored_path_to_file(&db, "stdlib/keyword.pyi")?);
            assert!(import(&db, file, "iskeyword").is_none());
        }
        let db = builder()
            .with_file("/src/keyword.pyi", "def iskeyword(x: str) -> int: ...")
            .build()?;
        let local = db.program_file(system_path_to_file(&db, "/src/keyword.pyi")?);
        let bundled = db.program_file(vendored_path_to_file(&db, "stdlib/keyword.pyi")?);
        assert!(import(&db, local, "iskeyword").is_none());
        assert!(import(&db, bundled, "kwlist").is_none());
        assert!(import(&db, bundled, "missing").is_none());
        Ok(())
    }
}
