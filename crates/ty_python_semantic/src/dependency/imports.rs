use ruff_db::parsed::parsed_module;
use ruff_python_ast as ast;
use ruff_python_ast::visitor::{self, Visitor};
use rustc_hash::FxHashSet;
use ty_module_resolver::{
    ImportingFile, Module, ModuleName, SearchPath, resolve_module, resolve_real_shadowable_module,
};
use ty_python_core::ProgramFile;

use crate::types::{KnownFunction, Type};
use crate::{Db, HasType, SemanticModel};

use super::imported_submodule;

#[derive(Default)]
pub(super) struct ImportedModules<'db> {
    pub(super) modules: FxHashSet<Module<'db>>,
    /// Imports that ty couldn't resolve but the project manager may still identify by name.
    pub(super) unresolved: FxHashSet<ModuleName>,
}

/// Collects the modules imported across all scopes of `file`.
pub(super) fn collect_imports<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
) -> ImportedModules<'db> {
    let parsed = parsed_module(db, file.python_file(db)).load(db);

    let mut collector = ImportCollector {
        model: SemanticModel::new(db, file),
        importing_file: file.as_importing_file(db),
        seen_plain_imports: FxHashSet::default(),
        imports: ImportedModules::default(),
    };

    collector.visit_body(parsed.suite());
    collector.imports
}

struct ImportCollector<'db, 'ast> {
    model: SemanticModel<'db>,
    importing_file: ImportingFile<'db>,
    /// Plain and dynamic imports resolve identically across scopes. Each `from` import
    /// has its own bindings.
    seen_plain_imports: FxHashSet<&'ast str>,
    imports: ImportedModules<'db>,
}

