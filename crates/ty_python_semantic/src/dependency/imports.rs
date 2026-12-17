use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_python_ast as ast;
use ruff_python_ast::visitor::{self, Visitor};
use rustc_hash::FxHashSet;
use ty_module_resolver::{
    ImportingFile, Module, ModuleName, resolve_module, resolve_real_shadowable_module,
};
use ty_python_core::ProgramFile;

use crate::types::{KnownFunction, Type};
use crate::{Db, HasType, SemanticModel};

#[derive(Default)]
pub(super) struct ImportedModules<'db> {
    pub(super) modules: FxHashSet<Module<'db>>,
    /// An unreadable file, syntax error, or unknown import target can hide uses of any package.
    pub(super) incomplete: bool,
}

/// Collects the modules imported across all scopes of `file`.
pub(super) fn collect_imports<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
) -> ImportedModules<'db> {
    let parsed = parsed_module(db, file.python_file(db)).load(db);
    if parsed.has_syntax_errors() || source_text(db, file.file(db)).read_error().is_some() {
        return ImportedModules {
            incomplete: true,
            ..ImportedModules::default()
        };
    }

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
    /// Plain imports resolve identically across scopes. Each `from` import has its own bindings.
    seen_plain_imports: FxHashSet<&'ast str>,
    imports: ImportedModules<'db>,
}

impl<'ast> Visitor<'ast> for ImportCollector<'_, 'ast> {
    fn visit_stmt(&mut self, stmt: &'ast ast::Stmt) {
        if self.imports.incomplete {
            return;
        }
        match stmt {
            ast::Stmt::Import(import) => {
                for alias in &import.names {
                    if self.seen_plain_imports.insert(alias.name.as_str()) {
                        self.record(ModuleName::new(&alias.name));
                    }
                }
            }
            ast::Stmt::ImportFrom(_) => self.imports.incomplete = true,
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'ast ast::Expr) {
        if self.imports.incomplete {
            return;
        }
        // An alias can hide an import function, and a local function can share its name.
        if let ast::Expr::Call(call) = expr
            && let Some(Type::FunctionLiteral(function)) = call.func.inferred_type(&self.model)
            && matches!(
                function.known(self.model.db()),
                Some(KnownFunction::ImportModule | KnownFunction::DunderImport)
            )
        {
            self.imports.incomplete = true;
            return;
        }
        visitor::walk_expr(self, expr);
    }
}

impl<'db> ImportCollector<'db, '_> {
    fn record(&mut self, name: Option<ModuleName>) {
        // An import of a submodule can also use distributions that provide its parents.
        if let Some(name) = name
            && name.parent().is_none()
            && let Some(module) = resolve_target(self.model.db(), self.importing_file, &name)
            && module.search_path(self.model.db()).is_some()
        {
            self.imports.modules.insert(module);
        } else {
            self.imports.incomplete = true;
        }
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

#[cfg(test)]
mod tests {
    use ruff_db::files::system_path_to_file;
    use ruff_db::system::DbWithWritableSystem as _;

    use crate::Db as _;
    use crate::db::tests::setup_db;

    use super::collect_imports;

    #[test]
    fn dynamic_imports_follow_the_callee_type() -> anyhow::Result<()> {
        let mut db = setup_db();
        for (source, incomplete) in [
            ("__import__('os')", true),
            (
                "
                from importlib import import_module as load

                def f(name):
                    return str(load(name))
                ",
                true,
            ),
            (
                "
                def import_module(name):
                    return name

                import_module('os')
                ",
                false,
            ),
        ] {
            db.write_dedented("/src/main.py", source)?;
            let file = system_path_to_file(&db, "/src/main.py")?;
            assert_eq!(
                collect_imports(&db, db.program_file(file)).incomplete,
                incomplete,
                "{source}"
            );
        }
        Ok(())
    }
}
