use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::resolve_imported_module_path;
use ruff_python_ast::{Alias, Identifier, StmtImportFrom};
use ruff_text_size::Ranged;

use crate::codes::Category;
use crate::{Violation, checkers::ast::Checker};

/// ## What it does
/// Checks for import statements that import the current module.
///
/// ## Why is this bad?
/// Importing a module from itself is a circular dependency and results
/// in an `ImportError` exception.
///
/// ## Example
///
/// ```python
/// # file: this_file.py
/// from this_file import foo
///
///
/// def foo(): ...
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.265", category = Category::Suspicious)]
pub(crate) struct ImportSelf {
    name: String,
}

impl Violation for ImportSelf {
    #[derive_message_formats]
    fn message(&self) -> String {
        let Self { name } = self;
        format!("Module `{name}` imports itself")
    }
}

/// PLW0406
pub(crate) fn import_self(checker: &Checker, alias: Alias<'_>, module_path: Option<&[String]>) {
    let Some(module_path) = module_path else {
        return;
    };

    if alias.name().split('.').eq(module_path) {
        checker.report_diagnostic(
            ImportSelf {
                name: alias.name().to_string(),
            },
            alias.range(),
        );
    }
}

/// PLW0406
pub(crate) fn import_from_self(checker: &Checker, stmt: StmtImportFrom<'_>) {
    let Some(module_path) = checker.module.qualified_name() else {
        return;
    };
    let Some((module_name, parent_path)) = module_path.split_last() else {
        return;
    };
    let Some(imported_module_path) = resolve_imported_module_path(
        stmt.level(),
        stmt.module().map(Identifier::as_str),
        Some(module_path),
    ) else {
        return;
    };

    if let Some(module) = stmt.module()
        && imported_module_path.split('.').eq(module_path)
    {
        checker.report_diagnostic(
            ImportSelf {
                name: imported_module_path.into_owned(),
            },
            module.range(),
        );
    } else if imported_module_path.split('.').eq(parent_path) {
        for alias in stmt.names() {
            if alias.name().as_str() == module_name {
                checker.report_diagnostic(
                    ImportSelf {
                        name: format!("{imported_module_path}.{}", alias.name()),
                    },
                    alias.range(),
                );
            }
        }
    }
}
