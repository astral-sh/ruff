use ruff_diagnostics::{Edit, Fix};
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{Expr, ExprCall};
use ruff_text_size::Ranged;

use crate::codes::Category;
use crate::{
    FixAvailability, Violation, checkers::ast::Checker, importer::ImportRequest,
    preview::is_fix_os_path_join_enabled, rules::flake8_use_pathlib::helpers::is_pathlib_path_call,
};

/// ## What it does
/// Checks for uses of `os.path.join` and `os.sep.join`.
///
/// ## Why is this bad?
/// `pathlib` offers a high-level API for path manipulation, as compared to
/// the lower-level API offered by `os.path`. When possible, using `Path`
/// objects and `Path.joinpath()` can improve readability over `os.path`.
///
/// ## Examples
/// ```python
/// import os
///
/// os.path.join(ROOT_PATH, "folder", "file.py")
/// ```
///
/// Use instead:
/// ```python
/// from pathlib import Path
///
/// Path(ROOT_PATH).joinpath("folder", "file.py")
/// ```
///
/// ## Known issues
/// While using pathlib can improve the readability and type safety of your
/// code, it can be less performant than the lower-level alternatives that work
/// directly with strings, especially on older versions of Python.
///
/// ## Fix Safety
/// This rule's fix is always marked as unsafe because `os.path.join` returns a plain string while
/// `Path.joinpath()` returns a `Path` object. Literal strings are only fixed when they represent
/// one path segment; `pathlib` normalizes separators and current-directory components.
/// Starred arguments are only fixed when they expand a literal tuple or list of simple components.
/// For `os.sep.join()`, components must be simple string literals or literal starred tuple/list
/// expansions of them.
///
/// References
/// - [Python documentation: `PurePath.joinpath`](https://docs.python.org/3/library/pathlib.html#pathlib.PurePath.joinpath)
/// - [Python documentation: `os.path.join`](https://docs.python.org/3/library/os.path.html#os.path.join)
/// - [PEP 428 – The pathlib module – object-oriented filesystem paths](https://peps.python.org/pep-0428/)
/// - [Correspondence between `os` and `pathlib`](https://docs.python.org/3/library/pathlib.html#corresponding-tools)
/// - [Why you should be using pathlib](https://treyhunner.com/2018/12/why-you-should-be-using-pathlib/)
/// - [No really, pathlib is great](https://treyhunner.com/2019/01/no-really-pathlib-is-great/)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.231", category = Category::Pedantic)]
pub(crate) struct OsPathJoin {
    module: String,
}

impl Violation for OsPathJoin {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let OsPathJoin { module } = self;
        format!("`os.{module}.join()` should be replaced by `Path.joinpath()`")
    }

    fn fix_title(&self) -> Option<String> {
        Some("Replace with `Path(...).joinpath(...)`".to_string())
    }
}

// PTH118
pub(crate) fn os_path_join(checker: &Checker, call: &ExprCall, segment: &[&str]) {
    let module = match segment {
        ["os", "path", "join"] => "path",
        ["os", "sep", "join"] => "sep",
        _ => return,
    };

    let mut diagnostic = checker.report_diagnostic(
        OsPathJoin {
            module: module.to_string(),
        },
        call.func.range(),
    );

    if !is_fix_os_path_join_enabled(checker.settings()) {
        return;
    }

    // Keyword arguments cannot be represented by the generated pathlib call.
    if !call.arguments.keywords.is_empty() {
        return;
    }

    let Some(components) = get_path_components(&call.arguments.args, module) else {
        return;
    };

    let Some((first_arg, args)) = components.split_first() else {
        return;
    };

    if !are_path_components_valid(components, module) {
        return;
    }

    diagnostic.try_set_fix(|| {
        let (import_edit, binding) = checker.importer().get_or_import_symbol(
            &ImportRequest::import("pathlib", "Path"),
            call.start(),
            checker.semantic(),
        )?;

        let locator = checker.locator();

        let path_args = itertools::join(args.iter().map(|arg| locator.slice(arg.range())), ", ");
        let arg_code = locator.slice(first_arg.range());

        let base = if module == "path" && is_pathlib_path_call(checker, first_arg) {
            arg_code.to_string()
        } else {
            format!("{binding}({arg_code})")
        };
        let replacement = if path_args.is_empty() {
            base
        } else {
            format!("{base}.joinpath({path_args})")
        };

        Ok(Fix::unsafe_edits(
            Edit::range_replacement(replacement, call.range()),
            [import_edit],
        ))
    });
}

fn get_path_components<'a>(arguments: &'a [Expr], module: &str) -> Option<&'a [Expr]> {
    match module {
        "path" => Some(arguments),
        "sep" => {
            let [iterable] = arguments else {
                return None;
            };
            match iterable {
                Expr::Tuple(tuple) => Some(&tuple.elts),
                Expr::List(list) => Some(&list.elts),
                _ => None,
            }
        }
        _ => None,
    }
}

fn are_path_components_valid(components: &[Expr], module: &str) -> bool {
    if matches!(components.first(), Some(Expr::Starred(_))) {
        return false;
    }

    match module {
        "path" => components.iter().all(is_valid_path_component),
        "sep" => components.iter().all(is_static_path_component),
        _ => false,
    }
}

fn is_valid_path_component(expr: &Expr) -> bool {
    match expr {
        Expr::BytesLiteral(_)
        | Expr::Tuple(_)
        | Expr::List(_)
        | Expr::Dict(_)
        | Expr::FString(_) => false,
        Expr::StringLiteral(literal) => is_simple_path_component(literal.value.to_str()),
        Expr::Starred(starred) => is_static_iterable(&starred.value),
        Expr::If(if_expr) => {
            is_valid_path_component(&if_expr.body) && is_valid_path_component(&if_expr.orelse)
        }
        _ => true,
    }
}

fn is_static_path_component(expr: &Expr) -> bool {
    match expr {
        Expr::StringLiteral(literal) => is_simple_path_component(literal.value.to_str()),
        Expr::Starred(starred) => is_static_iterable(&starred.value),
        Expr::If(if_expr) => {
            is_static_path_component(&if_expr.body) && is_static_path_component(&if_expr.orelse)
        }
        _ => false,
    }
}

fn is_static_iterable(expr: &Expr) -> bool {
    match expr {
        Expr::Tuple(tuple) => tuple.elts.iter().all(is_static_path_component),
        Expr::List(list) => list.elts.iter().all(is_static_path_component),
        _ => false,
    }
}

fn is_simple_path_component(component: &str) -> bool {
    !component.is_empty()
        && component != "."
        && !component
            .chars()
            .any(|character| matches!(character, '/' | '\\' | ':'))
}
