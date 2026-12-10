use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_python_ast::{self as ast, Expr};
use rustc_hash::FxHashSet;
use ty_module_resolver::{
    ImportingFile, Module, ModuleName, SearchPath, resolve_module, resolve_real_shadowable_module,
};
use ty_python_core::{ProgramFile, SemanticIndex, semantic_index};

use crate::Db;
use crate::types::{InferredImport, KnownFunction, Type, binding_type};

#[derive(Default)]
pub(super) struct ImportedModules<'db> {
    pub(super) modules: FxHashSet<Module<'db>>,
    /// Imports that ty couldn't resolve but the project manager may still identify by name.
    pub(super) unresolved: FxHashSet<ModuleName>,
    /// An unreadable file, syntax error, or unknown import target can hide uses of any package.
    pub(super) incomplete: bool,
}

pub(super) fn collect_imports<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    inferred: &[InferredImport],
) -> ImportedModules<'db> {
    let parsed = parsed_module(db, file.python_file(db)).load_then_clear_on_drop(db);
    if parsed.has_syntax_errors() || source_text(db, file.file(db)).read_error().is_some() {
        return ImportedModules {
            incomplete: true,
            ..ImportedModules::default()
        };
    }

    let mut collector = ImportCollector {
        db,
        index: semantic_index(db, file),
        importing_file: file.as_importing_file(db),
        imports: ImportedModules::default(),
    };
    for &import in inferred {
        match import {
            InferredImport::Statement(node) => match parsed.get_by_index(node) {
                ast::AnyRootNodeRef::Stmt(ast::Stmt::Import(import)) => {
                    for alias in &import.names {
                        collector.record(ModuleName::new(&alias.name), &[]);
                    }
                }
                ast::AnyRootNodeRef::Stmt(ast::Stmt::ImportFrom(import)) => {
                    let name =
                        ModuleName::from_import_statement(db, collector.importing_file, import);
                    collector.record(name.ok(), &import.names);
                }
                _ => collector.imports.incomplete = true,
            },
            InferredImport::Call { node, function } => {
                if let ast::AnyRootNodeRef::Expr(Expr::Call(call)) = parsed.get_by_index(node) {
                    collector.import_call(call, function);
                } else {
                    collector.imports.incomplete = true;
                }
            }
        }
        if collector.imports.incomplete {
            break;
        }
    }
    collector.imports
}

struct ImportCollector<'db> {
    db: &'db dyn Db,
    index: &'db SemanticIndex<'db>,
    importing_file: ImportingFile<'db>,
    imports: ImportedModules<'db>,
}

