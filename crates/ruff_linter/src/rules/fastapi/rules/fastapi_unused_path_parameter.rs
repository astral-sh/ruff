use std::ops::Range;
use std::sync::LazyLock;

use regex::{CaptureMatches, Regex};

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, Arguments, Expr, ExprKind, Parameter, ParameterWithDefault};
use ruff_python_semantic::{BindingKind, Modules, ScopeKind, SemanticModel};
use ruff_python_stdlib::identifiers::is_identifier;
use ruff_text_size::{Ranged, TextSize};

use crate::Fix;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::add_parameter;
use crate::rules::fastapi::rules::is_fastapi_route_decorator;
use crate::{FixAvailability, Violation};

/// ## What it does
/// Identifies FastAPI routes that declare path parameters in the route path
/// that are not included in the function signature.
///
/// ## Why is this bad?
/// Path parameters are used to extract values from the URL path.
///
/// If a path parameter is declared in the route path but not in the function
/// signature, it will not be accessible in the function body, which is likely
/// a mistake.
///
/// If a path parameter is declared in the route path, but as a positional-only
/// argument in the function signature, it will also not be accessible in the
/// function body, as FastAPI will not inject the parameter.
///
/// ## Known problems
/// If the path parameter is _not_ a valid Python identifier (e.g., `user-id`, as
/// opposed to `user_id`), FastAPI will normalize it. However, this rule simply
/// ignores such path parameters, as FastAPI's normalization behavior is undocumented.
///
/// ## Example
///
/// ```python
/// from fastapi import FastAPI
///
/// app = FastAPI()
///
///
/// @app.get("/things/{thing_id}")
/// async def read_thing(query: str): ...
/// ```
///
/// Use instead:
///
/// ```python
/// from fastapi import FastAPI
///
/// app = FastAPI()
///
///
/// @app.get("/things/{thing_id}")
/// async def read_thing(thing_id: int, query: str): ...
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as modifying a function signature can
/// change the behavior of the code.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.10.0", category = Category::Suspicious)]
pub(crate) struct FastApiUnusedPathParameter {
    arg_name: String,
    function_name: String,
    is_positional: bool,
}

impl Violation for FastApiUnusedPathParameter {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let Self {
            arg_name,
            function_name,
            is_positional,
        } = self;
        if !is_positional {
            format!(
                "Parameter `{arg_name}` appears in route path, but not in `{function_name}` signature"
            )
        } else {
            format!(
                "Parameter `{arg_name}` appears in route path, but only as a positional-only argument in `{function_name}` signature"
            )
        }
    }

    fn fix_title(&self) -> Option<String> {
        let Self {
            arg_name,
            is_positional,
            ..
        } = self;
        if *is_positional {
            None
        } else {
            Some(format!("Add `{arg_name}` to function signature"))
        }
    }
}

