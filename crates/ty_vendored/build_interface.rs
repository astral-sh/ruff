//! Compile the bundled archive itself, so node IDs, symbol slots and scope IDs
//! correspond to exactly the bytes shipped to the checker.
use std::fmt::Write as _;
use std::path::Path;

use path_slash::PathExt;
use ruff_db::files::{File, Files, vendored_path_to_file};
use ruff_db::parsed::parsed_module;
use ruff_db::system::{InMemorySystem, System};
use ruff_db::vendored::VendoredFileSystem;
use ruff_python_ast as ast;
use ruff_python_ast::HasNodeIndex;
use ruff_python_ast::visitor::Visitor;
use ty_python_core::interface::{InterfaceParameterKind, SourceDefinition};
use ty_python_core::platform::PythonPlatform;
use ty_python_core::program::{Program, ProgramSettings};
use ty_python_core::scope::NodeWithScopeRef;
use ty_python_core::{FileScopeId, SemanticIndex, semantic_index};

#[salsa::db]
#[derive(Clone)]
struct Compiler {
    storage: salsa::Storage<Self>,
    files: Files,
    system: InMemorySystem,
    vendored: VendoredFileSystem,
}

#[salsa::db]
impl salsa::Database for Compiler {}

#[salsa::db]
impl ruff_db::Db for Compiler {
    fn vendored(&self) -> &VendoredFileSystem {
        &self.vendored
    }
    fn system(&self) -> &dyn System {
        &self.system
    }
    fn files(&self) -> &Files {
        &self.files
    }
}

#[salsa::db]
impl ty_module_resolver::Db for Compiler {}

#[salsa::db]
impl ty_python_core::Db for Compiler {
    fn should_check_file(&self, _: File) -> bool {
        false
    }
}

// Star imports introduce symbol slots from other files. Their contents can
// differ when a project supplies its own modules or typeshed.
#[derive(Default)]
struct HasStarImport(bool);
impl<'a> Visitor<'a> for HasStarImport {
    fn visit_alias(&mut self, alias: &'a ast::Alias) {
        self.0 |= alias.name.as_str() == "*";
    }
}

fn annotation(expr: &ast::Expr, index: &SemanticIndex) -> Option<&'static str> {
    if expr.is_none_literal_expr() {
        return Some("None");
    }
    let name = expr.as_name_expr()?.id.as_str();
    if index
        .place_table(FileScopeId::global())
        .symbol_by_name(name)
        .is_some_and(|symbol| symbol.is_bound() || symbol.is_declared())
    {
        return None;
    }
    ["str", "int", "bool", "bytes", "object", "float", "complex"]
        .into_iter()
        .find(|candidate| *candidate == name)
}

fn compile_function<'db>(
    db: &'db Compiler,
    index: &SemanticIndex<'db>,
    f: &ast::StmtFunctionDef,
) -> Option<String> {
    let is_stub_body = f.body.iter().all(|stmt| {
        matches!(stmt, ast::Stmt::Expr(e) if e.value.is_ellipsis_literal_expr() || e.value.is_string_literal_expr())
    });
    if f.is_async
        || !f.decorator_list.is_empty()
        || f.type_params.is_some()
        || f.parameters.vararg.is_some()
        || f.parameters.kwarg.is_some()
        || !is_stub_body
    {
        return None;
    }
    let global = FileScopeId::global();
    let table = index.place_table(global);
    let name = f.name.as_str();
    let symbol = table.symbol_id(name)?;
    let definition = index.expect_single_definition(f);
    if table.symbol(symbol).is_reassigned()
        || index
            .use_def_map(global)
            .end_of_scope_symbol_bindings(symbol)
            .single_unconstrained_binding()
            != Some(definition)
        || !index
            .use_def_map(global)
            .end_of_scope_symbol_declarations(symbol)
            .map(|d| d.declaration.definition())
            .eq([Some(definition)])
    {
        return None;
    }
    let returns = annotation(f.returns.as_deref()?, index)?;
    let body = index.node_scope(NodeWithScopeRef::Function(f)).as_u32();
    let source = SourceDefinition::from_node(f, symbol, true);
    let mut out = format!(
        "InterfaceFunction {{ name: {name:?}, source: {source:?}, body: {body}, returns: {returns:?}, parameters: &["
    );
    for (params, kind) in [
        (
            &f.parameters.posonlyargs,
            InterfaceParameterKind::PositionalOnly,
        ),
        (
            &f.parameters.args,
            InterfaceParameterKind::PositionalOrKeyword,
        ),
        (
            &f.parameters.kwonlyargs,
            InterfaceParameterKind::KeywordOnly,
        ),
    ] {
        for p in params {
            if p.uses_pep_484_positional_only_convention() {
                return None;
            }
            let annotation = annotation(p.parameter.annotation.as_deref()?, index)?;
            let name = p.parameter.name.as_str();
            let symbol = index
                .expect_single_definition(&p.parameter)
                .place(db)
                .expect_symbol();
            let source = SourceDefinition::from_node(p, symbol, false);
            let has_default = p.default().is_some();
            write!(out, "InterfaceParameter {{ name: {name:?}, source: {source:?}, annotation: {annotation:?}, kind: InterfaceParameterKind::{kind:?}, has_default: {has_default} }},").unwrap();
        }
    }
    out.push_str("] },");
    Some(out)
}