impl<'db> ImportCollector<'db> {
    fn record_parents(&mut self, name: &ModuleName) -> Option<&'db SearchPath> {
        let mut nearest_parent = None;
        // Importing a submodule runs `__init__.py` for each regular parent package.
        // Counting a namespace package would also mark unrelated distributions as used.
        for (parent, path) in parents_with_search_paths(self.db, self.importing_file, name) {
            nearest_parent.get_or_insert(path);
            self.imports.modules.insert(parent);
        }
        nearest_parent
    }

    fn record(&mut self, name: Option<ModuleName>, from_names: &[ast::Alias]) {
        let Some(name) = name else {
            self.imports.incomplete = true;
            return;
        };
        let db = self.db;
        let ancestor = self.record_parents(&name);
        let Some(parent) = resolve_target(db, self.importing_file, &name) else {
            if can_import_installed_child(ancestor) {
                // Without a Python module or stub, ty can't distinguish an attribute of the
                // parent from a child module supplied by another distribution.
                self.imports.unresolved.extend(
                    from_names
                        .iter()
                        .filter_map(|alias| child_name(&name, alias)),
                );
                self.imports.unresolved.insert(name);
            }
            return;
        };
        if from_names.is_empty() {
            self.imports.modules.insert(parent);
            return;
        }

        let path = parent.search_path(db);
        let allow_unresolved_child = can_import_installed_child(path.or(ancestor));
        // Attribute lookup follows the module used for type checking, which can be a stub.
        let typing_parent = resolve_module(db, self.importing_file, &name).unwrap_or(parent);
        // A namespace package has no initializer to run. For example, if `a-lib` provides
        // `shared.a` and `b-lib` provides `shared.b`, `from shared import a` uses only
        // `a-lib`. Counting `shared` itself would mark both distributions as used.
        let mut uses_parent = path.is_some();
        for alias in from_names {
            if !self.record_child(typing_parent, alias, allow_unresolved_child) {
                uses_parent = true;
            }
        }
        if uses_parent {
            self.imports.modules.insert(parent);
        }
    }

    fn record_child(
        &mut self,
        module: Module<'db>,
        alias: &ast::Alias,
        allow_unresolved: bool,
    ) -> bool {
        let db = self.db;
        if !module.kind(db).is_package() {
            return false;
        }
        let Some(name) = child_name(module.name(db), alias) else {
            return false;
        };
        let child = resolve_target(db, self.importing_file, &name);
        if child.is_none() && !allow_unresolved {
            return false;
        }
        let Some(definition) = self.index.try_definition(db, alias) else {
            self.imports.incomplete = true;
            return false;
        };
        // A package attribute can take precedence over a submodule of the same name.
        match (child, binding_type(db, definition)) {
            (Some(child), Type::ModuleLiteral(literal)) if literal.module(db).name(db) == &name => {
                self.imports.modules.insert(child);
                true
            }
            // The project manager may know which distribution owns a native extension
            // that ty can't resolve. If the parent is a namespace package, we can fall
            // back to the distributions that provide it.
            (None, Type::Dynamic(_) | Type::Divergent(_)) => {
                self.imports.unresolved.insert(name);
                true
            }
            // An `Any` export or a cyclic binding doesn't settle which module was used.
            (Some(child), Type::Dynamic(_) | Type::Divergent(_)) => {
                self.imports.modules.insert(child);
                false
            }
            _ => false,
        }
    }

    fn import_call(&mut self, call: &ast::ExprCall, function: KnownFunction) {
        let arguments = &call.arguments;
        let name = arguments.find_argument_value("name", 0);
        let unpacked = arguments
            .iter_source_order()
            .any(ast::ArgOrKeyword::is_variadic);
        if (name.is_none() && !unpacked)
            || name.is_some_and(|name| name.is_literal_expr() && !name.is_string_literal_expr())
        {
            return;
        }
        match function {
            KnownFunction::ImportModule => {}
            KnownFunction::DunderImport => {
                // We only resolve absolute imports. `level` must be a literal `0` or `False`,
                // or default to zero. If `*args` or `**kwargs` could supply `level`, we
                // can't assume the default.
                let absolute = match arguments.find_argument_value("level", 4) {
                    None => !unpacked,
                    Some(Expr::NumberLiteral(ast::ExprNumberLiteral {
                        value: ast::Number::Int(level),
                        ..
                    })) => *level == 0,
                    Some(Expr::BooleanLiteral(level)) => !level.value,
                    _ => false,
                };
                if !absolute {
                    self.imports.incomplete = true;
                    return;
                }
                // A nonempty fromlist can also import children of the named package.
                self.imports.incomplete |= match arguments.find_argument_value("fromlist", 3) {
                    None => unpacked,
                    Some(Expr::NoneLiteral(_)) => false,
                    Some(Expr::List(list)) => !list.elts.is_empty(),
                    Some(Expr::Tuple(tuple)) => !tuple.elts.is_empty(),
                    _ => true,
                };
            }
            _ => return,
        }
        self.record(
            name.and_then(Expr::as_string_literal_expr)
                .and_then(|literal| ModuleName::new(literal.value.to_str())),
            &[],
        );
    }
}

/// Ownership follows the runtime module. Some imports, such as native extensions,
/// can only be resolved through a stub.
fn resolve_target<'db>(
    db: &'db dyn Db,
    importing_file: ImportingFile<'db>,
    name: &ModuleName,
) -> Option<Module<'db>> {
    resolve_real_shadowable_module(db, importing_file, name)
        .or_else(|| resolve_module(db, importing_file, name))
}

pub(super) fn parents_with_search_paths<'db>(
    db: &'db dyn Db,
    importing_file: ImportingFile<'db>,
    name: &ModuleName,
) -> impl Iterator<Item = (Module<'db>, &'db SearchPath)> {
    name.ancestors().skip(1).filter_map(move |ancestor| {
        let parent = resolve_target(db, importing_file, &ancestor)?;
        Some((parent, parent.search_path(db)?))
    })
}

pub(super) fn can_import_installed_child(parent: Option<&SearchPath>) -> bool {
    // If a local `requests` wins, `import requests.missing` cannot use an installed
    // distribution's `requests.missing` module.
    parent.is_none_or(|path| path.is_site_packages() || path.is_editable())
}