/// FAST003
pub(crate) fn fastapi_unused_path_parameter(
    checker: &Checker,
    function_def: ast::StmtFunctionDef<'_>,
) {
    if !checker.semantic().seen_module(Modules::FASTAPI) {
        return;
    }

    // Get the route path from the decorator.
    let route_decorator = function_def
        .decorator_list()
        .iter()
        .find_map(|decorator| is_fastapi_route_decorator(decorator, checker.semantic()));

    let Some(route_decorator) = route_decorator else {
        return;
    };

    let Some(path_arg) = route_decorator.arguments().args().first() else {
        return;
    };
    let diagnostic_range = path_arg.range();

    // We can't really handle anything other than string literals.
    let path = match path_arg.as_string_literal_expr() {
        Some(path_arg) => &path_arg.value(),
        None => return,
    };

    // Extract the path parameters from the route path.
    let mut path_params = PathParamIterator::new(path.to_str()).peekable();
    if path_params.peek().is_none() {
        return;
    }

    // Extract the arguments from the function signature
    let mut named_args = vec![];
    let mut positional_only_args = vec![];

    for item in function_def.parameters().items().iter() {
        let parameter_with_default = match item {
            ast::ParameterItem::PositionalOnly(param) => {
                positional_only_args.push(param.name().as_str());
                continue;
            }
            ast::ParameterItem::PositionalOrKeyword(param)
            | ast::ParameterItem::KeywordOnly(param) => param,
            ast::ParameterItem::Vararg(_) | ast::ParameterItem::Kwarg(_) => continue,
        };
        let parameter = parameter_with_default.parameter();

        if let Some(alias) = parameter_alias(parameter, checker.semantic()) {
            named_args.push(alias);
        } else {
            named_args.push(parameter.name().as_str());
        }

        let Some(dependency) =
            Dependency::from_parameter(parameter_with_default, checker.semantic())
        else {
            continue;
        };

        if let Some(parameter_names) = dependency.parameter_names() {
            named_args.extend_from_slice(parameter_names);
        } else {
            // If we can't determine the dependency, we can't really do anything.
            return;
        }
    }

    // Check if any of the path parameters are not in the function signature.
    for (path_param, range) in path_params {
        // If the path parameter is already in the function or the dependency signature,
        // we don't need to do anything.
        if named_args.contains(&path_param) {
            continue;
        }

        // Determine whether the path parameter is used as a positional-only argument. In this case,
        // the path parameter injection won't work, but we also can't fix it (yet), since we'd need
        // to make the parameter non-positional-only.
        let is_positional = positional_only_args.contains(&path_param);

        let mut diagnostic = checker.report_diagnostic(
            FastApiUnusedPathParameter {
                arg_name: path_param.to_string(),
                function_name: function_def.name().to_string(),
                is_positional,
            },
            #[expect(clippy::cast_possible_truncation)]
            diagnostic_range
                .add_start(TextSize::from(range.start as u32 + 1))
                .sub_end(TextSize::from((path.len() - range.end + 1) as u32)),
        );
        if !is_positional && is_identifier(path_param) && path_param != "__debug__" {
            if let Some(edit) = add_parameter(
                path_param,
                function_def.parameters(),
                checker.locator().contents(),
            ) {
                diagnostic.set_fix(Fix::unsafe_edit(edit));
            }
        }
    }
}