impl<'ast> Visitor<'ast> for ImportCollector<'_, 'ast> {
    fn visit_stmt(&mut self, stmt: &'ast ast::Stmt) {
        match stmt {
            ast::Stmt::Import(import) => {
                for alias in &import.names {
                    self.record_plain_import(alias.name.as_str());
                }
            }
            ast::Stmt::ImportFrom(import) => {
                if let Ok(name) =
                    ModuleName::from_import_statement(self.model.db(), self.importing_file, import)
                {
                    self.record(name, &import.names);
                }
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'ast ast::Expr) {
        if let ast::Expr::Call(call) = expr
            && let Some(ast::Expr::StringLiteral(name)) =
                call.arguments.find_argument_value("name", 0)
            && self.is_supported_import_call(call)
        {
            self.record_plain_import(name.value.to_str());
        }

        visitor::walk_expr(self, expr);
    }
}

impl<'db, 'ast> ImportCollector<'db, 'ast> {
    fn record_plain_import(&mut self, name: &'ast str) {
        if self.seen_plain_imports.insert(name)
            && let Some(name) = ModuleName::new(name)
        {
            self.record(name, &[]);
        }
    }

    fn is_supported_import_call(&self, call: &ast::ExprCall) -> bool {
        // An alias can hide an import function, and a local function can share its name.
        let Some(Type::FunctionLiteral(function)) = call.func.inferred_type(&self.model) else {
            return false;
        };

        match function.known(self.model.db()) {
            Some(KnownFunction::ImportModule) => true,
            Some(KnownFunction::DunderImport) => {
                // Only an absolute import uses the literal name as written. We can assume the
                // default level of zero only if neither `*args` nor `**kwargs` can supply it.
                match call.arguments.find_argument_value("level", 4) {
                    None => !call
                        .arguments
                        .iter_source_order()
                        .any(ast::ArgOrKeyword::is_variadic),
                    Some(ast::Expr::NumberLiteral(ast::ExprNumberLiteral {
                        value: ast::Number::Int(level),
                        ..
                    })) => *level == 0,
                    Some(ast::Expr::BooleanLiteral(level)) => !level.value,
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn record_parents(&mut self, name: &ModuleName) -> Option<&'db SearchPath> {
        let db = self.model.db();
        let mut nearest_parent = None;

        // Importing a submodule runs `__init__.py` for each regular parent package.
        // Counting a namespace package would also mark unrelated distributions as used.
        for (parent, path) in parents_with_search_paths(db, self.importing_file, name) {
            nearest_parent.get_or_insert(path);
            self.imports.modules.insert(parent);
        }

        nearest_parent
    }

    fn record(&mut self, name: ModuleName, from_names: &[ast::Alias]) {
        let db = self.model.db();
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
        let db = self.model.db();
        if !module.kind(db).is_package() {
            return false;
        }

        let Some(binding) = alias.inferred_type(&self.model) else {
            return false;
        };

        if let Some(child) = imported_submodule(db, module, &alias.name, binding) {
            self.imports
                .modules
                .insert(runtime_or_stub(db, self.importing_file, child));
            return true;
        }

        // An `Any` export or a cyclic binding doesn't settle which module was used.
        // If the child exists, count both it and its parent.
        if matches!(binding, Type::Dynamic(_) | Type::Divergent(_))
            && let Some(name) = child_name(module.name(db), alias)
        {
            if let Some(child) = resolve_target(db, self.importing_file, &name) {
                self.imports.modules.insert(child);
            } else if allow_unresolved {
                // The project manager may know which distribution owns a native extension
                // that ty can't resolve. If the parent is a namespace package, we can fall
                // back to the distributions that provide it.
                self.imports.unresolved.insert(name);
                return true;
            }
        }

        false
    }
}

/// Prefer the runtime module for ownership, falling back to the module found during inference.
pub(super) fn runtime_or_stub<'db>(
    db: &'db dyn Db,
    importing_file: ImportingFile<'db>,
    module: Module<'db>,
) -> Module<'db> {
    resolve_real_shadowable_module(db, importing_file, module.name(db)).unwrap_or(module)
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
    use ty_module_resolver::ModuleName;

    use crate::Db as _;
    use crate::db::tests::TestDbBuilder;
    use crate::dependency::DependencyMetadata;

    use super::collect_imports;

    #[test]
    fn dynamic_imports_distinguish_literal_and_unknown_names() -> anyhow::Result<()> {
        let db = TestDbBuilder::new()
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
                    "def f(name, children, args):\n",
                    "    __import__(name)\n",
                    "    load(name='helper', package=__package__)\n",
                    "    __import__('other', globals(), locals(), [], 0)\n",
                    "    __import__('native', fromlist=children)\n",
                    "    __import__('relative', level=1)\n",
                    "    __import__('unpacked', *args)\n",
                    "def import_module(name): pass\n",
                    "import_module('shadowed')\n",
                ),
            )
            .build()?;

        let file = system_path_to_file(&db, "/src/main.py")?;
        let imports = collect_imports(&db, db.program_file(file));

        assert_eq!(
            imports
                .modules
                .iter()
                .map(|module| module.name(&db).as_str())
                .sorted_unstable()
                .collect::<Vec<_>>(),
            ["helper", "loader", "other"]
        );
        assert_eq!(
            imports
                .unresolved
                .iter()
                .map(ModuleName::as_str)
                .collect::<Vec<_>>(),
            ["native"]
        );

        Ok(())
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
                    "def load():\n    import sys as system\n    from . import child\n",
                    "import pkg.missing\nfrom pkg import missing\n",
                    "from pkg.ns import missing\n",
                    "from ns import native_child\nfrom ext import native_child\n",
                    "from ext import maybe\n",
                    "from native import child\n",
                ),
            )
            .build()?;

        let file = system_path_to_file(&db, "/src/pkg/main.py")?;
        let imports = collect_imports(&db, db.program_file(file));

        let names: Vec<_> = imports
            .modules
            .iter()
            .map(|module| module.name(&db).as_str())
            .sorted_unstable()
            .collect();
        assert_eq!(
            names,
            [
                "ext",
                "ext.maybe",
                "ns.sub",
                "pkg",
                "pkg.ns",
                "sys",
                "typing"
            ]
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
}
