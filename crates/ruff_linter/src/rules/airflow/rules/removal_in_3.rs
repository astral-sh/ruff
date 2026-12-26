use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::airflow::helpers::{
    Replacement, generate_import_edit, generate_remove_and_runtime_import_edit,
    in_airflow_task_function, is_airflow_builtin_or_provider, is_airflow_task,
    is_guarded_by_try_except, is_method_in_subclass,
};
use crate::{Edit, Fix, FixAvailability, Violation};
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::map_callable;
use ruff_python_ast::{
    Arguments, Expr, ExprAttribute, ExprCall, ExprContext, ExprName, ExprStringLiteral,
    ExprSubscript, Stmt, StmtClassDef, StmtFunctionDef, name::QualifiedName,
};
use ruff_python_semantic::analyze::typing;
use ruff_python_semantic::{
    Binding, Modules, ResolvedReference, ScopeId, ScopeKind, SemanticModel,
};
use ruff_source_file::LineRanges;
use ruff_text_size::Ranged;
use ruff_text_size::TextRange;

/// ## What it does
/// Checks for uses of deprecated Airflow functions and values.
///
/// ## Why is this bad?
/// Airflow 3.0 removed various deprecated functions, members, and other
/// values. Some have more modern replacements. Others are considered too niche
/// and not worth continued maintenance in Airflow.
///
/// ## Example
/// ```python
/// from airflow.utils.dates import days_ago
///
///
/// yesterday = days_ago(today, 1)
/// ```
///
/// Use instead:
/// ```python
/// from datetime import timedelta
///
///
/// yesterday = today - timedelta(days=1)
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.13.0", category = Category::Pedantic)]
pub(crate) struct Airflow3Removal {
    deprecated: String,
    replacement: Replacement,
}

impl Violation for Airflow3Removal {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let Airflow3Removal { deprecated, .. } = self;
        format!("`{deprecated}` is removed in Airflow 3.0")
    }

    fn fix_title(&self) -> Option<String> {
        let Airflow3Removal { replacement, .. } = self;
        match replacement {
            Replacement::None => None,
            Replacement::AttrName(name) => Some(format!("Use `{name}` instead")),
            Replacement::Message(message) => Some((*message).to_string()),
            Replacement::Rename { module, name } => {
                Some(format!("Use `{name}` from `{module}` instead."))
            }
            Replacement::SourceModuleMoved { module, name } => {
                Some(format!("Use `{name}` from `{module}` instead."))
            }
            Replacement::SourceModuleMovedToSDK {
                module,
                name,
                version,
            } => Some(format!(
                "`{name}` has been moved to `{module}` since Airflow 3.0 (with apache-airflow-task-sdk>={version})."
            )),
            Replacement::SourceModuleMovedWithMessage {
                module,
                name,
                message,
                ..
            } => Some(format!(
                "`{name}` has been moved to `{module}` since Airflow 3.0. {message}"
            )),
        }
    }
}

/// AIR301
pub(crate) fn airflow_3_removal_expr(checker: &Checker, expr: &Expr) {
    if !checker.semantic().seen_module(Modules::AIRFLOW) {
        return;
    }

    match expr {
        Expr::Call(
            call_expr @ ExprCall {
                func, arguments, ..
            },
        ) => {
            if let Some(qualified_name) = checker.semantic().resolve_qualified_name(func) {
                check_call_arguments(checker, &qualified_name, arguments);
            }
            check_method(checker, call_expr);
            check_context_key_usage_in_call(checker, call_expr);
        }
        Expr::Attribute(attribute_expr @ ExprAttribute { range, .. }) => {
            check_name(checker, expr, *range);
            check_class_attribute(checker, attribute_expr);
            check_removed_attribute_access_on_context_key(checker, attribute_expr);
        }
        Expr::Name(ExprName {
            id,
            ctx,
            range,
            node_index: _,
        }) => {
            check_name(checker, expr, *range);
            if matches!(ctx, ExprContext::Store) {
                if let ScopeKind::Class(class_def) = checker.semantic().current_scope().kind {
                    check_airflow_plugin_extension(checker, expr, id, class_def);
                }
            }
        }
        Expr::Subscript(subscript_expr) => {
            check_context_key_usage_in_subscript(checker, subscript_expr);
        }
        _ => {}
    }
}

/// AIR301
pub(crate) fn airflow_3_removal_function_def(checker: &Checker, function_def: &StmtFunctionDef) {
    if !checker.semantic().seen_module(Modules::AIRFLOW) {
        return;
    }

    check_function_parameters(checker, function_def);
    check_apply_defaults_decorator(checker, function_def);
}

const REMOVED_CONTEXT_KEYS: [&str; 12] = [
    "conf",
    "execution_date",
    "next_ds",
    "next_ds_nodash",
    "next_execution_date",
    "prev_ds",
    "prev_ds_nodash",
    "prev_execution_date",
    "prev_execution_date_success",
    "tomorrow_ds",
    "yesterday_ds",
    "yesterday_ds_nodash",
];

/// Check the function parameters for removed context keys.
///
/// For example:
///
/// ```python
/// from airflow.decorators import task
///
/// @task
/// def another_task(execution_date, **kwargs):
///     #            ^^^^^^^^^^^^^^
///     #            'execution_date' is removed in Airflow 3.0
///     pass
/// ```
fn check_function_parameters(checker: &Checker, function_def: &StmtFunctionDef) {
    if !is_airflow_task(function_def, checker.semantic())
        && !is_execute_method_inherits_from_airflow_operator(function_def, checker.semantic())
    {
        return;
    }

    for param in function_def.parameters.iter_non_variadic() {
        let param_name = param.name();
        if REMOVED_CONTEXT_KEYS.contains(&param_name.as_str()) {
            report_removed_context_key(checker, param_name, param_name.range());
        }
    }
}