#[derive(Debug, is_macro::Is)]
enum Dependency<'a> {
    /// Not defined in the same file, or otherwise cannot be determined to be a function.
    Unknown,

    /// A function defined in the same file, whose parameter names are as given.
    Function(Vec<&'a str>),

    /// A class defined in the same file, whose constructor parameter names are as given.
    Class(Vec<&'a str>),

    /// There are multiple `Depends()` calls.
    ///
    /// Multiple `Depends` annotations aren't supported by fastapi and the exact behavior is
    /// [unspecified](https://github.com/astral-sh/ruff/pull/15364#discussion_r1912551710).
    Multiple,
}

impl<'a> Dependency<'a> {
    fn parameter_names(&self) -> Option<&[&'a str]> {
        match self {
            Self::Unknown => None,
            Self::Multiple => None,
            Self::Function(parameter_names) => Some(parameter_names.as_slice()),
            Self::Class(parameter_names) => Some(parameter_names.as_slice()),
        }
    }
}

impl<'a> Dependency<'a> {
    /// Return `foo` in the first metadata `Depends(foo)`,
    /// or that of the default value:
    ///
    /// ```python
    /// def _(
    ///     a: Annotated[str, Depends(foo)],
    ///     #                 ^^^^^^^^^^^^
    ///     a: str = Depends(foo),
    ///     #        ^^^^^^^^^^^^
    ///     a: foo = Depends(),
    ///     #  ^^^   ^^^^^^^^^
    /// ): ...
    /// ```
    fn from_parameter(
        parameter: ParameterWithDefault<'a>,
        semantic: &SemanticModel<'a>,
    ) -> Option<Self> {
        if let Some(dependency) = parameter
            .default()
            .and_then(|default| Self::from_default(default, parameter.annotation(), semantic))
        {
            return Some(dependency);
        }

        let expr_subscript = parameter.annotation()?.as_subscript_expr()?;
        let value = expr_subscript.value();
        let slice = expr_subscript.slice();

        if !semantic.match_typing_expr(value, "Annotated") {
            return None;
        }

        let ExprKind::Tuple(tuple) = slice.classify() else {
            return None;
        };

        let mut dependencies = tuple.elts().iter().skip(1).filter_map(|metadata_element| {
            let arguments = depends_arguments(metadata_element, semantic)?;

            // Arguments to `Depends` can be empty if the dependency is a class
            // that FastAPI will call to create an instance of the class itself.
            // https://fastapi.tiangolo.com/tutorial/dependencies/classes-as-dependencies/#shortcut
            if arguments.is_empty() {
                Self::from_dependency_name(tuple.elts().first()?.as_name_expr()?, semantic)
            } else {
                Self::from_depends_call(arguments, semantic)
            }
        });

        let dependency = dependencies.next()?;

        if dependencies.next().is_some() {
            Some(Self::Multiple)
        } else {
            Some(dependency)
        }
    }

    fn from_default(
        expr: Expr<'a>,
        annotation: Option<Expr<'a>>,
        semantic: &SemanticModel<'a>,
    ) -> Option<Self> {
        let arguments = depends_arguments(expr, semantic)?;

        if !arguments.is_empty() {
            return Self::from_depends_call(arguments, semantic);
        }

        // Arguments to `Depends` can be empty if the dependency class is inferred
        // from the parameter type annotation.
        // https://fastapi.tiangolo.com/tutorial/dependencies/classes-as-dependencies/#shortcut
        Self::from_dependency_name(annotation?.as_name_expr()?, semantic)
    }

    fn from_depends_call(arguments: Arguments<'a>, semantic: &SemanticModel<'a>) -> Option<Self> {
        let dep_arg = arguments.find_argument_value("dependency", 0)?;

        match dep_arg.classify() {
            // `Depends(some_callable)` — a name reference (function or class).
            ExprKind::Name(name) => Self::from_dependency_name(name, semantic),
            // `Depends(SomeClass(...))` — a call expression. If the callee is a
            // class, FastAPI will invoke `__call__` on the resulting instance.
            ExprKind::Call(call) => {
                let ExprKind::Name(name) = call.func().classify() else {
                    return None;
                };
                Self::from_dependency_instance(name, semantic)
            }
            _ => None,
        }
    }

    /// Resolve a dependency that is a name reference (e.g. `Depends(Query)`).
    ///
    /// For classes, FastAPI calls the class constructor, so the parameters come
    /// from `__init__`.
    fn from_dependency_name(name: ast::ExprName<'a>, semantic: &SemanticModel<'a>) -> Option<Self> {
        let Some(binding) = semantic.only_binding(name).map(|id| semantic.binding(id)) else {
            return Some(Self::Unknown);
        };

        match binding.kind {
            BindingKind::FunctionDefinition(scope_id) => {
                let scope = &semantic.scopes[scope_id];

                let ScopeKind::Function(function_def) = scope.kind else {
                    return Some(Self::Unknown);
                };

                let parameter_names = function_def
                    .parameters()
                    .iter_keyword_params()
                    .map(|param| param.name().as_str())
                    .collect();

                Some(Self::Function(parameter_names))
            }
            BindingKind::ClassDefinition(scope_id) => {
                Self::class_params_from_method(semantic, scope_id, "__init__")
            }
            _ => Some(Self::Unknown),
        }
    }

    /// Resolve a dependency that is a class instance (e.g. `Depends(Query())`).
    ///
    /// FastAPI calls the instance, so the parameters come from `__call__`.
    fn from_dependency_instance(
        name: ast::ExprName<'a>,
        semantic: &SemanticModel<'a>,
    ) -> Option<Self> {
        let Some(binding) = semantic.only_binding(name).map(|id| semantic.binding(id)) else {
            return Some(Self::Unknown);
        };

        match binding.kind {
            BindingKind::ClassDefinition(scope_id) => {
                Self::class_params_from_method(semantic, scope_id, "__call__")
            }
            _ => Some(Self::Unknown),
        }
    }

    /// Extract parameters from a specific method (`__init__` or `__call__`) of a class.
    fn class_params_from_method(
        semantic: &SemanticModel<'a>,
        scope_id: ruff_python_semantic::ScopeId,
        method_name: &str,
    ) -> Option<Self> {
        let scope = &semantic.scopes[scope_id];

        let ScopeKind::Class(class_def) = scope.kind else {
            return Some(Self::Unknown);
        };

        let parameter_names = if class_def
            .bases()
            .iter()
            .any(|expr| is_pydantic_base_model(expr, semantic))
        {
            class_def
                .body()
                .iter()
                .filter_map(|stmt| {
                    stmt.as_ann_assign_stmt()
                        .and_then(|ann_assign| ann_assign.target().as_name_expr())
                        .map(|name| name.id().as_str())
                })
                .collect()
        } else {
            let method_def = class_def
                .body()
                .iter()
                .filter_map(ast::Stmt::as_function_def_stmt)
                .find(|func_def| func_def.name().as_str() == method_name)?;
            // Skip `self` parameter
            method_def
                .parameters()
                .iter_keyword_params()
                .skip(1)
                .map(|param| param.name().as_str())
                .collect()
        };

        Some(Self::Class(parameter_names))
    }
}

fn depends_arguments<'a>(expr: Expr<'a>, semantic: &SemanticModel) -> Option<Arguments<'a>> {
    let ExprKind::Call(call_node) = expr.classify() else {
        return None;
    };
    let func = call_node.func();
    let arguments = call_node.arguments();

    if !is_fastapi_depends(func, semantic) {
        return None;
    }

    Some(arguments)
}