pub(super) fn compile(archive: &Path, out_dir: &Path) {
    let db = Compiler {
        storage: salsa::Storage::default(),
        files: Files::default(),
        system: InMemorySystem::default(),
        vendored: VendoredFileSystem::new(std::fs::read(archive).unwrap()).unwrap(),
    };
    let mut settings = ProgramSettings::empty(&db.vendored);
    settings.python_version.version = ast::PythonVersion::PY311;
    settings.python_platform = PythonPlatform::Identifier("linux".into());
    let program = Program::from_settings(&db, &settings);
    let mut modules = Vec::new();
    for entry in walkdir::WalkDir::new(super::TYPESHED_SOURCE_DIR) {
        let entry = entry.unwrap();
        if entry.path().extension().is_none_or(|ext| ext != "pyi") {
            continue;
        }
        let path = entry
            .path()
            .strip_prefix(super::TYPESHED_SOURCE_DIR)
            .unwrap()
            .to_slash()
            .unwrap();
        let file = program.program_file(&db, vendored_path_to_file(&db, path.as_ref()).unwrap());
        let module = parsed_module(&db, file.python_file(&db)).load(&db);
        let mut star = HasStarImport::default();
        star.visit_body(&module.syntax().body);
        if star.0 || !module.has_valid_syntax() {
            continue;
        }
        let mut functions = Vec::new();
        let mut scopes = vec![0];
        let mut nodes = Vec::new();
        for stmt in &module.syntax().body {
            if let ast::Stmt::FunctionDef(f) = stmt {
                let index = semantic_index(&db, file);
                if let Some(entry) = compile_function(&db, index, f) {
                    functions.push((f.name.as_str(), entry));
                    scopes.push(index.node_scope(NodeWithScopeRef::Function(f)).as_u32());
                    nodes.push(f.node_index().load().as_u32().unwrap());
                    nodes.extend(
                        f.parameters
                            .posonlyargs
                            .iter()
                            .chain(&f.parameters.args)
                            .chain(&f.parameters.kwonlyargs)
                            .map(|p| p.node_index().load().as_u32().unwrap()),
                    );
                }
            }
        }
        if functions.is_empty() {
            continue;
        }
        nodes.sort_unstable();
        scopes.sort_unstable();
        functions.sort_unstable_by_key(|(name, _)| *name);
        let functions: String = functions.into_iter().map(|(_, entry)| entry).collect();
        modules.push((
            path.to_string(),
            format!("ModuleInterface {{ path: {path:?}, functions: &[{functions}], scopes: &{scopes:?}, nodes: &{nodes:?} }},\n"),
        ));
    }
    modules.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let modules: String = modules.into_iter().map(|(_, entry)| entry).collect();
    std::fs::write(out_dir.join("interfaces.rs"), format!("&[{modules}]")).unwrap();
}