/// AIR301
///
/// Wait for all function bodies to be analyzed, since a Dag can use a callable defined
/// outside it and several operators can share the same callable.
pub(crate) fn airflow_3_removal_python_callable(
    checker: &Checker,
    binding: &Binding,
    scope_id: ScopeId,
) {
    let semantic = checker.semantic();
    let scope = &semantic.scopes[scope_id];
    let ScopeKind::Function(function) = scope.kind else {
        return;
    };
    if !function.decorator_list.is_empty() || binding.is_unused() {
        return;
    }
    let Some(kwargs) = function.parameters.last_kwarg() else {
        return;
    };
    let Some(id) = scope.get(&kwargs.name) else {
        return;
    };
    let context = semantic.binding(id);
    if !context.kind.is_argument() {
        return;
    }

    for id in context.references() {
        let reference = semantic.reference(id);
        if reference.scope_id() != scope_id {
            continue;
        }
        let Some(key) = context_key_read(semantic, reference) else {
            continue;
        };
        let name = key.value.to_str();
        if REMOVED_CONTEXT_KEYS.contains(&name)
            && binding
                .references()
                .any(|id| python_operator_uses_context_key(semantic, semantic.reference(id), name))
        {
            report_removed_context_key(checker, name, key.range());
        }
    }
}

fn context_key_read<'a>(
    semantic: &SemanticModel<'a>,
    reference: &ResolvedReference,
) -> Option<&'a ExprStringLiteral> {
    let mut parents = semantic.expressions(reference.expression_id()?).skip(1);
    match parents.next()? {
        Expr::Subscript(subscript) if subscript.ctx.is_load() => {
            subscript.slice.as_string_literal_expr()
        }
        Expr::Attribute(attr) if attr.attr.as_str() == "get" => {
            let call = parents.next()?.as_call_expr()?;
            if call.func.range() != attr.range() {
                return None;
            }
            call.arguments.find_positional(0)?.as_string_literal_expr()
        }
        _ => None,
    }
}

fn python_operator_uses_context_key(
    semantic: &SemanticModel,
    reference: &ResolvedReference,
    key: &str,
) -> bool {
    let Some(node_id) = reference.expression_id() else {
        return false;
    };
    let Some(Expr::Call(call)) = semantic.expressions(node_id).nth(1) else {
        return false;
    };
    let Some(callable) = call
        .arguments
        .find_keyword("python_callable")
        .and_then(|kw| kw.value.as_name_expr())
    else {
        return false;
    };
    if callable.range() != reference.range() || semantic.only_binding(callable).is_none() {
        return false;
    }
    let Some(qualified_name) = semantic.resolve_qualified_name(&call.func) else {
        return false;
    };
    if !matches!(
        qualified_name.segments(),
        [
            "airflow",
            "operators",
            "python" | "python_operator",
            "PythonOperator"
        ] | [
            "airflow",
            "providers",
            "standard",
            "operators",
            "python",
            "PythonOperator"
        ]
    ) {
        return false;
    }

    // Airflow merges op_kwargs into the context before calling the function.
    if let Some(kwargs) = call.arguments.find_keyword("op_kwargs") {
        return op_kwargs_omit_key(&kwargs.value, key);
    }
    if let Some(uses_context) = default_args_use_context_key(semantic, &call.arguments, key) {
        return uses_context;
    }

    // The nearest default_args that sets op_kwargs replaces the entire outer mapping.
    let contexts = semantic
        .statements(node_id)
        .take_while(|stmt| !stmt.is_function_def_stmt())
        .filter_map(Stmt::as_with_stmt)
        .flat_map(|stmt| stmt.items.iter().rev())
        .filter_map(|item| item.context_expr.as_call_expr());
    for context in contexts {
        let Some(name) = semantic.resolve_qualified_name(&context.func) else {
            continue;
        };
        match name.segments() {
            ["airflow", .., "DAG"] => {
                return default_args_use_context_key(semantic, &context.arguments, key)
                    .unwrap_or(true);
            }
            ["airflow", .., "TaskGroup"]
                if let Some(uses_context) =
                    default_args_use_context_key(semantic, &context.arguments, key) =>
            {
                return uses_context;
            }
            _ => {}
        }
    }
    true
}

/// Check whether these defaults leave `key` to Airflow. Return `None` to consult outer
/// defaults and `Some(false)` if the key is supplied or the mapping is unknown.
fn default_args_use_context_key(
    semantic: &SemanticModel,
    arguments: &Arguments,
    key: &str,
) -> Option<bool> {
    if arguments.keywords.iter().any(|kw| kw.arg.is_none()) {
        return Some(false);
    }
    let defaults = &arguments.find_keyword("default_args")?.value;
    let defaults = match defaults {
        Expr::Name(name) => semantic
            .only_binding(name)
            .and_then(|id| typing::find_binding_value(semantic.binding(id), semantic))
            .unwrap_or(defaults),
        _ => defaults,
    };
    match defaults {
        Expr::NoneLiteral(_) => None,
        Expr::Dict(dict) => dict.iter().rev().find_map(|item| {
            let Some(Expr::StringLiteral(name)) = &item.key else {
                return Some(false);
            };
            (name.value.to_str() == "op_kwargs").then(|| op_kwargs_omit_key(&item.value, key))
        }),
        _ => Some(false),
    }
}

fn op_kwargs_omit_key(kwargs: &Expr, key: &str) -> bool {
    match kwargs {
        Expr::NoneLiteral(_) => true,
        Expr::Dict(dict) => dict.iter_keys().all(|item| {
            matches!(item, Some(Expr::StringLiteral(literal)) if literal.value.to_str() != key)
        }),
        _ => false,
    }
}