fn is_fastapi_depends(expr: Expr<'_>, semantic: &SemanticModel) -> bool {
    semantic.matches_qualified_name(expr, &["fastapi", "Depends"])
}

fn is_pydantic_base_model(expr: Expr<'_>, semantic: &SemanticModel) -> bool {
    semantic.matches_qualified_name(expr, &["pydantic", "BaseModel"])
}

/// Extract the expected in-route name for a given parameter, if it has an alias.
/// For example, given `document_id: Annotated[str, Path(alias="documentId")]`, returns `"documentId"`.
fn parameter_alias<'a>(parameter: Parameter<'a>, semantic: &SemanticModel) -> Option<&'a str> {
    let annotation = parameter.annotation()?;

    let ExprKind::Subscript(subscript) = annotation.classify() else {
        return None;
    };

    let ExprKind::Tuple(tuple) = subscript.slice().classify() else {
        return None;
    };

    let Some(ExprKind::Call(path)) = tuple.elts().get(1).map(Expr::classify) else {
        return None;
    };

    // Find the `alias` keyword argument.
    let alias = path
        .arguments()
        .find_keyword("alias")
        .map(ast::Keyword::value)?;

    // Ensure that it's a literal string.
    let ExprKind::StringLiteral(alias) = alias.classify() else {
        return None;
    };

    // Verify that the subscript was a `typing.Annotated`.
    if !semantic.match_typing_expr(subscript.value(), "Annotated") {
        return None;
    }

    // Verify that the call was a `fastapi.Path`.
    if !semantic.matches_qualified_name(path.func(), &["fastapi", "Path"]) {
        return None;
    }

    Some(alias.value().to_str())
}

/// An iterator to extract parameters from FastAPI route paths.
///
/// The iterator yields tuples of the parameter name and the range of the parameter in the input,
/// inclusive of curly braces.
///
/// FastAPI only recognizes path parameters when there are no leading or trailing spaces around
/// the parameter name. For example, `/{x}` is a valid parameter, but `/{ x }` is treated literally.
#[derive(Debug)]
struct PathParamIterator<'a> {
    inner: CaptureMatches<'a, 'a>,
}

impl<'a> PathParamIterator<'a> {
    fn new(input: &'a str) -> Self {
        /// Matches the Starlette pattern for path parameters with optional converters from
        /// <https://github.com/Kludex/starlette/blob/e18637c68e36d112b1983bc0c8b663681e6a4c50/starlette/routing.py#L121>
        static FASTAPI_PATH_PARAM_REGEX: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\{([a-zA-Z_][a-zA-Z0-9_]*)(?::[a-zA-Z_][a-zA-Z0-9_]*)?\}").unwrap()
        });

        Self {
            inner: FASTAPI_PATH_PARAM_REGEX.captures_iter(input),
        }
    }
}

impl<'a> Iterator for PathParamIterator<'a> {
    type Item = (&'a str, Range<usize>);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner
            .next()
            // Extract the first capture group (the path parameter), but return the range of the
            // whole match (everything in braces and including the braces themselves).
            .and_then(|capture| Some((capture.get(1)?.as_str(), capture.get(0)?.range())))
    }
}
