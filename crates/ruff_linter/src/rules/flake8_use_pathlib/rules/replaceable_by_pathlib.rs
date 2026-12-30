use ruff_diagnostics::Applicability;
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::{Expr, ExprCall, ExprContext, ExprUnaryOp, Number, UnaryOp};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::fix::edits::pad;
use crate::importer::ImportRequest;
use crate::preview::is_fix_os_path_splitext_enabled;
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
            os_path_splitext(checker, call);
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

            checker.report_diagnostic_if_enabled(
                Glob {
                    function: function.to_string(),
                },
                range,
            );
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

fn os_path_splitext(checker: &Checker, call: &ExprCall) {
    let Some(mut diagnostic) =
        checker.report_diagnostic_if_enabled(OsPathSplitext, call.func.range())
    else {
        return;
    };

    if !is_fix_os_path_splitext_enabled(checker.settings()) || !call.arguments.keywords.is_empty() {
        return;
    }
    let [Expr::StringLiteral(filename)] = call.arguments.args.as_ref() else {
        return;
    };
    let Some(Expr::Subscript(subscript)) = checker.semantic().current_expression_parent() else {
        return;
    };
    let range = subscript.range();
    if subscript.value.range() != call.range()
        || subscript.ctx != ExprContext::Load
        || checker.comment_ranges().intersects(range)
    {
        return;
    }

    // Both APIs split portable basenames with nonempty dot-separated components at the last dot.
    let name = filename.value.to_str();
    if !name.contains('.')
        || !name.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
    {
        return;
    }

    let (index, negative) = match subscript.slice.as_ref() {
        Expr::UnaryOp(ExprUnaryOp {
            op: UnaryOp::USub,
            operand,
            ..
        }) => (operand.as_ref(), true),
        index => (index, false),
    };
    let Some(Number::Int(index)) = index.as_number_literal_expr().map(|literal| &literal.value)
    else {
        return;
    };
    let attribute = match (index.as_u8(), negative) {
        (Some(0), _) | (Some(2), true) => "stem",
        (Some(1), _) => "suffix",
        _ => return,
    };

    let Ok((import_edit, binding)) = checker.importer().get_or_import_symbol(
        &ImportRequest::import("pathlib", "Path"),
        call.start(),
        checker.semantic(),
    ) else {
        return;
    };
    let locator = checker.locator();
    let filename = locator.slice(filename.range());
    let replacement = pad(format!("{binding}({filename}).{attribute}"), range, locator);
    diagnostic.help(format!("Use `Path.{attribute}`"));
    diagnostic.set_fix(Fix::safe_edits(
        Edit::range_replacement(replacement, range),
        [import_edit],
    ));
}