/// Check whether a removed Airflow argument is passed.
///
/// For example:
///
/// ```python
/// from airflow import DAG
///
/// DAG(schedule_interval="@daily")
/// ```
fn check_call_arguments(checker: &Checker, qualified_name: &QualifiedName, arguments: &Arguments) {
    match qualified_name.segments() {
        ["airflow", .., "DAG" | "dag"] => {
            // with replacement
            diagnostic_for_argument(checker, arguments, "concurrency", Some("max_active_tasks"));
            diagnostic_for_argument(checker, arguments, "fail_stop", Some("fail_fast"));
            diagnostic_for_argument(checker, arguments, "schedule_interval", Some("schedule"));
            diagnostic_for_argument(checker, arguments, "timetable", Some("schedule"));
            // without replacement
            diagnostic_for_argument(checker, arguments, "default_view", None);
            diagnostic_for_argument(checker, arguments, "orientation", None);
        }
        ["airflow", "sdk", .., "Variable", "get"] => {
            diagnostic_for_argument(checker, arguments, "default_var", Some("default"));
        }
        ["airflow", "decorators" | "sdk", "task"] => {
            check_trigger_rule_argument_value(checker, arguments);
        }
        segments => {
            if is_airflow_auth_manager(segments) {
                if !arguments.is_empty() {
                    checker.report_diagnostic(
                        Airflow3Removal {
                            deprecated: String::from("appbuilder"),
                            replacement: Replacement::Message(
                                "The constructor takes no parameter now",
                            ),
                        },
                        arguments.range(),
                    );
                }
            } else if is_airflow_task_handler(segments) {
                diagnostic_for_argument(checker, arguments, "filename_template", None);
            } else if is_airflow_builtin_or_provider(segments, "operators", "Operator") {
                diagnostic_for_argument(
                    checker,
                    arguments,
                    "task_concurrency",
                    Some("max_active_tis_per_dag"),
                );
                diagnostic_for_argument(checker, arguments, "provide_context", None);
                check_trigger_rule_argument_value(checker, arguments);
                match segments {
                    [
                        "airflow",
                        ..,
                        "operators",
                        "trigger_dagrun",
                        "TriggerDagRunOperator",
                    ] => {
                        diagnostic_for_argument(
                            checker,
                            arguments,
                            "execution_date",
                            Some("logical_date"),
                        );
                    }
                    [
                        "airflow",
                        ..,
                        "operators",
                        "datetime",
                        "BranchDateTimeOperator",
                    ]
                    | [
                        "airflow",
                        ..,
                        "operators",
                        "weekday",
                        "BranchDayOfWeekOperator",
                    ]
                    | ["airflow", .., "sensors", "weekday", "DayOfWeekSensor"] => {
                        diagnostic_for_argument(
                            checker,
                            arguments,
                            "use_task_execution_day",
                            Some("use_task_logical_date"),
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Check whether a removed Airflow class attribute (include property) is called.
///
/// For example:
///
/// ```python
/// from airflow.linesage.hook import DatasetLineageInfo
///
/// info = DatasetLineageInfo()
/// info.dataset
/// ```
fn check_class_attribute(checker: &Checker, attribute_expr: &ExprAttribute) {
    let ExprAttribute { value, attr, .. } = attribute_expr;

    let Some(qualname) = typing::resolve_assignment(value, checker.semantic()) else {
        return;
    };

    let replacement = match *qualname.segments() {
        ["airflow", "providers_manager", "ProvidersManager"] => match attr.as_str() {
            "dataset_factories" => Replacement::AttrName("asset_factories"),
            "dataset_uri_handlers" => Replacement::AttrName("asset_uri_handlers"),
            "dataset_to_openlineage_converters" => {
                Replacement::AttrName("asset_to_openlineage_converters")
            }
            _ => return,
        },
        ["airflow", "lineage", "hook", "DatasetLineageInfo"] => match attr.as_str() {
            "dataset" => Replacement::AttrName("asset"),
            _ => return,
        },
        _ => return,
    };

    // Create the `Fix` first to avoid cloning `Replacement`.
    let fix = if let Replacement::AttrName(name) = replacement {
        Some(Fix::safe_edit(Edit::range_replacement(
            name.to_string(),
            attr.range(),
        )))
    } else {
        None
    };
    let mut diagnostic = checker.report_diagnostic(
        Airflow3Removal {
            deprecated: attr.to_string(),
            replacement,
        },
        attr.range(),
    );
    if let Some(fix) = fix {
        diagnostic.set_fix(fix);
    }
}

fn check_deprecated_context_key_value_access(
    checker: &Checker,
    value: &Expr,
    range: TextRange,
) -> bool {
    // access context["inlet_events"] via a string key is deprecated.
    if is_value_from_context_key(checker, value, "inlet_events") {
        checker.report_diagnostic(
            Airflow3Removal {
                deprecated: "inlet_events[\"<uri>\"]".to_string(),
                replacement: Replacement::Message(
                    "Accessing `inlet_events` via a string key is deprecated; use `context[\"inlet_events\"][Asset(uri=\"this://is-url\")]` instead of `context[\"inlet_events\"][\"this://is-url\"]`.",
                ),
            },
            range,
        );
        return true;
    }
    false
}

fn report_removed_context_key(checker: &Checker, key: &str, range: TextRange) {
    checker.report_diagnostic(
        Airflow3Removal {
            deprecated: key.to_string(),
            replacement: Replacement::None,
        },
        range,
    );
}

/// Check for deprecated/renamed context key access and report diagnostics.
fn check_deprecated_context_key(checker: &Checker, key: &str, range: TextRange) {
    if REMOVED_CONTEXT_KEYS.contains(&key) {
        report_removed_context_key(checker, key, range);
        return;
    }

    if key == "triggering_dataset_events" {
        let mut diagnostic = checker.report_diagnostic(
            Airflow3Removal {
                deprecated: "triggering_dataset_events".to_string(),
                replacement: Replacement::AttrName("triggering_asset_events"),
            },
            range,
        );
        diagnostic.set_fix(Fix::safe_edit(Edit::range_replacement(
            "\"triggering_asset_events\"".to_string(),
            range,
        )));
    }
}

/// Checks whether an Airflow 3.0–removed context key is used in a function decorated with `@task`.
///
/// Specifically, it flags the following two scenarios:
///
/// 1. A removed context key accessed via `context.get("...")` where context is coming from
///    `get_current_context` function.
///
/// ```python
/// from airflow.decorators import task
/// from airflow.utils.context import get_current_context
///
///
/// @task
/// def my_task():
///     context = get_current_context()
///     context.get("conf")  # 'conf' is removed in Airflow 3.0
/// ```
///
/// 2. A removed context key accessed via `context.get("...")` where context is a kwarg parameter.
///
/// ```python
/// from airflow.decorators import task
///
///
/// @task
/// def my_task(**context):
///     context.get("conf")  # 'conf' is removed in Airflow 3.0
/// ```
fn check_context_key_usage_in_call(checker: &Checker, call_expr: &ExprCall) {
    if !in_airflow_task_function(checker.semantic()) {
        return;
    }

    let Expr::Attribute(ExprAttribute { value, attr, .. }) = &*call_expr.func else {
        return;
    };

    if attr.as_str() != "get" {
        return;
    }

    let Some(Expr::StringLiteral(ExprStringLiteral {
        value: key,
        range,
        node_index: _,
    })) = call_expr.arguments.find_positional(0)
    else {
        return;
    };

    if check_deprecated_context_key_value_access(checker, value, *range) {
        return;
    }

    if !is_context_variable(checker, value) {
        return;
    }

    check_deprecated_context_key(checker, key.to_str(), *range);
}

/// Check if a subscript expression accesses a removed Airflow context variable.
/// If a removed key is found, push a corresponding diagnostic.
fn check_context_key_usage_in_subscript(checker: &Checker, subscript: &ExprSubscript) {
    if !in_airflow_task_function(checker.semantic()) {
        return;
    }

    let ExprSubscript { value, slice, .. } = subscript;

    let Some(ExprStringLiteral { value: key, .. }) = slice.as_string_literal_expr() else {
        return;
    };

    if check_deprecated_context_key_value_access(checker, value, slice.range()) {
        return;
    }

    if !is_context_variable(checker, value) {
        return;
    }

    check_deprecated_context_key(checker, key.to_str(), slice.range());
}

/// Check for removed attribute access on context key value.
fn check_removed_attribute_access_on_context_key(checker: &Checker, attr_expr: &ExprAttribute) {
    if !in_airflow_task_function(checker.semantic()) {
        return;
    }

    let attr = attr_expr.attr.as_str();

    let replacement = match attr {
        "external_trigger"
            if is_removed_context_key_attribute(checker, attr_expr, "dag_run", attr) =>
        {
            Replacement::Message(
                "`external_trigger` is removed; it cannot be accessed from `context[\"dag_run\"]`",
            )
        }
        _ => return,
    };

    let fix = if let Replacement::AttrName(name) = replacement {
        Some(Fix::safe_edit(Edit::range_replacement(
            name.to_string(),
            attr_expr.attr.range(),
        )))
    } else {
        None
    };

    let mut diagnostic = checker.report_diagnostic(
        Airflow3Removal {
            deprecated: attr.to_string(),
            replacement,
        },
        attr_expr.attr.range(),
    );

    if let Some(fix) = fix {
        diagnostic.set_fix(fix);
    }
}

/// Finds the parameter definition for a given name expression in a function.
fn is_kwarg_parameter(semantic: &SemanticModel, name: &ExprName) -> bool {
    let Some(binding_id) = semantic.only_binding(name) else {
        return false;
    };
    let binding = semantic.binding(binding_id);
    let Some(Stmt::FunctionDef(StmtFunctionDef { parameters, .. })) = binding.statement(semantic)
    else {
        return false;
    };
    // On valid syntax, `**kwargs` is always last. Avoid scanning the signature for every use.
    parameters
        .items
        .last()
        .is_some_and(|param| param.is_kwarg() && param.name.as_str() == name.id.as_str())
}

/// Check whether a removed Airflow class method is called.
///
/// For example:
///
/// ```python
/// from airflow.datasets.manager import DatasetManager
///
/// manager = DatasetManager()
/// manager.register_dataset_change()
/// ```
fn check_method(checker: &Checker, call_expr: &ExprCall) {
    let Expr::Attribute(ExprAttribute { attr, value, .. }) = &*call_expr.func else {
        return;
    };

    let Some(qualname) = typing::resolve_assignment(value, checker.semantic()) else {
        return;
    };

    let replacement = match qualname.segments() {
        ["airflow", "datasets", "manager", "DatasetManager"] => match attr.as_str() {
            "register_dataset_change" => Replacement::AttrName("register_asset_change"),
            "create_datasets" => Replacement::AttrName("create_assets"),
            "notify_dataset_created" => Replacement::AttrName("notify_asset_created"),
            "notify_dataset_changed" => Replacement::AttrName("notify_asset_changed"),
            "notify_dataset_alias_created" => Replacement::AttrName("notify_asset_alias_created"),
            _ => return,
        },
        ["airflow", "lineage", "hook", "HookLineageCollector"] => match attr.as_str() {
            "create_dataset" => Replacement::AttrName("create_asset"),
            "add_input_dataset" => Replacement::AttrName("add_input_asset"),
            "add_output_dataset" => Replacement::AttrName("add_output_asset"),
            "collected_datasets" => Replacement::AttrName("collected_assets"),
            _ => return,
        },
        ["airflow", "models", "dag", "DAG"] | ["airflow", "models", "DAG"] | ["airflow", "DAG"] => {
            match attr.as_str() {
                "create_dagrun" => Replacement::None,
                _ => return,
            }
        }
        ["airflow", "providers_manager", "ProvidersManager"] => match attr.as_str() {
            "initialize_providers_dataset_uri_resources" => {
                Replacement::AttrName("initialize_providers_asset_uri_resources")
            }
            _ => return,
        },
        [
            "airflow",
            "secrets",
            "local_filesystem",
            "LocalFilesystemBackend",
        ] => match attr.as_str() {
            "get_connections" => Replacement::AttrName("get_connection"),
            _ => return,
        },
        ["airflow", "datasets", ..] | ["airflow", "Dataset"] => match attr.as_str() {
            "iter_datasets" => Replacement::AttrName("iter_assets"),
            "iter_dataset_aliases" => Replacement::AttrName("iter_asset_aliases"),
            _ => return,
        },
        segments => {
            if is_airflow_secret_backend(segments) {
                match attr.as_str() {
                    "get_conn_uri" => Replacement::AttrName("get_conn_value"),
                    "get_connections" => Replacement::AttrName("get_connection"),
                    _ => return,
                }
            } else if is_airflow_hook(segments) {
                match attr.as_str() {
                    "get_connections" => Replacement::AttrName("get_connection"),
                    _ => return,
                }
            } else if is_airflow_auth_manager(segments) {
                if attr.as_str() == "is_authorized_dataset" {
                    Replacement::AttrName("is_authorized_asset")
                } else {
                    return;
                }
            } else {
                return;
            }
        }
    };
    // Create the `Fix` first to avoid cloning `Replacement`.
    let fix = if let Replacement::AttrName(name) = replacement {
        Some(Fix::safe_edit(Edit::range_replacement(
            name.to_string(),
            attr.range(),
        )))
    } else {
        None
    };

    let mut diagnostic = checker.report_diagnostic(
        Airflow3Removal {
            deprecated: attr.to_string(),
            replacement,
        },
        attr.range(),
    );
    if let Some(fix) = fix {
        diagnostic.set_fix(fix);
    }
}

/// Check whether a removed Airflow name is used.
///
/// For example:
///
/// ```python
/// from airflow.operators import subdag
/// from airflow.operators.subdag import SubDagOperator
///
/// # Accessing via attribute
/// subdag.SubDagOperator()
///
/// # Or, directly
/// SubDagOperator()
/// ```
fn check_name(checker: &Checker, expr: &Expr, range: TextRange) {
    let semantic = checker.semantic();

    let Some(qualified_name) = semantic.resolve_qualified_name(expr) else {
        return;
    };

    let replacement = match qualified_name.segments() {
        // airflow.PY\d{1,2}
        [
            "airflow",
            "PY36" | "PY37" | "PY38" | "PY39" | "PY310" | "PY311" | "PY312",
        ] => Replacement::Message("Use `sys.version_info` instead"),

        // airflow.api_connexion.security
        ["airflow", "api_connexion", "security", "requires_access"] => Replacement::Message(
            "Use `airflow.api_fastapi.core_api.security.requires_access_*` instead",
        ),
        [
            "airflow",
            "api_connexion",
            "security",
            "requires_access_dataset",
        ] => Replacement::Rename {
            module: "airflow.api_fastapi.core_api.security",
            name: "requires_access_asset",
        },

        // airflow.auth.managers
        [
            "airflow",
            "auth",
            "managers",
            "base_auth_manager",
            "BaseAuthManager",
        ] => Replacement::Rename {
            module: "airflow.api_fastapi.auth.managers.base_auth_manager",
            name: "BaseAuthManager",
        },
        [
            "airflow",
            "auth",
            "managers",
            "models",
            "resource_details",
            "DatasetDetails",
        ] => Replacement::Rename {
            module: "airflow.api_fastapi.auth.managers.models.resource_details",
            name: "AssetDetails",
        },

        // airflow.configuration
        [
            "airflow",
            "configuration",
            rest @ ("as_dict" | "get" | "getboolean" | "getfloat" | "getint" | "has_option"
            | "remove_option" | "set"),
        ] => Replacement::SourceModuleMoved {
            module: "airflow.configuration",
            name: format!("conf.{rest}"),
        },

        // airflow.contrib.*
        ["airflow", "contrib", ..] => {
            Replacement::Message("The whole `airflow.contrib` module has been removed.")
        }

        // airflow.datasets.manager
        ["airflow", "datasets", "manager", rest] => match *rest {
            "DatasetManager" => Replacement::Rename {
                module: "airflow.assets.manager",
                name: "AssetManager",
            },
            "dataset_manager" => Replacement::Rename {
                module: "airflow.assets.manager",
                name: "asset_manager",
            },
            "resolve_dataset_manager" => Replacement::Rename {
                module: "airflow.assets.manager",
                name: "resolve_asset_manager",
            },
            _ => return,
        },
        // airflow.datasets
        ["airflow", "datasets", "DatasetAliasEvent"] => Replacement::None,
        ["airflow", "datasets", "DatasetEvent"] => Replacement::Message(
            "`DatasetEvent` has been made private in Airflow 3. \
             Use `dict[str, Any]` for the time being. \
             An `AssetEvent` type will be added to the apache-airflow-task-sdk in a future version.",
        ),

        // airflow.hooks
        ["airflow", "hooks", "base_hook", "BaseHook"] => {
            Replacement::SourceModuleMovedWithMessage {
                module: "airflow.hooks.base",
                name: "BaseHook".to_string(),
                message: "Import `BaseHook` from `airflow.hooks.base` is suggested in Airflow 3.0, but it is deprecated in Airflow 3.1+.",
                suggest_fix: true,
            }
        }

        // airflow.lineage.hook
        ["airflow", "lineage", "hook", "DatasetLineageInfo"] => Replacement::Rename {
            module: "airflow.lineage.hook",
            name: "AssetLineageInfo",
        },

        // airflow.listeners.spec
        ["airflow", "listeners", "spec", "dataset", rest] => match *rest {
            "on_dataset_created" => Replacement::Rename {
                module: "airflow.listeners.spec.asset",
                name: "on_asset_created",
            },
            "on_dataset_changed" => Replacement::Rename {
                module: "airflow.listeners.spec.asset",
                name: "on_asset_changed",
            },
            _ => return,
        },

        // airflow.metrics.validators
        ["airflow", "metrics", "validators", rest] => match *rest {
            "AllowListValidator" => Replacement::Rename {
                module: "airflow.metrics.validators",
                name: "PatternAllowListValidator",
            },
            "BlockListValidator" => Replacement::Rename {
                module: "airflow.metrics.validators",
                name: "PatternBlockListValidator",
            },
            _ => return,
        },

        // airflow.notifications
        ["airflow", "notifications", "basenotifier", "BaseNotifier"] => {
            Replacement::SourceModuleMovedToSDK {
                module: "airflow.sdk.bases.notifier",
                name: "BaseNotifier".to_string(),
                version: "1.0.0",
            }
        }

        // airflow.operators
        ["airflow", "operators", "subdag", ..] => {
            Replacement::Message("The whole `airflow.subdag` module has been removed.")
        }
        ["airflow", "operators", "postgres_operator", "Mapping"] => Replacement::None,
        ["airflow", "operators", "python", "get_current_context"] => {
            Replacement::SourceModuleMovedToSDK {
                module: "airflow.sdk",
                name: "get_current_context".to_string(),
                version: "1.0.0",
            }
        }

        // airflow.secrets
        ["airflow", "secrets", "local_filesystem", "load_connections"] => Replacement::Rename {
            module: "airflow.secrets.local_filesystem",
            name: "load_connections_dict",
        },

        // airflow.security
        ["airflow", "security", "permissions", "RESOURCE_DATASET"] => Replacement::Rename {
            module: "airflow.security.permissions",
            name: "RESOURCE_ASSET",
        },

        // airflow.sensors
        [
            "airflow",
            "sensors",
            "base_sensor_operator",
            "BaseSensorOperator",
        ] => Replacement::SourceModuleMovedToSDK {
            module: "airflow.sdk.bases.sensor",
            name: "BaseSensorOperator".to_string(),
            version: "1.0.0",
        },

        // airflow.timetables
        [
            "airflow",
            "timetables",
            "simple",
            "DatasetTriggeredTimetable",
        ] => Replacement::Rename {
            module: "airflow.timetables.simple",
            name: "AssetTriggeredTimetable",
        },

        // airflow.triggers
        ["airflow", "triggers", "external_task", "TaskStateTrigger"] => Replacement::None,

        // airflow.utils
        ["airflow", "utils", rest @ ..] => match &rest {
            // airflow.utils.dag_cycle_tester
            ["dag_cycle_tester", "test_cycle"] => Replacement::None,

            // airflow.utils.db
            ["db", "create_session"] => Replacement::None,

            // airflow.utils.dates
            ["dates", "date_range"] => Replacement::None,
            ["dates", "days_ago"] => {
                Replacement::Message("Use `pendulum.today('UTC').add(days=-N, ...)` instead")
            }
            [
                "dates",
                "parse_execution_date" | "round_time" | "scale_time_units" | "infer_time_unit",
            ] => Replacement::None,

            // airflow.utils.file
            ["file", "TemporaryDirectory"] => Replacement::Rename {
                module: "tempfile",
                name: "TemporaryDirectory",
            },
            ["file", "mkdirs"] => Replacement::Message("Use `pathlib.Path({path}).mkdir` instead"),

            // airflow.utils.helpers
            ["helpers", "chain"] => Replacement::SourceModuleMovedToSDK {
                module: "airflow.sdk",
                name: "chain".to_string(),
                version: "1.0.0",
            },
            ["helpers", "cross_downstream"] => Replacement::SourceModuleMovedToSDK {
                module: "airflow.sdk",
                name: "cross_downstream".to_string(),
                version: "1.0.0",
            },

            // airflow.utils.log.secrets_masker
            ["log", "secrets_masker"] => Replacement::SourceModuleMovedToSDK {
                module: "airflow.sdk.execution_time",
                name: "secrets_masker".to_string(),
                version: "1.0.0",
            },

            // airflow.utils.state
            ["state", "SHUTDOWN" | "terminating_states"] => Replacement::None,

            // airflow.utils.trigger_rule
            ["trigger_rule", "TriggerRule", "DUMMY"] => Replacement::None,
            _ => return,
        },

        // airflow.www
        [
            "airflow",
            "www",
            "auth",
            "has_access" | "has_access_dataset",
        ] => Replacement::None,
        [
            "airflow",
            "www",
            "utils",
            "get_sensitive_variables_fields" | "should_hide_value_for_key",
        ] => Replacement::None,

        // airflow.providers.amazon
        [
            "airflow",
            "providers",
            "amazon",
            "aws",
            "datasets",
            "s3",
            rest,
        ] => match *rest {
            "create_dataset" => Replacement::Rename {
                module: "airflow.providers.amazon.aws.assets.s3",
                name: "create_asset",
            },
            "convert_dataset_to_openlineage" => Replacement::Rename {
                module: "airflow.providers.amazon.aws.assets.s3",
                name: "convert_asset_to_openlineage",
            },
            "sanitize_uri" => Replacement::Rename {
                module: "airflow.providers.amazon.aws.assets.s3",
                name: "sanitize_uri",
            },
            _ => return,
        },
        [
            "airflow",
            "providers",
            "amazon",
            "aws",
            "auth_manager",
            "avp",
            "entities",
            "AvpEntities",
            "DATASET",
        ] => Replacement::Rename {
            module: "airflow.providers.amazon.aws.auth_manager.avp.entities",
            name: "AvpEntities.ASSET",
        },

        // airflow.providers.common.io
        // airflow.providers.common.io.datasets.file
        [
            "airflow",
            "providers",
            "common",
            "io",
            "datasets",
            "file",
            rest,
        ] => match *rest {
            "create_dataset" => Replacement::Rename {
                module: "airflow.providers.common.io.assets.file",
                name: "create_asset",
            },
            "convert_dataset_to_openlineage" => Replacement::Rename {
                module: "airflow.providers.common.io.assets.file",
                name: "convert_asset_to_openlineage",
            },
            "sanitize_uri" => Replacement::Rename {
                module: "airflow.providers.common.io.assets.file",
                name: "sanitize_uri",
            },
            _ => return,
        },

        // airflow.providers.google
        // airflow.providers.google.datasets
        ["airflow", "providers", "google", "datasets", rest @ ..] => match &rest {
            ["bigquery", "create_dataset"] => Replacement::Rename {
                module: "airflow.providers.google.assets.bigquery",
                name: "create_asset",
            },
            ["gcs", "create_dataset"] => Replacement::Rename {
                module: "airflow.providers.google.assets.gcs",
                name: "create_asset",
            },
            ["gcs", "convert_dataset_to_openlineage"] => Replacement::Rename {
                module: "airflow.providers.google.assets.gcs",
                name: "convert_asset_to_openlineage",
            },
            ["gcs", "sanitize_uri"] => Replacement::Rename {
                module: "airflow.providers.google.assets.gcs",
                name: "sanitize_uri",
            },

            _ => return,
        },

        // airflow.providers.mysql
        [
            "airflow",
            "providers",
            "mysql",
            "datasets",
            "mysql",
            "sanitize_uri",
        ] => Replacement::Rename {
            module: "airflow.providers.mysql.assets.mysql",
            name: "sanitize_uri",
        },

        // airflow.providers.postgres
        [
            "airflow",
            "providers",
            "postgres",
            "datasets",
            "postgres",
            "sanitize_uri",
        ] => Replacement::Rename {
            module: "airflow.providers.postgres.assets.postgres",
            name: "sanitize_uri",
        },

        // airflow.providers.openlineage
        // airflow.providers.openlineage.utils.utils
        [
            "airflow",
            "providers",
            "openlineage",
            "utils",
            "utils",
            rest,
        ] => match *rest {
            "DatasetInfo" => Replacement::Rename {
                module: "airflow.providers.openlineage.utils.utils",
                name: "AssetInfo",
            },

            "translate_airflow_dataset" => Replacement::Rename {
                module: "airflow.providers.openlineage.utils.utils",
                name: "translate_airflow_asset",
            },
            _ => return,
        },

        // airflow.providers.trino
        [
            "airflow",
            "providers",
            "trino",
            "datasets",
            "trino",
            "sanitize_uri",
        ] => Replacement::Rename {
            module: "airflow.providers.trino.assets.trino",
            name: "sanitize_uri",
        },

        _ => return,
    };

    let (module, name) = match &replacement {
        Replacement::Rename { module, name } => (module, *name),
        Replacement::SourceModuleMoved { module, name } => (module, name.as_str()),
        Replacement::SourceModuleMovedToSDK { module, name, .. } => (module, name.as_str()),
        Replacement::SourceModuleMovedWithMessage {
            module,
            name,
            suggest_fix,
            ..
        } if *suggest_fix => (module, name.as_str()),
        _ => {
            checker.report_diagnostic(
                Airflow3Removal {
                    deprecated: qualified_name.to_string(),
                    replacement: replacement.clone(),
                },
                range,
            );
            return;
        }
    };

    if is_guarded_by_try_except(expr, module, name, checker.semantic()) {
        return;
    }

    let import_target = name.split('.').next().unwrap_or(name);
    let mut diagnostic = checker.report_diagnostic(
        Airflow3Removal {
            deprecated: qualified_name.to_string(),
            replacement: replacement.clone(),
        },
        range,
    );

    if let Some(fix) = generate_import_edit(expr, checker, module, import_target, range)
        .or_else(|| generate_remove_and_runtime_import_edit(expr, checker, module, name))
    {
        diagnostic.set_fix(fix);
    }
}

/// Check whether a customized Airflow plugin contains removed extensions.
///
/// For example:
///
/// ```python
/// from airflow.plugins_manager import AirflowPlugin
///
///
/// class CustomizePlugin(AirflowPlugin)
///     executors = "some.third.party.executor"
/// ```
fn check_airflow_plugin_extension(
    checker: &Checker,
    expr: &Expr,
    name: &str,
    class_def: &StmtClassDef,
) {
    if matches!(name, "executors" | "operators" | "sensors" | "hooks") {
        if class_def.bases().iter().any(|class_base| {
            checker.semantic().matches_qualified_name(
                class_base,
                &["airflow", "plugins_manager", "AirflowPlugin"],
            )
        }) {
            checker.report_diagnostic(
                Airflow3Removal {
                    deprecated: name.to_string(),
                    replacement: Replacement::Message(
                        "This extension should just be imported as a regular python module.",
                    ),
                },
                expr.range(),
            );
        }
    }
}

/// Check if the `deprecated` keyword argument is being used and create a diagnostic if so along
/// with a possible `replacement`.
fn diagnostic_for_argument(
    checker: &Checker,
    arguments: &Arguments,
    deprecated: &str,
    replacement: Option<&'static str>,
) {
    let Some(keyword) = arguments.find_keyword(deprecated) else {
        return;
    };
    let range = keyword
        .arg
        .as_ref()
        .map_or_else(|| keyword.range(), Ranged::range);
    let mut diagnostic = checker.report_diagnostic(
        Airflow3Removal {
            deprecated: deprecated.to_string(),
            replacement: match replacement {
                Some(name) => Replacement::AttrName(name),
                None => Replacement::None,
            },
        },
        range,
    );

    if let Some(replacement) = replacement {
        diagnostic.set_fix(Fix::safe_edit(Edit::range_replacement(
            replacement.to_string(),
            range,
        )));
    }
}

/// Check whether the symbol is coming from the `secrets` builtin or provider module which ends
/// with `Backend`.
fn is_airflow_secret_backend(segments: &[&str]) -> bool {
    is_airflow_builtin_or_provider(segments, "secrets", "Backend")
}

/// Check whether the symbol is coming from the `hooks` builtin or provider module which ends
/// with `Hook`.
fn is_airflow_hook(segments: &[&str]) -> bool {
    is_airflow_builtin_or_provider(segments, "hooks", "Hook")
}

/// Check whether the symbol is coming from the `log` builtin or provider module which ends
/// with `TaskHandler`.
fn is_airflow_task_handler(segments: &[&str]) -> bool {
    is_airflow_builtin_or_provider(segments, "log", "TaskHandler")
}

/// Check whether the symbol is coming from the `auth.manager` builtin or provider `auth_manager` module which ends
/// with `AuthManager`.
fn is_airflow_auth_manager(segments: &[&str]) -> bool {
    match segments {
        ["airflow", "auth", "manager", rest @ ..] => {
            if let Some(last_element) = rest.last() {
                last_element.ends_with("AuthManager")
            } else {
                false
            }
        }

        ["airflow", "providers", rest @ ..] => {
            if let (Some(pos), Some(last_element)) =
                (rest.iter().position(|&s| s == "auth_manager"), rest.last())
            {
                pos + 1 < rest.len() && last_element.ends_with("AuthManager")
            } else {
                false
            }
        }

        _ => false,
    }
}

/// Check it's "execute" method inherits from Airflow base operator
///
/// For example:
///
/// ```python
/// from airflow.models.baseoperator import BaseOperator
///
/// class CustomOperator(BaseOperator):
///     def execute(self):
///         pass
/// ```
fn is_execute_method_inherits_from_airflow_operator(
    function_def: &StmtFunctionDef,
    semantic: &SemanticModel,
) -> bool {
    is_method_in_subclass(function_def, semantic, "execute", |qualified_name| {
        matches!(qualified_name.segments(), ["airflow", .., "BaseOperator"])
    })
}

/// Check if an expression is a valid Airflow context variable.
fn is_context_variable(checker: &Checker, expr: &Expr) -> bool {
    let is_kwarg = expr
        .as_name_expr()
        .is_some_and(|name| is_kwarg_parameter(checker.semantic(), name));

    let is_from_get_current_context = typing::resolve_assignment(expr, checker.semantic())
        .is_some_and(|qualified_name| {
            matches!(
                qualified_name.segments(),
                ["airflow", "utils", "context", "get_current_context"]
            )
        });

    is_kwarg || is_from_get_current_context
}

/// Check if an expression accesses a specific context key. It returns `true` if `expr`
/// accesses the given `key` from an Airflow context variable via either subscript or
/// `.get()` method.
fn is_context_key_access(checker: &Checker, expr: &Expr, key: &str) -> bool {
    // context["key"]
    if let Expr::Subscript(ExprSubscript { value, slice, .. }) = expr {
        if let Some(ExprStringLiteral {
            value: slice_key, ..
        }) = slice.as_string_literal_expr()
        {
            if slice_key.to_str() == key && is_context_variable(checker, value) {
                return true;
            }
        }
    }
    // context.get("key")
    if let Expr::Call(ExprCall {
        func, arguments, ..
    }) = expr
    {
        if let Expr::Attribute(ExprAttribute { value, attr, .. }) = func.as_ref() {
            if attr.as_str() == "get" {
                if let Some(Expr::StringLiteral(ExprStringLiteral { value: arg_key, .. })) =
                    arguments.find_positional(0)
                {
                    if arg_key.to_str() == key && is_context_variable(checker, value) {
                        return true;
                    }
                }
            }
        }
    }

    false
}

/// Check if an expression is or resolves to an access of a specific context key.
///
/// Returns `true` if `expr` is:
/// - Direct access: `context["key"]` or `context.get("key")`
/// - Variable bound to context key: `x = context["key"]; x`
fn is_value_from_context_key(checker: &Checker, expr: &Expr, context_key: &str) -> bool {
    if is_context_key_access(checker, expr, context_key) {
        return true;
    }

    let semantic = checker.semantic();
    expr.as_name_expr()
        .and_then(|name| semantic.only_binding(name))
        .map(|id| semantic.binding(id))
        .and_then(|binding| typing::find_binding_value(binding, semantic))
        .is_some_and(|bound_value| is_context_key_access(checker, bound_value, context_key))
}

/// Check for removed attributes on context key values.
///
/// Returns `true` if `attr_expr` accesses a removed attribute on a context key value,
/// which can be used to determine whether to report a diagnostic.
///
/// Examples for `context_key="dag_run"`, `removed_attr="external_trigger"`:
/// ```python
/// context["dag_run"].external_trigger
/// context.get("dag_run").external_trigger
/// dag_run = context["dag_run"]; dag_run.external_trigger
/// ```
fn is_removed_context_key_attribute(
    checker: &Checker,
    attr_expr: &ExprAttribute,
    context_key: &str,
    removed_attr: &str,
) -> bool {
    let ExprAttribute { value, attr, .. } = attr_expr;

    if attr.as_str() != removed_attr {
        return false;
    }

    is_value_from_context_key(checker, value, context_key)
}

/// Check for the use of the `@apply_defaults` decorator.
///
/// `apply_defaults` is now unconditionally done in Airflow 3.0 and can be safely removed.
///
/// For example:
///
/// ```python
/// from airflow.models.baseoperator import BaseOperator
/// from airflow.utils.decorators import apply_defaults
///
/// class ExampleOperator(BaseOperator):
///     @apply_defaults
///     def __init__(self, message, **kwargs):
///         super().__init__(**kwargs)
///         self.message = message
/// ```
fn check_apply_defaults_decorator(checker: &Checker, function_def: &StmtFunctionDef) {
    for decorator in &function_def.decorator_list {
        if checker.semantic().matches_qualified_name(
            map_callable(&decorator.expression),
            &["airflow", "utils", "decorators", "apply_defaults"],
        ) {
            let mut diagnostic = checker.report_diagnostic(
                Airflow3Removal {
                    deprecated: "apply_defaults".to_string(),
                    replacement: Replacement::Message(
                        "`apply_defaults` is now unconditionally done and can be safely removed.",
                    ),
                },
                decorator.range(),
            );
            let range = checker.locator().full_lines_range(decorator.range());
            diagnostic.set_fix(Fix::safe_edit(Edit::range_deletion(range)));
        }
    }
}

/// Check if `trigger_rule` argument contains a deprecated value.
///
/// Check both string literal and `TriggerRule` enum usages:
///
/// ```python
/// from airflow.operators.empty import EmptyOperator
/// from airflow.utils.trigger_rule import TriggerRule
///
/// # String literal
/// EmptyOperator(task_id="my_task", trigger_rule="none_failed_or_skipped")
///
/// # Enum value
/// EmptyOperator(task_id="my_task", trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
/// ```
fn check_trigger_rule_argument_value(checker: &Checker, arguments: &Arguments) {
    let Some(keyword) = arguments.find_keyword("trigger_rule") else {
        return;
    };

    // Check for string literal value
    if let Some(value) = keyword.value.as_string_literal_expr() {
        if value.value.to_str() == "none_failed_or_skipped" {
            let mut diagnostic = checker.report_diagnostic(
                Airflow3Removal {
                    deprecated: "none_failed_or_skipped".to_string(),
                    replacement: Replacement::AttrName("none_failed_min_one_success"),
                },
                value.range(),
            );
            diagnostic.set_fix(Fix::safe_edit(Edit::range_replacement(
                "\"none_failed_min_one_success\"".to_string(),
                value.range(),
            )));
        }
        return;
    }

    // Check for TriggerRule enum value
    if let Some(qualified_name) = checker.semantic().resolve_qualified_name(&keyword.value) {
        if matches!(
            qualified_name.segments(),
            [
                "airflow",
                "utils",
                "trigger_rule",
                "TriggerRule",
                "NONE_FAILED_OR_SKIPPED"
            ]
        ) {
            let mut diagnostic = checker.report_diagnostic(
                Airflow3Removal {
                    deprecated: qualified_name.to_string(),
                    replacement: Replacement::AttrName("NONE_FAILED_MIN_ONE_SUCCESS"),
                },
                keyword.value.range(),
            );
            diagnostic.set_fix(Fix::safe_edit(Edit::range_replacement(
                "TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS".to_string(),
                keyword.value.range(),
            )));
        }
    }
}