fn child_name(parent: &ModuleName, alias: &ast::Alias) -> Option<ModuleName> {
    Some(parent.join(&ModuleName::new(&alias.name)?))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use anyhow::Context;
    use itertools::Itertools;
    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem as _;
    use ty_module_resolver::ModuleName;
    use ty_python_core::{ProgramFile, semantic_index};

    use crate::Db;
    use crate::db::tests::TestDbBuilder;
    use crate::dependency::DependencyMetadata;
    use crate::types::infer_complete_scope_types;

    use super::{ImportedModules, collect_imports};

    fn script_imports<'db>(db: &'db dyn Db, file: ProgramFile<'db>) -> ImportedModules<'db> {
        let imports: Vec<_> = semantic_index(db, file)
            .independent_scopes()
            .flat_map(|scope| infer_complete_scope_types(db, scope).imports())
            .copied()
            .collect();
        collect_imports(db, file, &imports)
    }

    #[test]
    fn import_targets_follow_bindings_across_scopes() -> anyhow::Result<()> {
        let db = TestDbBuilder::new()
            .with_third_party_packages()
            .with_file(
                "/.venv/lib/python3.13/site-packages/ext/__init__.py",
                "from typing import Any\nmaybe: Any\n",
            )
            .with_file("/.venv/lib/python3.13/site-packages/ext/maybe.py", "")
            .with_file("/src/pkg/__init__.py", "import other as child\n")
            .with_file("/src/pkg/child.py", "")
            .with_file("/src/pkg/ns/present.py", "")
            .with_file("/src/ns/sub.py", "")
            .with_file("/src/other.py", "")
            .with_file(
                "/src/pkg/main.py",
                concat!(
                    "from typing import TYPE_CHECKING\n",
                    "if TYPE_CHECKING:\n    from ns import sub\n",
                    "def load():\n    from . import child\n",
                    "import pkg.missing\nfrom pkg import missing\n",
                    "from pkg.ns import missing\n",
                    "from ns import native_child\nfrom ext import native_child\n",
                    "from ext import maybe\n",
                    "from native import child\n",
                ),
            )
            .build()?;
        let file = system_path_to_file(&db, "/src/pkg/main.py")?;
        let imports = script_imports(&db, db.program_file(file));
        assert!(!imports.incomplete);
        let names: Vec<_> = imports
            .modules
            .iter()
            .map(|module| module.name(&db).as_str())
            .sorted_unstable()
            .collect();
        assert_eq!(
            names,
            ["ext", "ext.maybe", "ns.sub", "pkg", "pkg.ns", "typing"]
        );
        assert_eq!(
            imports
                .unresolved
                .iter()
                .map(ModuleName::as_str)
                .sorted_unstable()
                .collect::<Vec<_>>(),
            [
                "ext.native_child",
                "native",
                "native.child",
                "ns.native_child"
            ]
        );
        let shadowed_name = ModuleName::new_static("pkg.ns").context("valid module name")?;
        let metadata = DependencyMetadata {
            distributions: BTreeMap::new(),
            projects: Box::default(),
            module_owners: [(shadowed_name, Box::from(["installed".into()]))].into(),
        };
        assert!(imports.modules.iter().all(|&module| {
            metadata
                .import_owners(&db, db.program_file(file), module)
                .is_empty()
        }));
        Ok(())
    }

    #[test]
    fn dynamic_imports_distinguish_literal_and_unknown_names() -> anyhow::Result<()> {
        let mut db = TestDbBuilder::new()
            .with_file("/src/helper.py", "")
            .with_file("/src/other.py", "")
            .with_file(
                "/src/loader.py",
                "from importlib import import_module as load\n",
            )
            .with_file(
                "/src/main.py",
                concat!(
                    "from loader import load\n",
                    "load(name='helper', package=__package__)\n",
                    "__import__('other', globals(), locals(), [], 0)\n",
                    "def import_module(name): pass\nimport_module(unknown_name)\n",
                ),
            )
            .build()?;
        let file = system_path_to_file(&db, "/src/main.py")?;
        let imports = script_imports(&db, db.program_file(file));
        assert!(!imports.incomplete);
        assert_eq!(
            imports
                .modules
                .iter()
                .map(|module| module.name(&db).as_str())
                .sorted_unstable()
                .collect::<Vec<_>>(),
            ["helper", "loader", "other"]
        );

        db.write_file("/src/main.py", "__import__('other', fromlist=children)\n")?;
        let imports = script_imports(&db, db.program_file(file));
        assert!(imports.incomplete);
        assert!(
            imports
                .modules
                .iter()
                .any(|module| module.name(&db) == "other")
        );

        db.write_file("/src/main.py", "__import__(unknown_name)\n")?;
        assert!(script_imports(&db, db.program_file(file)).incomplete);
        Ok(())
    }
}
