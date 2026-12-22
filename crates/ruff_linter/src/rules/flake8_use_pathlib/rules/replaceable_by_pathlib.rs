use ruff_diagnostics::Applicability;
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::{Expr, ExprCall};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::importer::ImportRequest;
use crate::rules::flake8_use_pathlib::helpers::{
    is_file_descriptor, is_keyword_only_argument_non_default,
};
use crate::rules::flake8_use_pathlib::{
    rules::Glob,
    violations::{Joiner, OsListdir, OsPathJoin, OsPathSplitext, PyPath},
};
use crate::{Edit, Fix};

pub(crate) fn replaceable_by_pathlib(
    checker: &Checker,
    call: &ExprCall,
    qualified_name: &QualifiedName,
) {
    let range = call.func.range();
    match qualified_name.segments() {
        // PTH118
        ["os", module @ ("path" | "sep"), "join"] => {
            checker.report_diagnostic_if_enabled(
                OsPathJoin {
                    module: module.to_string(),
                    joiner: if call.arguments.args.iter().any(Expr::is_starred_expr) {
                        Joiner::Joinpath
                    } else {
                        Joiner::Slash
                    },
                },
                range,
            );
        }
        // PTH122
        ["os", "path", "splitext"] => {
            checker.report_diagnostic_if_enabled(OsPathSplitext, range);
        }
        // PTH124
        ["py", "path", "local"] => {
            checker.report_diagnostic_if_enabled(PyPath, range);
        }
        // PTH207
        ["glob", function @ ("glob" | "iglob")] => {
            // `dir_fd` is not supported by pathlib, so check if it's set to non-default values.
            // Signature as of Python 3.13 (https://docs.python.org/3/library/glob.html#glob.glob)
            // ```text
            //               0           1              2            3                 4
            // glob.glob(pathname, *, root_dir=None, dir_fd=None, recursive=False, include_hidden=False)
            // ```
            if is_keyword_only_argument_non_default(&call.arguments, "dir_fd") {
                return;
            }

            if let Some(mut diagnostic) = checker.report_diagnostic_if_enabled(
                Glob {
                    function: function.to_string(),
                },
                range,
            ) {
                if call.arguments.args.len() <= 1
                    && let Some(pathname) = call.arguments.find_argument_value("pathname", 0)
                    && !pathname.is_starred_expr()
                    && !is_keyword_only_argument_non_default(&call.arguments, "recursive")
                    && !is_keyword_only_argument_non_default(&call.arguments, "include_hidden")
                    && call.arguments.keywords.iter().all(|kw| {
                        kw.arg.as_deref().is_some_and(|name| {
                            matches!(
                                name,
                                "pathname" | "root_dir" | "dir_fd" | "recursive" | "include_hidden"
                            )
                        })
                    })
                {
                    let root_dir = call
                        .arguments
                        .find_keyword("root_dir")
                        .filter(|kw| !kw.value.is_none_literal_expr())
                        .map(|kw| checker.locator().slice(&kw.value))
                        .unwrap_or("");

                    diagnostic.try_set_fix(|| {
                        let (import_edit, binding) = checker.importer().get_or_import_symbol(
                            &ImportRequest::import("pathlib", "Path"),
                            call.start(),
                            checker.semantic(),
                        )?;

                        Ok(Fix::applicable_edits(
                            Edit::range_replacement(
                                format!(
                                    "{binding}({root_dir}).glob({})",
                                    checker.locator().slice(pathname)
                                ),
                                call.range(),
                            ),
                            [import_edit],
                            Applicability::DisplayOnly,
                        ))
                    });
                }
            }
        }
        // PTH208
        ["os", "listdir"] => {
            let path = call.arguments.find_argument_value("path", 0);
            if path.is_some_and(|expr| is_file_descriptor(expr, checker.semantic())) {
                return;
            }

            if let Some(mut diagnostic) = checker.report_diagnostic_if_enabled(OsListdir, range) {
                if let Some(path) = path {
                    diagnostic.try_set_fix(|| {
                        let (import_edit, binding) = checker.importer().get_or_import_symbol(
                            &ImportRequest::import("pathlib", "Path"),
                            call.start(),
                            checker.semantic(),
                        )?;

                        Ok(Fix::applicable_edits(
                            Edit::range_replacement(
                                format!("{binding}({}).iterdir()", checker.locator().slice(path)),
                                call.range(),
                            ),
                            [import_edit],
                            Applicability::DisplayOnly,
                        ))
                    });
                }
            }
        }

        _ => {}
    }
}
