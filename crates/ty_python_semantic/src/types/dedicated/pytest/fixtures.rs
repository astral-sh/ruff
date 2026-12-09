//! Models the semantic relationships that pytest creates between fixtures and parameters.
//!
//! We aim to support pytest 6.2.5 and later. [Pytest 6.2.5] was the first release
//! to support Python 3.10, ty's oldest officially supported Python version.
//!
//! [Pytest 6.2.5]: https://github.com/pytest-dev/pytest/releases/tag/6.2.5
//!
//! Pytest injects fixture values by matching parameter names to fixtures available in a particular
//! search scope. Ordinary Python name resolution does not represent that relationship: the
//! parameter is a local definition, and the fixture function may be defined in another scope.
//! This module therefore overlays the pytest relationship on top of the parameter's normal
//! Python definition (which is preserved).
//!
//! The model distinguishes four concepts:
//!
//! - A [`FixtureDeclaration`] is a function decorated with `pytest.fixture`, `pytest.yield_fixture`,
//!   or `pytest_asyncio.fixture`.
//! - A [`FixtureExposure`] is the name under which that declaration is available during fixture
//!   lookup. The decorator's `name` argument can make this differ from the Python binding name.
//! - A [`FixtureRequest`] is an eligible parameter in a collected test or another fixture function.
//! - A [`FixtureBinding`] links a request to the selected declaration and the exposures through
//!   which it was found.
//!
//! For example:
//!
//! ```py
//! import pytest
//!
//! @pytest.fixture(name="database")  # Exposure: the public fixture name is `database`.
//! def make_database():              # Declaration: this decorated function is the fixture identity.
//!     return object()
//!
//! # Request: the parameter asks for the fixture exposed as `database`.
//! # Binding: fixture lookup connects the request to the `make_database` declaration.
//! def test_query(database):
//!     assert database is not None
//! ```
//!
//! We provide three entry points to this model:
//!
//! - [`fixture_parameter_type`] returns the type of the value pytest injects into a parameter.
//! - [`fixture_bindings_for_parameter`]: Given a parameter definition, it classifies the parameter as
//!   a possible request, inspects fixture search scopes in pytest precedence order, and returns every
//!   equally viable declaration in the first matching scope. Language server and type-inference
//!   features can consume this data without changing general definition, reference or rename behavior
//!   for the parameter.
//! - [`fixture_exposures_for_definition`]: Given a definition, it returns the fixture exposures made
//!   available by that definition, including those reached through imports. Each exposure records the
//!   fixture's public name, canonical declaration, and local and source bindings.

use std::borrow::Cow;
use std::cmp::Ordering;

use itertools::Either;
use ruff_db::files::{FileRange, system_path_to_file};
use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_db::source::read_source_text;
use ruff_db::system::{SystemPath, SystemPathBuf};
use ruff_python_ast::{self as ast, name::Name};
use ruff_python_trivia::NameMatcher;
use ruff_text_size::TextRange;
use rustc_hash::{FxHashMap, FxHashSet};
use ty_module_resolver::{
    KnownModule, ModuleName, SearchPath, file_to_module, resolve_module_for_import_from,
    resolve_real_module, resolve_real_module_confident, stub_file_to_real_module,
};
use ty_python_core::ast_node_ref::AstNodeRef;
use ty_python_core::definition::{Definition, DefinitionKind, ParameterDefinitionNodeKind};
use ty_python_core::scope::{FileScopeId, ScopeId, ScopeKind};
use ty_python_core::{
    EvaluationMode, Program, ProgramFile, global_scope, place_table, semantic_index, use_def_map,
};

use super::collection::{PytestTestKind, pytest_test_for_binding};
use super::is_available_definition;
use crate::lexical_name_path::lexical_name_path_for_definition;
use crate::place::definitions::{DefinitionResolution, definitions_for_module_global};
use crate::types::call::CallArguments;
use crate::types::function::{
    FunctionBodyKind, FunctionExecutionKind, FunctionType, KnownFunction,
};
use crate::types::infer::{function_known_decorators, infer_definition_types, original_class_type};
use crate::types::signatures::{
    CallableSignature, Parameter as SignatureParameter, Parameters, Signature,
};
use crate::types::typevar::TypeVarSet;
use crate::types::{
    ClassBase, ClassLiteral, KnownClass, ProgramEnvironment, Type, UnionType,
    definition_expression_type, extract_fixed_length_iterable_element_types, may_exist_at_runtime,
};
use crate::{Db, FxIndexMap, FxIndexSet};

/// Returns the type pytest injects into `parameter`, or `None` if no fixture matches.
pub(crate) fn fixture_parameter_type<'db>(
    db: &'db dyn Db,
    function: &ast::StmtFunctionDef,
    parameter: Definition<'db>,
) -> Option<Type<'db>> {
    if !may_request_fixtures(function) {
        return None;
    }

    let bindings = resolve_fixture_bindings(db, parameter);
    if bindings.is_empty() {
        return None;
    }

    Some(UnionType::from_elements(
        db,
        &ProgramEnvironment::from_definition(parameter),
        bindings
            .iter()
            .map(|binding| fixture_value_type(db, binding.declaration)),
    ))
}

/// Returns whether `function` might request pytest fixtures.
///
/// Both tests and fixtures can request fixtures. A decorator can mark a function
/// with any name as a fixture, so we keep all decorated functions as candidates
/// without resolving their decorators.
fn may_request_fixtures(function: &ast::StmtFunctionDef) -> bool {
    function.name.starts_with("test") || !function.decorator_list.is_empty()
}

/// Infers the type pytest injects from the callable passed to `@pytest.fixture`.
///
/// We infer a single type for each fixture declaration. We don't specialize it
/// for individual tests, even when parametrization or fixture overrides affect
/// the values supplied to the fixture.
#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, id, _, _| Type::divergent(id),
    cycle_fn=|db, cycle, previous: &Type<'db>, ty: Type<'db>, declaration: FixtureDeclaration<'db>| {
        let env = ProgramEnvironment::from_definition(declaration.definition(db));
        ty.cycle_normalized(db, &env, *previous, cycle)
    },
    heap_size=ruff_memory_usage::heap_size
)]
fn fixture_value_type<'db>(db: &'db dyn Db, declaration: FixtureDeclaration<'db>) -> Type<'db> {
    let fixture = declaration.definition(db);
    let env = ProgramEnvironment::from_definition(fixture);
    let Some(callable) = fixture_callable(db, &env, declaration) else {
        return Type::unknown();
    };

    let callable = callable.resolve_type_alias(db);
    let signatures = fixture_signature(db, &env, callable);
    let Some([signature]) = signatures.as_ref().map(|s| s.overloads.as_slice()) else {
        return Type::unknown();
    };

    let value = fixture_value_type_from_callable(db, &env, callable, signature);

    // We fall back to `Unknown` when a fixture's value type contains free type variables.
    // We may implement fixture specialization in the future, but a survey of the projects
    // in our ecosystem test suite at time of writing suggests that it would not have much
    // effect in practice.
    if value.free_typevars(db, &env).0 != TypeVarSet::None {
        return Type::unknown();
    }

    value
}

/// Returns the type of the callable passed to `@pytest.fixture` after applying the decorators below it.
///
/// For example, `@contextmanager` below `@pytest.fixture` turns a generator function into a function
/// that returns a context manager. Pytest injects that context manager into the test.
fn fixture_callable<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    declaration: FixtureDeclaration<'db>,
) -> Option<Type<'db>> {
    let fixture = declaration.definition(db);
    let inference = infer_definition_types(db, fixture);
    let function = inference.function_type(fixture)?;
    let mut callable = Type::FunctionLiteral(function);

    let inner_decorators = declaration.inner_decorators(db);
    if inner_decorators == 0 {
        return Some(callable);
    }

    let module = parsed_module(db, fixture.python_file(db)).load(db);
    let node = function.node(db, fixture.file(db), &module);

    for decorator in node.decorator_list.iter().rev().take(inner_decorators) {
        let decorator_ty = inference.expression_type(&decorator.expression);
        let bindings = decorator_ty
            .try_call(db, env, &CallArguments::positional([callable]))
            .ok()?;
        callable = bindings.return_type(db, env);
    }

    Some(callable)
}

fn fixture_signature<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    fixture_ty: Type<'db>,
) -> Option<Cow<'db, CallableSignature<'db>>> {
    if let Type::FunctionLiteral(function) = fixture_ty {
        return Some(function.signature_with_inferred_return_type(db));
    }

    let single = fixture_ty.try_upcast_to_callable(db, env)?.exactly_one()?;

    Some(Cow::Borrowed(single.signatures(db)))
}

/// Pytest inspects the fixture function to determine whether to use its return
/// value or its first yielded value. For async fixtures, we assume that a plugin
/// such as `pytest-asyncio` or `AnyIO` handles the fixture. We don't check whether
/// such a plugin is installed or configured to handle it.
fn fixture_value_type_from_callable<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    callable: Type<'db>,
    signature: &Signature<'db>,
) -> Type<'db> {
    let callable = match callable {
        Type::BoundMethod(method) => method.func(db),
        _ => callable,
    };

    // When `@pytest.fixture` receives a callable instance, pytest can't tell
    // from inspecting the instance itself whether `__call__` is async or a
    // generator function, so it injects the call result unchanged.
    if let Type::NominalInstance(_) = callable {
        return signature.return_ty;
    }

    let Some(function) = fixture_function(db, callable, signature) else {
        return fixture_value_type_from_signature(db, env, signature);
    };

    let literal = function.literal(db);
    let first_yield = |mode| {
        signature
            .return_ty
            .try_iterate_with_mode(db, env, mode)
            .map(|elements| elements.homogeneous_element_type(db, env))
            .unwrap_or_else(|_| Type::unknown())
    };

    match literal.last_definition.kind(db) {
        // Only generator functions ask pytest to advance the iterator. A regular function
        // returning an iterator provides the iterator itself.
        FunctionExecutionKind::Generator => first_yield(EvaluationMode::Sync),
        FunctionExecutionKind::AsyncGenerator => first_yield(EvaluationMode::Async),

        // A fixture that only raises `NotImplementedError` may stand in for an override.
        // If the base fixture declares `Iterator[T]`, the override could yield `T` or return
        // the iterator itself. We can't tell which value pytest will inject.
        _ if literal.body_kind(db) == FunctionBodyKind::AlwaysRaisesNotImplementedError => {
            Type::unknown()
        }

        FunctionExecutionKind::Regular => signature.return_ty,
        FunctionExecutionKind::Coroutine => signature
            .return_ty
            .try_await(db, env)
            .unwrap_or_else(|_| Type::unknown()),
    }
}

fn fixture_value_type_from_signature<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    signature: &Signature<'db>,
) -> Type<'db> {
    let return_ty = signature.return_ty.resolve_type_alias(db);
    if return_ty.is_dynamic() || return_ty.is_object() {
        return signature.return_ty;
    }

    // A regular function can return the same object as a coroutine or generator
    // function. The return type alone can't tell us whether pytest or a plugin
    // will pass that object to the test, await it, or take its first yielded value.
    let ambiguous = [
        KnownClass::CoroutineType,
        KnownClass::GeneratorType,
        KnownClass::AsyncGeneratorType,
    ]
    .into_iter()
    .any(|class| {
        class
            .to_instance_unknown(db, env)
            .is_assignable_to(db, env, return_ty)
    });

    if ambiguous {
        Type::unknown()
    } else {
        signature.return_ty
    }
}

fn fixture_function<'db>(
    db: &'db dyn Db,
    callable: Type<'db>,
    signature: &Signature<'db>,
) -> Option<FunctionType<'db>> {
    match callable {
        Type::FunctionLiteral(function) => Some(function),
        // Return type inference generalizes a nested wrapper to a callable, but its
        // signature can still identify the wrapper's definition.
        Type::Callable(wrapper) if wrapper.is_function_like(db) => {
            let definition = signature.definition()?;
            infer_definition_types(db, definition).function_type(definition)
        }
        _ => None,
    }
}

/// Resolves pytest fixtures requested by `parameter`.
///
/// This function can be used to resolve either a fixture requested by a test
/// function (`consumer` in context "A" below) or a fixture requested by another
/// fixture (`dependency` in context "B" below):
///
/// ```py
/// import pytest
///
/// def test_consumer(consumer): ...  # A
///
/// @pytest.fixture
/// def dependency(): ...
///
/// @pytest.fixture
/// def consumer(dependency): ...  # B
/// ```
///
/// At present, we search the parameter's class hierarchy, module, enclosing
/// conftest hierarchy, plugins registered through `pytest_plugins`, and installed
/// core pytest plugins. Fixtures from other plugins are not yet supported.
///
/// We resolve fixtures relative to the function that declares the parameter.
/// Pytest resolves them relative to the test being executed. These two lookup
/// contexts usually coincide for test functions, but can differ for inherited
/// test methods and for fixtures requested by other fixtures. For example:
///
/// ```py
/// import pytest
///
/// def test_consumer(consumer): ...  # A
///
/// class TestOverride:
///     @pytest.fixture
///     def dependency(self): ...
///
///     def test_consumer(self, consumer): ...  # C
///
/// @pytest.fixture
/// def dependency(): ...
///
/// @pytest.fixture
/// def consumer(dependency): ...  # B
/// ```
///
/// There is no single correct answer for the resolution at B in this example.
/// Rather, it depends on the test that requests `consumer`: if it is requested
/// at A then the correct answer is the global `dependency` fixture, but if it
/// is requested at C then the correct answer is `TestOverride.dependency`. We
/// might eventually return all statically reachable definitions of a fixture
/// named `dependency`, but for now we just resolve both A and B with the same
/// approach (a search through lexical scopes). That always resolves that to the
/// global `dependency` fixture at B even though that result is incomplete.
pub fn fixture_bindings_for_parameter<'db>(
    db: &'db dyn Db,
    parameter: Definition<'db>,
) -> &'db [FixtureBinding<'db>] {
    let DefinitionKind::Parameter(ParameterDefinitionNodeKind::Parameter(_)) = parameter.kind(db)
    else {
        return &[];
    };

    fixture_bindings_for_parameter_impl(db, parameter)
}

#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn fixture_bindings_for_parameter_impl<'db>(
    db: &'db dyn Db,
    parameter: Definition<'db>,
) -> Box<[FixtureBinding<'db>]> {
    resolve_fixture_bindings(db, parameter)
}

fn resolve_fixture_bindings<'db>(
    db: &'db dyn Db,
    parameter: Definition<'db>,
) -> Box<[FixtureBinding<'db>]> {
    let Some(request) = fixture_request_for_parameter(db, parameter) else {
        return Box::default();
    };

    // pytest creates the special `request` fixture on demand, so there is no decorated fixture
    // declaration to return as a `FixtureBinding`.
    // https://docs.pytest.org/en/stable/reference/reference.html#request
    if request.name == "request" {
        return Box::default();
    }

    // First, resolve bindings from the containing class scope, if any.
    let containing_scope = request.function_definition.scope(db);
    let class_scope = containing_scope
        .node(db)
        .as_class()
        .map(|_| containing_scope.file_scope_id(db));
    if let Some(class_scope) = class_scope {
        let file = parameter.program_file(db);
        let index = semantic_index(db, file);
        for class_ref in std::iter::successors(Some(class_scope), |scope| {
            non_type_parameter_parent(index, *scope)
        })
        .map_while(|scope| index.scope(scope).node().as_class())
        {
            let class_definition = index.expect_single_definition(db, class_ref);
            let Some(class) = original_class_type(db, class_definition) else {
                return Box::default();
            };
            let bindings = bindings_in_search_scope(db, &request, FixtureSearchScope::Class(class));
            if !bindings.is_empty() {
                return bindings;
            }
        }
    }

    // Second, resolve bindings from the module scope.
    let request_file = parameter.program_file(db);
    let bindings = bindings_in_search_scope(
        db,
        &request,
        FixtureSearchScope::Scope(global_scope(db, request_file)),
    );
    if !bindings.is_empty() {
        return bindings;
    }

    // Third, resolve bindings from the conftest hierarchy.
    let conftest_cutoff = db.project_root(request_file.file(db));
    for conftest in conftest_files(db, request_file, conftest_cutoff) {
        let bindings = bindings_in_search_scope(
            db,
            &request,
            FixtureSearchScope::Scope(global_scope(db, conftest)),
        );
        if !bindings.is_empty() {
            return bindings;
        }
    }

    // Fourth, search the legacy temporary-directory plugin. Pytest registers it during
    // configuration, after the default plugins and the plugins named by initial conftests, so it
    // takes precedence over both. Plugins registered later during collection, such as those named
    // by test modules, take precedence over it. As an approximation, we search it before all
    // plugins named through `pytest_plugins`.
    let program = request_file.program(db);
    if matches!(request.name.as_str(), "tmpdir" | "tmpdir_factory")
        && let Some(plugin) = pytest_legacy_tmpdir_plugin(db, program)
    {
        let bindings = bindings_in_search_scope(db, &request, FixtureSearchScope::Class(plugin));
        if !bindings.is_empty() {
            return bindings;
        }
    }

    // Fifth, search plugins registered through `pytest_plugins` in reverse registration order.
    // Their fixtures are visible to the whole session, so conftest fixtures take precedence.
    // https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/fixtures.py#L1776-L1792
    for plugin in pytest_registered_plugin_files(db, request_file)
        .iter()
        .rev()
    {
        let bindings = bindings_in_search_scope(
            db,
            &request,
            FixtureSearchScope::Scope(global_scope(db, *plugin)),
        );
        if !bindings.is_empty() {
            return bindings;
        }
    }

    // Finally, search installed core plugins in reverse registration order.
    if !BUILTIN_FIXTURE_NAMES.contains(&request.name.as_str()) {
        return Box::default();
    }

    let Some(plugins) = pytest_candidate_plugins(db, program).get(request.name.as_str()) else {
        return Box::default();
    };

    for &plugin in plugins {
        let scope = global_scope(db, plugin);
        if let [exposure] = fixture_exposures_for_name_in_scope(db, scope, request.name.clone())
            && request.matches(db, exposure)
        {
            return Box::new([FixtureBinding {
                declaration: exposure.declaration,
                exposures: Box::new([exposure.clone()]),
            }]);
        }
    }

    Box::default()
}

/// The fixture selected for a request and the exposures through which it was found.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct FixtureBinding<'db> {
    declaration: FixtureDeclaration<'db>,
    exposures: Box<[FixtureExposure<'db>]>,
}

impl<'db> FixtureBinding<'db> {
    /// Returns the decorated function that declares the fixture.
    pub fn fixture(&self, db: &'db dyn Db) -> Definition<'db> {
        self.declaration.definition(db)
    }

    /// Returns the equally viable exposures through which the request reaches the fixture.
    pub fn exposures(&self) -> &[FixtureExposure<'db>] {
        &self.exposures
    }
}

/// Returns the available pytest fixture exposures contributed by `definition`.
///
/// A decorated function contributes an exposure directly:
///
/// ```python
/// # fixtures.py
/// import pytest
///
/// @pytest.fixture
/// def resource(): ...
/// ```
///
/// Querying the definition of `resource` returns one exposure, schematically:
///
/// ```text
/// FixtureExposure {
///     name: "resource",
///     local_binding: Definition(fixtures.resource),
///     declaration: FixtureDeclaration(fixtures.resource),
///     source_binding: None,
/// }
/// ```
///
/// An import contributes the exposures reachable through that import:
///
/// ```python
/// # fixtures.py
/// import pytest
///
/// @pytest.fixture
/// def resource(): ...
///
/// # plugin.py
/// from fixtures import resource as helper
/// ```
///
/// Querying the import definition of `helper` returns:
///
/// ```text
/// FixtureExposure {
///     name: "helper",
///     local_binding: Definition(plugin.helper),
///     declaration: FixtureDeclaration(fixtures.resource),
///     source_binding: Some(Definition(fixtures.resource)),
/// }
/// ```
pub fn fixture_exposures_for_definition<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Vec<FixtureExposure<'db>> {
    let index = semantic_index(db, definition.program_file(db));
    let definition_scope = definition.file_scope(db);
    if !is_available_fixture_search_scope(db, index, definition_scope)
        || !is_available_definition(db, definition)
    {
        return Vec::new();
    }

    let Some(symbol) = definition.place(db).as_symbol() else {
        return Vec::new();
    };
    let name = place_table(db, definition.scope(db)).symbol(symbol).name();

    exposures_contributed_by_definition(db, definition, name)
}

/// Returns the plugins registered through `pytest_plugins` by `request_file` and its conftest
/// hierarchy, in registration order. The search excludes strict ancestors of the requesting file's
/// project root.
///
/// Plugins registered by unrelated conftests or test modules can also be visible at runtime,
/// depending on collection order, but we don't consider them.
pub fn pytest_registered_plugin_files<'db>(
    db: &'db dyn Db,
    request_file: ProgramFile<'db>,
) -> &'db [ProgramFile<'db>] {
    let conftest_cutoff = db.project_root(request_file.file(db));
    // A file without registrations of its own sees the same plugins as its nearest conftest.
    // Selecting that conftest before entering the tracked query lets the test modules that share a
    // conftest also share its cached registrations.
    let registration_file = if pytest_plugin_names(db, request_file).is_empty() {
        conftest_files(db, request_file, conftest_cutoff)
            .into_iter()
            .next()
    } else {
        Some(request_file)
    };

    registration_file.map_or_default(|file| {
        pytest_registered_plugin_files_from(db, file, conftest_cutoff.to_path_buf())
    })
}

/// Returns the plugins registered through `pytest_plugins` by `registration_file` and its conftest
/// hierarchy, in registration order.
///
/// Pytest imports conftests from the outermost directory inward and registers the plugins named by
/// each module depth-first, since a plugin can name further plugins.
#[allow(clippy::needless_pass_by_value, reason = "Salsa owns the query key")]
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn pytest_registered_plugin_files_from<'db>(
    db: &'db dyn Db,
    registration_file: ProgramFile<'db>,
    conftest_cutoff: SystemPathBuf,
) -> Box<[ProgramFile<'db>]> {
    let mut registry = PytestPluginRegistry::new(db, registration_file.program(db));
    registry.register_plugins_in_hierarchy(db, registration_file, &conftest_cutoff);
    registry.into_plugins()
}

/// Follows the plugin registrations that pytest performs for `pytest_plugins` variables.
struct PytestPluginRegistry<'db> {
    builtin_names: &'db [String],
    registered_files: FxHashSet<ProgramFile<'db>>,
    registered_names: FxHashSet<&'db str>,
    plugins: Vec<ProgramFile<'db>>,
}

impl<'db> PytestPluginRegistry<'db> {
    fn new(db: &'db dyn Db, program: Program<'db>) -> Self {
        Self {
            builtin_names: pytest_builtin_plugin_names(db, program),
            // Pytest registers its default plugins before importing any conftest.
            registered_files: pytest_global_plugin_files(db, program)
                .iter()
                .copied()
                .collect(),
            registered_names: FxHashSet::default(),
            plugins: Vec::new(),
        }
    }

    /// Registers the plugins named by `registration_file`'s conftests, from the outermost
    /// directory inward, followed by the plugins named by `registration_file` itself.
    fn register_plugins_in_hierarchy(
        &mut self,
        db: &'db dyn Db,
        registration_file: ProgramFile<'db>,
        conftest_cutoff: &SystemPath,
    ) {
        let mut modules = conftest_files(db, registration_file, conftest_cutoff);
        modules.reverse();
        // Pytest reads `registration_file`'s own registrations when it loads the file as a
        // conftest, test module, or plugin. As an approximation, we always read them.
        modules.push(registration_file);

        for module in modules {
            if self.registered_files.insert(module) {
                self.register_plugins(db, module);
            }
        }
    }

    /// Returns the registered plugins in registration order.
    fn into_plugins(self) -> Box<[ProgramFile<'db>]> {
        self.plugins.into_boxed_slice()
    }

    /// Registers the plugins named by `module`'s `pytest_plugins` variable, in order.
    fn register_plugins(&mut self, db: &'db dyn Db, module: ProgramFile<'db>) {
        for name in pytest_plugin_names(db, module) {
            self.register_plugin_by_name(db, module, name);
        }
    }

    /// Registers the plugin `name`, followed by the plugins that it names in turn.
    fn register_plugin_by_name(
        &mut self,
        db: &'db dyn Db,
        module: ProgramFile<'db>,
        name: &'db str,
    ) {
        // Pytest skips names that are already registered.
        // https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/config/__init__.py#L900-L903
        if self.registered_names.contains(name) {
            return;
        }

        // Pytest imports built-in plugins such as `pytester` from `_pytest`, even when a project
        // module has the same name.
        let module_name = if self.builtin_names.iter().any(|builtin| builtin == name) {
            ModuleName::new(&format!("_pytest.{name}"))
        } else {
            ModuleName::new(name)
        };
        let Some(module_name) = module_name else {
            return;
        };

        // Resolve the plugin like an import in the registering module. For conftests and test
        // modules, the fallback search of the importing file's ancestor directories approximates
        // the directories that pytest adds to `sys.path`.
        let Some(plugin) = resolve_real_module(db, module.as_importing_file(db), &module_name)
            .and_then(|plugin| plugin.file(db))
        else {
            return;
        };

        self.registered_names.insert(name);
        let plugin = ProgramFile::new(db, plugin, module.program(db));
        if self.registered_files.insert(plugin) {
            self.plugins.push(plugin);
            self.register_plugins(db, plugin);
        }
    }
}

/// Returns the plugin names in `file`'s `pytest_plugins` variable, which pytest accepts as a
/// sequence of module names or a comma-separated string.
///
/// A conditionally bound variable contributes the names from each reachable binding that may exist
/// at runtime. Bindings in branches that ty treats as unreachable, such as the `else` branch of
/// `if TYPE_CHECKING:`, are ignored.
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn pytest_plugin_names<'db>(db: &'db dyn Db, file: ProgramFile<'db>) -> Box<[String]> {
    let Some(resolution) = definitions_for_module_global(db, file, "pytest_plugins") else {
        return Box::default();
    };

    resolution
        .definitions()
        .iter()
        .filter(|definition| may_exist_at_runtime(db, **definition))
        .flat_map(|definition| pytest_plugin_names_from_definition(db, *definition))
        .collect()
}

/// Returns the statically known plugin names assigned by one binding of `pytest_plugins`.
fn pytest_plugin_names_from_definition<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Vec<String> {
    let value_type = infer_definition_types(db, definition).binding_type(definition);
    if let Some(names) = value_type.as_string_literal() {
        return names.value(db).split(',').map(str::to_owned).collect();
    }

    // A list display is inferred as `list[str]`, so read its elements from the assignment.
    if let Some(names) =
        static_string_sequence_for_definition(db, definition, InferredConditions::Ignore)
    {
        return names;
    }

    // An imported tuple has no local value, but its type preserves its literal elements.
    let environment = ProgramEnvironment::from_definition(definition);
    value_type
        .tuple_instance_spec(db, &environment)
        .and_then(|tuple| {
            tuple
                .as_fixed_length()?
                .all_elements()
                .iter()
                .map(|element| {
                    element
                        .as_string_literal()
                        .map(|string| string.value(db).to_owned())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Returns pytest's installed configuration module.
fn pytest_config_file<'db>(db: &'db dyn Db, program: Program<'db>) -> Option<ProgramFile<'db>> {
    let config_module = resolve_real_module_confident(
        db,
        program.resolver_environment(db),
        &KnownModule::PytestConfig.name(),
    )?;
    if !config_module.is_known(db, KnownModule::PytestConfig) {
        return None;
    }
    Some(program.program_file(db, config_module.file(db)?))
}

/// Returns the names of pytest's built-in plugins, including those not loaded by default.
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn pytest_builtin_plugin_names<'db>(db: &'db dyn Db, program: Program<'db>) -> Box<[String]> {
    let Some(config_file) = pytest_config_file(db, program) else {
        return Box::default();
    };
    let mut names = FxIndexSet::default();
    names.extend(
        pytest_default_plugin_names(db, config_file)
            .into_iter()
            .flatten(),
    );

    let module = parsed_module(db, config_file.python_file(db)).load(db);
    if let Some(definition) = end_of_scope_definition(db, config_file, "builtin_plugins")
        && let DefinitionKind::Assignment(assignment) = definition.kind(db)
        && let ast::Expr::Set(set) = assignment.value(&module)
    {
        for element in &set.elts {
            match element {
                ast::Expr::Starred(starred) => names.extend(
                    static_string_sequence_from_expression(
                        db,
                        definition,
                        &starred.value,
                        InferredConditions::Ignore,
                    )
                    .into_iter()
                    .flatten(),
                ),
                ast::Expr::StringLiteral(string) => {
                    names.insert(string.value.to_str().to_owned());
                }
                _ => {}
            }
        }
    }

    // Before pytest 9, optional plugins are added after creating the set.
    for statement in module.suite() {
        if let Some(call) = statement
            .as_expr_stmt()
            .and_then(|statement| statement.value.as_call_expr())
            && let Some(attribute) = call.func.as_attribute_expr()
            && attribute.attr.as_str() == "add"
            && attribute
                .value
                .as_name_expr()
                .is_some_and(|name| name.id == "builtin_plugins")
            && let [ast::Expr::StringLiteral(string)] = call.arguments.args.as_ref()
            && call.arguments.keywords.is_empty()
        {
            names.insert(string.value.to_str().to_owned());
        }
    }

    names.into_iter().collect()
}

/// Maps built-in fixture names mentioned in default plugins to those plugins in search order.
///
/// We assume default plugins bind fixtures under their public names. A match still
/// needs a declaration check.
#[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
fn pytest_candidate_plugins<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
) -> FxHashMap<&'static str, Box<[ProgramFile<'db>]>> {
    let matchers: Vec<_> = BUILTIN_FIXTURE_NAMES
        .iter()
        .map(|&name| (name, NameMatcher::new(name)))
        .collect();

    let mut candidates: FxHashMap<_, Vec<_>> = FxHashMap::default();
    for &plugin in pytest_global_plugin_files(db, program).iter().rev() {
        let source = read_source_text(db, plugin.file(db));

        for (name, matcher) in &matchers {
            if matcher.may_match(&source) {
                candidates.entry(*name).or_default().push(plugin);
            }
        }
    }

    candidates
        .into_iter()
        .map(|(name, plugins)| (name, plugins.into_boxed_slice()))
        .collect()
}

/// Returns the installed core pytest plugin files in registration order.
pub fn pytest_global_plugin_files<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
) -> &'db [ProgramFile<'db>] {
    pytest_config_file(db, program)
        .map_or_default(|file| pytest_global_plugin_files_from_config(db, file))
}

/// Reads the installed core pytest plugin files from the resolved configuration module.
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn pytest_global_plugin_files_from_config<'db>(
    db: &'db dyn Db,
    config_file: ProgramFile<'db>,
) -> Box<[ProgramFile<'db>]> {
    let Some(plugin_names) = pytest_default_plugin_names(db, config_file) else {
        return Box::default();
    };

    let Some(config_module) = file_to_module(db, config_file.resolver_file(db)) else {
        return Box::default();
    };

    let config_search_path = config_module.search_path(db);
    let resolver_environment = config_file.resolver_environment(db);
    let mut seen = FxHashSet::default();
    let mut plugins = Vec::new();

    for plugin_name in plugin_names {
        let qualified_name = if plugin_name.starts_with("_pytest.") {
            plugin_name
        } else {
            format!("_pytest.{plugin_name}")
        };
        if !seen.insert(qualified_name.clone()) {
            continue;
        }
        let Some(module_name) = ModuleName::new(&qualified_name) else {
            tracing::debug!(
                plugin_name = qualified_name,
                "Skipping invalid pytest core plugin name"
            );
            continue;
        };
        let Some(module) = resolve_real_module_confident(db, resolver_environment, &module_name)
        else {
            continue;
        };
        if module.search_path(db) != config_search_path {
            continue;
        }
        if let Some(file) = module.file(db) {
            plugins.push(ProgramFile::new(db, file, config_file.program(db)));
        }
    }

    plugins.into_boxed_slice()
}

/// Names of the [built-in fixtures] shipped by pytest.
///
/// We skip searching default plugins for names outside this list. Add new fixtures
/// here when pytest introduces them so lookup can find them.
///
/// [built-in fixtures]: https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/builtin.rst#L17-L280
const BUILTIN_FIXTURE_NAMES: &[&str] = &[
    "cache",
    "capfd",
    "capfdbinary",
    "caplog",
    "capsys",
    "capsysbinary",
    "capteesys",
    "doctest_namespace",
    "monkeypatch",
    "pytestconfig",
    "record_property",
    "record_testsuite_property",
    "record_xml_attribute",
    "recwarn",
    "subtests",
    "tmp_path",
    "tmp_path_factory",
    // Before pytest 7, these were module-level fixtures in a default plugin.
    "tmpdir",
    "tmpdir_factory",
];

/// Returns pytest's dynamically registered legacy temporary-directory plugin class.
#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn pytest_legacy_tmpdir_plugin<'db>(
    db: &'db dyn Db,
    program: Program<'db>,
) -> Option<ClassLiteral<'db>> {
    let mut legacypath_file = None;
    let mut has_tmpdir = false;

    for file in pytest_global_plugin_files(db, program) {
        let module = file_to_module(db, file.resolver_file(db))?;
        match module.name(db).as_str() {
            "_pytest.legacypath" => legacypath_file = Some(*file),
            "_pytest.tmpdir" => has_tmpdir = true,
            _ => {}
        }
    }

    // pytest registers this class during `pytest_configure` only when both plugins are active.
    // https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/legacypath.py#L439-L459
    if has_tmpdir && let Some(file) = legacypath_file {
        original_class_type(db, end_of_scope_definition(db, file, "LegacyTmpdirPlugin")?)
    } else {
        None
    }
}

/// An eligible fixture parameter and the context needed to resolve its request.
#[derive(Debug)]
struct FixtureRequest<'db> {
    function_definition: Definition<'db>,
    name: Name,
}

impl<'db> FixtureRequest<'db> {
    fn matches(&self, db: &'db dyn Db, exposure: &FixtureExposure<'db>) -> bool {
        // A fixture request must match the public name of the fixture,
        // and a fixture definition cannot fulfill a request for itself.
        self.name == exposure.name && self.function_definition != exposure.fixture(db)
    }
}

/// Function-level information shared by all possible fixture requests in a signature.
struct FixtureRequestContext<'db, 'ast> {
    function_definition: Definition<'db>,
    function_type: FunctionType<'db>,
    function: &'ast ast::StmtFunctionDef,
    module: &'ast ParsedModuleRef,
    index: &'db ty_python_core::SemanticIndex<'db>,
    class_scope: Option<FileScopeId>,
    is_fixture_dependency: bool,
    mock_patch_count: usize,
}

impl<'db, 'ast> FixtureRequestContext<'db, 'ast> {
    /// Constructs a new context representing a function that can receive fixtures
    /// through one or more parameters.
    fn new(
        db: &'db dyn Db,
        function_ref: &'db AstNodeRef<ast::StmtFunctionDef>,
        class_scope: Option<FileScopeId>,
        module: &'ast ParsedModuleRef,
        index: &'db ty_python_core::SemanticIndex<'db>,
    ) -> Option<Self> {
        let function_definition = index.expect_single_definition(db, function_ref);
        let function = function_ref.node(module);

        // Parameters on fixture declarations request their values from other fixtures:
        //
        // ```py
        // @pytest.fixture
        // def database(): ...
        //
        // @pytest.fixture
        // def service(database): ...  # `database` is a fixture request.
        // ```
        let is_fixture_dependency = !function.decorator_list.is_empty()
            && fixture_declaration(db, function_definition).is_some();

        // Pytest collects `unittest.TestCase` methods but does not inject fixtures into them.
        // https://docs.pytest.org/en/9.0.x/how-to/unittest.html#pytest-features-in-unittest-testcase-subclasses
        if !is_fixture_dependency
            && pytest_test_for_binding(db, function_definition)
                .is_none_or(|test| test.kind() != PytestTestKind::Pytest)
        {
            return None;
        }

        let function_type =
            infer_definition_types(db, function_definition).function_type(function_definition)?;

        Some(Self {
            function_definition,
            function_type,
            function,
            module,
            index,
            class_scope,
            is_fixture_dependency,
            mock_patch_count: mock_patch_count(db, function_definition, function),
        })
    }

    /// Classifies the nearest non-type-parameter parent of a fixture-request function.
    fn parent_scope(
        index: &ty_python_core::SemanticIndex<'db>,
        function_scope: FileScopeId,
    ) -> Option<FixtureRequestParentScope> {
        let parent_scope = non_type_parameter_parent(index, function_scope)?;
        match index.scope(parent_scope).kind() {
            ScopeKind::Module => Some(FixtureRequestParentScope::Module),
            ScopeKind::Class => Some(FixtureRequestParentScope::Class(parent_scope)),
            _ => None,
        }
    }

    /// Returns the fixture request represented by `definition`, if it is eligible for injection.
    fn fixture_request_for_parameter(
        &self,
        db: &'db dyn Db,
        definition: Definition<'db>,
    ) -> Option<FixtureRequest<'db>> {
        let signature_parameters = self
            .function_type
            .unmodified_signature_for_definition(db, self.function_definition)
            .unwrap_or_else(|| self.function_type.last_definition_signature(db))
            .parameters();

        let parameter = signature_parameters
            .iter()
            .find(|parameter| parameter.definition() == Some(definition))?;
        let parameter_name = parameter.keyword_name()?;

        // Match pytest's logic for only injecting fixtures for required
        // parameters and by keyword:
        // https://docs.pytest.org/en/9.0.x/how-to/fixtures.html#requesting-fixtures
        // https://github.com/pytest-dev/pytest/blob/9.0.1/src/_pytest/compat.py#L145-L153
        if parameter.has_default() {
            return None;
        }

        if self.function_type.has_implicit_receiver(db)
            && signature_parameters
                .get_positional(0)
                .is_some_and(|parameter| parameter.definition() == Some(definition))
        {
            return None;
        }

        if self.is_mock_patch_parameter(db, signature_parameters, definition) {
            return None;
        }

        if !self.is_fixture_dependency && self.directly_parametrized(db, parameter_name.as_str()) {
            return None;
        }

        Some(FixtureRequest {
            function_definition: self.function_definition,
            name: parameter_name.clone(),
        })
    }

    /// Returns whether `parameter` is supplied by `unittest.mock.patch`.
    fn is_mock_patch_parameter(
        &self,
        db: &'db dyn Db,
        parameters: &Parameters<'db>,
        parameter_definition: Definition<'db>,
    ) -> bool {
        if self.mock_patch_count == 0 {
            return false;
        }

        let is_source_keyword_parameter = |parameter: &SignatureParameter<'db>| {
            parameter.keyword_name().is_some()
                // ty applies PEP 484's legacy positional-only convention to leading `__name`
                // parameters, but Python and pytest still inspect them as positional-or-keyword.
                || (self.function.parameters.posonlyargs.is_empty()
                    && parameter.is_positional_only())
        };
        let skips_receiver = self.function_type.has_implicit_receiver(db)
            && parameters
                .get_positional(0)
                .is_some_and(is_source_keyword_parameter);

        parameters
            .iter()
            .filter(|parameter| is_source_keyword_parameter(parameter) && !parameter.has_default())
            .skip(usize::from(skips_receiver))
            .take(self.mock_patch_count)
            .any(|candidate| candidate.definition() == Some(parameter_definition))
    }

    /// Returns whether static parametrization on the function or an enclosing class prevents this
    /// fixture request.
    ///
    /// For now, we only recognize parametrization expressed as a decorator
    /// call, excluding `pytestmark` and `pytest_generate_tests`.
    fn directly_parametrized(&self, db: &'db dyn Db, parameter_name: &str) -> bool {
        if !self.function.decorator_list.is_empty() {
            let decorators = function_known_decorators(db, self.function_definition);
            if self.function.decorator_list.iter().any(|decorator| {
                mark_excludes_fixture(
                    db,
                    self.function_definition,
                    &decorator.expression,
                    parameter_name,
                    |expression| decorators.expression_type(expression),
                )
            }) {
                return true;
            }
        }

        std::iter::successors(self.class_scope, |class_scope| {
            let parent = non_type_parameter_parent(self.index, *class_scope)?;
            (self.index.scope(parent).kind() == ScopeKind::Class).then_some(parent)
        })
        .any(|class_scope| {
            let class_ref = self.index.scope(class_scope).node().expect_class();
            let definition = self.index.expect_single_definition(db, class_ref);
            class_ref
                .node(self.module)
                .decorator_list
                .iter()
                .any(|decorator| {
                    mark_excludes_fixture(
                        db,
                        definition,
                        &decorator.expression,
                        parameter_name,
                        |expression| Some(definition_expression_type(db, definition, expression)),
                    )
                })
        })
    }
}

enum FixtureRequestParentScope {
    Module,
    Class(FileScopeId),
}

impl FixtureRequestParentScope {
    fn class_scope(self) -> Option<FileScopeId> {
        match self {
            Self::Module => None,
            Self::Class(scope) => Some(scope),
        }
    }
}

/// Returns the fixture request represented by `definition`, if it is eligible for injection.
fn fixture_request_for_parameter<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<FixtureRequest<'db>> {
    let file = definition.program_file(db);
    let index = semantic_index(db, file);
    let function_scope = definition.scope(db).file_scope_id(db);
    let function_ref = index.scope(function_scope).node().as_function()?;
    let class_scope = FixtureRequestContext::parent_scope(index, function_scope)?.class_scope();
    let module = parsed_module(db, file.python_file(db)).load(db);
    let context = FixtureRequestContext::new(db, function_ref, class_scope, &module, index)?;

    context.fixture_request_for_parameter(db, definition)
}

/// Returns the number of parameters supplied by `unittest.mock.patch`.
fn mock_patch_count<'db>(
    db: &'db dyn Db,
    function_definition: Definition<'db>,
    function: &ast::StmtFunctionDef,
) -> usize {
    if function.decorator_list.is_empty() {
        return 0;
    }

    let decorators = function_known_decorators(db, function_definition);
    function
        .decorator_list
        .iter()
        .filter(|decorator| {
            let Some(call) = decorator.expression.as_call_expr() else {
                return false;
            };
            let new_position = if is_known_class_instance(
                db,
                function_definition,
                decorators.expression_type(&call.func),
                "_patcher",
                &[KnownModule::UnittestMock],
            ) {
                1
            } else if let Some(attribute) = call.func.as_attribute_expr()
                && attribute.attr.as_str() == "object"
                && is_known_class_instance(
                    db,
                    function_definition,
                    decorators.expression_type(&attribute.value),
                    "_patcher",
                    &[KnownModule::UnittestMock],
                )
            {
                2
            } else {
                return false;
            };

            call.arguments
                .find_argument_value("new", new_position)
                .is_none_or(|new| {
                    // Typeshed exposes `DEFAULT` as `Any`, so any dynamic value may enable
                    // positional injection.
                    matches!(decorators.expression_type(new), Some(Type::Dynamic(_)))
                })
        })
        .count()
}

/// A decorated fixture function.
///
/// We use this type as the key for [`fixture_value_type`] so that Salsa
/// reserves space for the result only on fixture declarations. Using
/// [`Definition`] would increase memory usage even in projects that
/// don't use pytest.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(super) struct FixtureDeclaration<'db> {
    /// The definition of the fixture function.
    #[returns(copy)]
    definition: Definition<'db>,
    /// How the fixture exposes a name.
    #[returns(ref)]
    name: FixtureName,
    /// Number of decorators applied before the fixture decorator.
    #[returns(copy)]
    inner_decorators: usize,
}

// Salsa accounts for the memory occupied by the declaration's fields separately.
impl get_size2::GetSize for FixtureDeclaration<'_> {}

/// A fixture made available through one Python binding.
///
/// For example, consider a fixture re-exported through two aliases:
///
/// ```python
/// # fixtures.py
/// import pytest
///
/// @pytest.fixture
/// def resource(): ...  # fixture
///
/// # reexports.py
/// from fixtures import resource as helper  # source_binding
///
/// # plugin.py
/// from reexports import helper as test_resource  # local_binding; name = "test_resource"
/// ```
///
/// The exposure contributed by `test_resource` points to `helper` as its immediate source and to
/// `resource` as the canonical fixture declaration.
#[derive(Debug, Clone, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub struct FixtureExposure<'db> {
    /// The name used to request this fixture (`"test_resource"` in the example above).
    name: Name,
    /// The local Python binding that exposes the fixture (`test_resource` in the example above).
    local_binding: Definition<'db>,
    /// The decorated function that declares the fixture (`resource` in the example above).
    declaration: FixtureDeclaration<'db>,
    /// The immediately preceding binding (`helper` in the example above), if any.
    ///
    /// This is `None` for a direct fixture declaration. For a stub backed by a runtime
    /// implementation, it is also `None` so the two definitions have separate reference families.
    source_binding: Option<Definition<'db>>,
}

impl<'db> FixtureExposure<'db> {
    /// Exposes a declaration under its explicit fixture name or local Python binding name.
    fn new(
        db: &'db dyn Db,
        symbol_name: &Name,
        local_binding: Definition<'db>,
        declaration: FixtureDeclaration<'db>,
        source_binding: Option<Definition<'db>>,
    ) -> Option<Self> {
        let name = match declaration.name(db) {
            FixtureName::Default => symbol_name.clone(),
            FixtureName::Explicit { name, .. } => name.clone(),
            FixtureName::Unknown => return None,
        };
        Some(Self {
            name,
            local_binding,
            declaration,
            source_binding,
        })
    }

    /// Returns the public name that pytest uses to request this exposure.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Returns the local Python binding through which this fixture is exposed.
    pub fn local_binding(&self) -> Definition<'db> {
        self.local_binding
    }

    /// Returns the decorated function that declares the fixture.
    pub fn fixture(&self, db: &'db dyn Db) -> Definition<'db> {
        self.declaration.definition(db)
    }

    /// Returns the binding from which this exposure was imported, if any.
    pub fn source_binding(&self) -> Option<Definition<'db>> {
        self.source_binding
    }

    /// Returns the binding or decorator from which this exposure gets its public name.
    pub fn name_source(&self, db: &'db dyn Db) -> FixtureNameSource<'db> {
        match self.declaration.name(db) {
            FixtureName::Explicit { range, .. } => {
                let fixture = self.fixture(db);
                FixtureNameSource::Explicit {
                    fixture,
                    declaration: range.map(|range| FileRange::new(fixture.file(db), range)),
                }
            }
            FixtureName::Default | FixtureName::Unknown => {
                FixtureNameSource::Binding(self.local_binding)
            }
        }
    }
}

/// The source from which a fixture obtains its public name.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum FixtureNameSource<'db> {
    /// The Python binding that supplies the fixture name.
    Binding(Definition<'db>),
    /// An explicit fixture name supplied by the decorated function.
    Explicit {
        /// The decorated function that declares the fixture.
        fixture: Definition<'db>,
        /// The fixture-name literal's file and content range when it is one string literal.
        declaration: Option<FileRange>,
    },
}

/// A possible fixture name and the exposures it contributes to a fixture search scope.
///
/// Bound names in class scopes are retained even without fixture exposures because they can
/// shadow fixtures inherited from another class in the searched class's MRO.
#[derive(Debug, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
struct FixtureNameCandidate<'db> {
    name: Name,
    exposures: Box<[FixtureExposure<'db>]>,
}

/// How a fixture decorator determines the fixture's public name.
#[derive(Clone, Debug, Eq, Hash, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) enum FixtureName {
    /// Uses the Python binding name at the exposure site.
    Default,
    /// Uses a statically known explicit name.
    Explicit {
        name: Name,
        range: Option<TextRange>,
    },
    /// Represents a public name that ty cannot determine statically, such as a
    /// dynamically-typed expression or a non-literal `str`.
    Unknown,
}

/// Returns whether `scope` and each enclosing class remain available from their parent scopes.
fn is_available_fixture_search_scope<'db>(
    db: &'db dyn Db,
    index: &ty_python_core::SemanticIndex<'db>,
    scope: FileScopeId,
) -> bool {
    match index.scope(scope).kind() {
        ScopeKind::Module => true,
        ScopeKind::Class => non_type_parameter_parent(index, scope).is_some_and(|parent| {
            if !is_available_fixture_search_scope(db, index, parent) {
                return false;
            }

            let class_ref = index.scope(scope).node().expect_class();
            let definition = index.expect_single_definition(db, class_ref);
            is_available_definition(db, definition)
        }),
        _ => false,
    }
}

/// A class hierarchy or scope searched when resolving a fixture request.
#[derive(Clone, Copy)]
enum FixtureSearchScope<'db> {
    /// Searches a class and its statically known ancestors.
    Class(ClassLiteral<'db>),
    /// Searches a single scope.
    Scope(ScopeId<'db>),
}

/// Returns the names that may participate in fixture lookup for one fixture search scope.
///
/// Separating this summary from request resolution lets Salsa reuse scope-specific fixture
/// discovery across parameters.
#[salsa::tracked(
    returns(deref),
    cycle_initial=|_, _, _, _| Box::default(),
    heap_size=ruff_memory_usage::heap_size
)]
fn fixture_name_candidates<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
) -> Box<[FixtureNameCandidate<'db>]> {
    let is_class_scope = scope.node(db).scope_kind() == ScopeKind::Class;
    let table = place_table(db, scope);
    let mut name_candidates = Vec::new();

    for (symbol_id, bindings) in use_def_map(db, scope).all_end_of_scope_symbol_bindings() {
        let symbol = table.symbol(symbol_id);
        let name = symbol.name();
        let resolution = DefinitionResolution::from_bindings(db, bindings);
        let exposures =
            fixture_exposures_from_symbol_definitions(db, name, resolution.definitions());

        // Reject names that neither expose a fixture nor bind a runtime class attribute that
        // can shadow an inherited fixture.
        if exposures.is_empty()
            && !(is_class_scope
                && symbol.is_bound()
                && class_attribute_exists_at_runtime(db, resolution.definitions()))
        {
            continue;
        }
        name_candidates.push(FixtureNameCandidate {
            name: name.clone(),
            exposures: exposures.into_boxed_slice(),
        });
    }

    name_candidates.into_boxed_slice()
}

/// Returns fixture exposures reachable from the resolved definitions for one symbol.
fn fixture_exposures_from_symbol_definitions<'db>(
    db: &'db dyn Db,
    name: &Name,
    definitions: &[Definition<'db>],
) -> Vec<FixtureExposure<'db>> {
    let mut exposures = FxIndexSet::default();

    for definition in definitions.iter().copied() {
        exposures.extend(exposures_contributed_by_definition(db, definition, name));
    }

    exposures.into_iter().collect()
}

/// Returns whether a class attribute has any reachable runtime binding.
fn class_attribute_exists_at_runtime<'db>(
    db: &'db dyn Db,
    definitions: &[Definition<'db>],
) -> bool {
    definitions
        .iter()
        .any(|definition| may_exist_at_runtime(db, *definition))
}

/// Resolves a request against the fixture exposures in `search_scope`.
fn bindings_in_search_scope<'db>(
    db: &'db dyn Db,
    request: &FixtureRequest<'db>,
    search_scope: FixtureSearchScope<'db>,
) -> Box<[FixtureBinding<'db>]> {
    let search_scopes = match search_scope {
        FixtureSearchScope::Class(class) => Either::Left(
            class
                .iter_mro(db)
                .filter_map(ClassBase::into_class)
                .filter(|ancestor| !ancestor.is_object(db))
                .filter_map(|ancestor| ancestor.static_class_literal(db))
                .map(|ancestor| ancestor.body_scope(db)),
        ),
        FixtureSearchScope::Scope(scope) => Either::Right(std::iter::once(scope)),
    };

    let mut seen_names = FxHashSet::default();
    let mut winning_name: Option<&Name> = None;
    let mut fixtures: FxIndexMap<FixtureDeclaration<'db>, Vec<FixtureExposure<'db>>> =
        FxIndexMap::default();

    for scope in search_scopes {
        for name_candidate in fixture_name_candidates(db, scope) {
            let symbol_name = &name_candidate.name;
            // A name supplied by an earlier scope shadows the same name here.
            if !seen_names.insert(symbol_name) {
                continue;
            }

            for exposure in &name_candidate.exposures {
                if !request.matches(db, exposure) {
                    continue;
                }

                // Semantic-index traversal is unordered. Pytest registers fixture attributes in
                // sorted `dir()` order and selects the last registration, so retain bindings for
                // the lexicographically last matching attribute. Thus, if `first_fixture` and
                // `second_fixture` both expose `resource`, `second_fixture` wins.
                //
                // `dir()` ordering: https://docs.python.org/3/library/functions.html#dir
                // Fixture discovery: https://github.com/pytest-dev/pytest/blob/9.0.1/src/_pytest/fixtures.py#L1852-L1880
                // Registration order: https://github.com/pytest-dev/pytest/blob/9.0.1/src/_pytest/fixtures.py#L1788-L1797
                // Fixture selection: https://github.com/pytest-dev/pytest/blob/9.0.1/src/_pytest/fixtures.py#L583-L599
                match winning_name.map(|winner| winner.cmp(symbol_name)) {
                    Some(Ordering::Greater) => continue,
                    Some(Ordering::Less) | None => {
                        winning_name = Some(symbol_name);
                        fixtures.clear();
                    }
                    Some(Ordering::Equal) => {}
                }
                let exposures = fixtures.entry(exposure.declaration).or_default();
                if !exposures.contains(exposure) {
                    exposures.push(exposure.clone());
                }
            }
        }
    }

    fixtures
        .into_iter()
        .map(|(declaration, exposures)| FixtureBinding {
            declaration,
            exposures: exposures.into_boxed_slice(),
        })
        .collect()
}

/// Returns applicable `conftest.py` files from nearest to outermost.
fn conftest_files<'db>(
    db: &'db dyn Db,
    request_file: ProgramFile<'db>,
    conftest_cutoff: &SystemPath,
) -> Vec<ProgramFile<'db>> {
    let Some(path) = request_file.file(db).path(db).as_system_path() else {
        return Vec::new();
    };

    let program = request_file.program(db);
    let Some(request_directory) = path.parent() else {
        return Vec::new();
    };

    let start_directory = if path.file_name() == Some("conftest.py") {
        // The caller already searched the request file as a module search scope.
        // Start in its parent when it is itself a conftest to avoid searching
        // the same search scope twice.
        request_directory.parent()
    } else {
        Some(request_directory)
    };
    let Some(start_directory) = start_directory else {
        return Vec::new();
    };

    start_directory
        .ancestors()
        // Pytest skips strict ancestors of the cutoff, but still loads conftests
        // next to tests in a separate directory tree.
        // https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/config/__init__.py#L669-L682
        .take_while(|&directory| {
            let is_strict_conftest_cutoff_ancestor =
                directory != conftest_cutoff && conftest_cutoff.starts_with(directory);
            !is_strict_conftest_cutoff_ancestor
        })
        .filter_map(|directory| system_path_to_file(db, directory.join("conftest.py")).ok())
        .map(|file| ProgramFile::new(db, file, program))
        .collect()
}

/// Returns a fixture declaration for a function with a recognized fixture decorator.
#[salsa::tracked(
    returns(copy),
    cycle_initial=|_, _, _, _| None,
    heap_size=ruff_memory_usage::heap_size
)]
pub(super) fn fixture_declaration<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<FixtureDeclaration<'db>> {
    let DefinitionKind::Function(function_ref) = definition.kind(db) else {
        return None;
    };

    // Use the indexed flag to avoid reparsing the file if its AST was cleared after checking.
    if !function_ref.has_decorators() {
        return None;
    }

    let inference = function_known_decorators(db, definition);
    let is_fixture_decorator = |ty: Type<'db>| {
        matches!(
            ty.as_function_literal()
                .and_then(|function| function.known(db)),
            Some(KnownFunction::PytestFixture | KnownFunction::PytestYieldFixture)
        )
    };

    // Reject declarations for which cached data from inference can rule out the required fixture
    // decorator. This allows us to avoid unnecessary reparsing when the previously checked AST has
    // been discarded.
    if !inference
        .expression_types()
        .any(|(_, ty)| is_fixture_decorator(ty))
    {
        return None;
    }

    let module = parsed_module(db, definition.python_file(db)).load(db);
    let function = function_ref.node(&module);
    let (first, rest) = function.decorator_list.split_first()?;
    let (fixture_decorator, inner) = if definition.scope(db).node(db).scope_kind()
        == ScopeKind::Class
        && matches!(
            inference.expression_type(&first.expression),
            Some(Type::ClassLiteral(class)) if class.is_known(db, KnownClass::Staticmethod)
        ) {
        // Pytest discovers fixtures on plugin classes through class attribute access. For
        // example:
        //
        // ```py
        // class LegacyTmpdirPlugin:
        //     @staticmethod
        //     @fixture
        //     def tmpdir(): ...
        // ```
        //
        // Accessing `LegacyTmpdirPlugin.tmpdir` invokes the `@staticmethod` descriptor and exposes
        // the fixture wrapper beneath it. Inspect the inner decorator to match that lookup.
        rest.split_first()?
    } else {
        (first, rest)
    };
    let (callee, arguments) = match &fixture_decorator.expression {
        ast::Expr::Call(call) => (call.func.as_ref(), Some(&call.arguments)),
        expression => (expression, None),
    };

    if !is_fixture_decorator(inference.expression_type(callee)?) {
        return None;
    }

    let name = arguments.map_or(FixtureName::Default, |arguments| {
        fixture_name_from_arguments(db, arguments, &|expression| {
            inference.expression_type(expression)
        })
    });
    Some(FixtureDeclaration::new(db, definition, name, inner.len()))
}

/// Returns fixture exposures contributed by a symbol definition.
fn exposures_contributed_by_definition<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    symbol_name: &Name,
) -> Vec<FixtureExposure<'db>> {
    if definition.file(db).is_stub(db)
        && let Some(source_file) =
            stub_file_to_real_module(db, definition.program_file(db).resolver_file(db))
                .and_then(|module| module.file(db))
    {
        let source_file = ProgramFile::new(db, source_file, definition.program(db));
        let source_exposures = if definition.scope(db).node(db).scope_kind() == ScopeKind::Class {
            fixture_exposures_from_stub_class_definition(db, definition, source_file)
        } else {
            fixture_exposures_for_name_in_scope(
                db,
                global_scope(db, source_file),
                symbol_name.clone(),
            )
            .to_vec()
        };

        // The stub is the binding visible to callers. Keep the runtime fixture as the canonical
        // declaration, but don't link the stub's exposure to the runtime binding, so their
        // references remain in separate families. This matches reference behavior for ordinary
        // Python symbols.
        return source_exposures
            .into_iter()
            .map(|exposure| FixtureExposure {
                local_binding: definition,
                source_binding: None,
                ..exposure
            })
            .collect();
    }

    let exposures = match definition.kind(db) {
        DefinitionKind::Function(_) => {
            let Some(declaration) = fixture_declaration(db, definition) else {
                return Vec::new();
            };
            let Some(exposure) =
                FixtureExposure::new(db, symbol_name, definition, declaration, None)
            else {
                return Vec::new();
            };
            vec![exposure]
        }
        DefinitionKind::ImportFrom(import) => {
            let parsed = parsed_module(db, definition.python_file(db)).load(db);
            fixture_exposures_from_import(
                db,
                definition,
                import.import(&parsed),
                import.alias(&parsed).name.id(),
                symbol_name,
            )
        }
        DefinitionKind::StarImport(import) => {
            let parsed = parsed_module(db, definition.python_file(db)).load(db);
            fixture_exposures_from_import(
                db,
                definition,
                import.import(&parsed),
                symbol_name,
                symbol_name,
            )
        }
        _ => return Vec::new(),
    };

    // Checking runtime availability can trigger type inference. Only pay that cost for
    // definitions that expose a fixture.
    if !exposures.is_empty() && !may_exist_at_runtime(db, definition) {
        return Vec::new();
    }

    exposures
}

/// Returns fixture exposures for a stub class member from its runtime source class.
///
/// For example, given these corresponding files:
///
/// ```python
/// # plugin.pyi
/// class Plugin:
///     def resource(self): ...
///
/// # plugin.py
/// class Plugin:
///     @pytest.fixture
///     def resource(self): ...
/// ```
///
/// The stub definition yields the lexical path `["Plugin", "resource"]`. This function finds the
/// `Plugin` scope in the source file, then resolves the visible `resource` definitions in that scope.
fn fixture_exposures_from_stub_class_definition<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    source_file: ProgramFile<'db>,
) -> Vec<FixtureExposure<'db>> {
    let Some(path) = lexical_name_path_for_definition(db, definition) else {
        return Vec::new();
    };
    let mut path = path;
    let Some(member_name) = path.pop() else {
        return Vec::new();
    };

    let mut exposures = FxIndexSet::default();
    for source_scope in source_scopes_for_lexical_path(db, source_file, path.into_boxed_slice()) {
        exposures.extend(
            fixture_exposures_for_name_in_scope(db, *source_scope, member_name.clone())
                .iter()
                .cloned(),
        );
    }

    exposures.into_iter().collect()
}

/// Returns scopes in `source_file` with the given lexical path.
#[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
fn source_scopes_for_lexical_path<'db>(
    db: &'db dyn Db,
    source_file: ProgramFile<'db>,
    path: Box<[Name]>,
) -> Box<[ScopeId<'db>]> {
    let index = semantic_index(db, source_file);
    let parsed = parsed_module(db, source_file.python_file(db)).load(db);
    let mut scopes = vec![global_scope(db, source_file)];
    let mut next_scopes = FxIndexSet::default();

    for name in path {
        for scope in scopes {
            next_scopes.extend(
                index
                    .child_scopes(scope.file_scope_id(db))
                    .filter(|(_, child_scope)| {
                        matches!(child_scope.kind(), ScopeKind::Class | ScopeKind::Function)
                    })
                    .map(|(child_scope_id, _)| child_scope_id.to_scope_id(db, source_file))
                    .filter(|child_scope| child_scope.name(db, &parsed) == name.as_str()),
            );
        }
        if next_scopes.is_empty() {
            return Box::default();
        }
        scopes = next_scopes.drain(..).collect();
    }

    scopes.into_boxed_slice()
}

/// Returns fixture exposures supplied by a name's end-of-scope bindings.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Salsa requires owned query keys, and lint expectations cannot observe diagnostics from the generated function"
)]
#[salsa::tracked(
    returns(deref),
    cycle_initial=|_, _, _, _, _| Box::default(),
    heap_size=ruff_memory_usage::heap_size
)]
fn fixture_exposures_for_name_in_scope<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    name: Name,
) -> Box<[FixtureExposure<'db>]> {
    let Some(symbol) = place_table(db, scope).symbol_id(name.as_str()) else {
        return Box::default();
    };

    let resolution = DefinitionResolution::from_bindings(
        db,
        use_def_map(db, scope).end_of_scope_symbol_bindings(symbol),
    );
    fixture_exposures_from_symbol_definitions(db, &name, resolution.definitions())
        .into_boxed_slice()
}

/// Follows an import to fixture exposures supplied by its target.
fn fixture_exposures_from_import<'db>(
    db: &'db dyn Db,
    importing_definition: Definition<'db>,
    import: &ast::StmtImportFrom,
    imported_name: &Name,
    local_name: &Name,
) -> Vec<FixtureExposure<'db>> {
    let program_file = importing_definition.program_file(db);
    let Some(imported_module) =
        resolve_module_for_import_from(db, program_file.as_importing_file(db), import)
    else {
        return Vec::new();
    };

    // The standard library doesn't provide pytest fixtures, so no need to look any further.
    if imported_module
        .search_path(db)
        .is_some_and(SearchPath::is_standard_library)
    {
        return Vec::new();
    }

    let Some(imported_file) = imported_module.file(db) else {
        return Vec::new();
    };
    let source_exposures = fixture_exposures_for_name_in_scope(
        db,
        global_scope(
            db,
            ProgramFile::new(db, imported_file, program_file.program(db)),
        ),
        imported_name.clone(),
    );

    source_exposures
        .iter()
        .filter_map(|source| {
            FixtureExposure::new(
                db,
                local_name,
                importing_definition,
                source.declaration,
                Some(source.local_binding),
            )
        })
        .collect()
}

/// Classifies the `name` argument to a fixture decorator.
fn fixture_name_from_arguments<'db>(
    db: &'db dyn Db,
    arguments: &ast::Arguments,
    expression_type: &impl Fn(&ast::Expr) -> Option<Type<'db>>,
) -> FixtureName {
    let Some(name_keyword) = arguments.find_keyword("name") else {
        return FixtureName::Default;
    };

    let Some(name_type) = expression_type(&name_keyword.value) else {
        return FixtureName::Unknown;
    };
    if name_type.is_none(db) {
        return FixtureName::Default;
    }
    let Some(name) = name_type.as_string_literal().map(|string| string.value(db)) else {
        return FixtureName::Unknown;
    };
    if name.is_empty() {
        return FixtureName::Default;
    }

    FixtureName::Explicit {
        name: Name::new(name),
        range: fixture_name_literal_range(&name_keyword.value, name),
    }
}

/// Returns the content range when `expression` spells `name` as one string literal.
fn fixture_name_literal_range(expression: &ast::Expr, name: &str) -> Option<TextRange> {
    expression
        .as_string_literal_expr()?
        .as_single_part_string()
        .filter(|literal| literal.as_str() == name)
        .map(ast::StringLiteral::content_range)
}

/// Returns a scope's lexical parent, skipping an intervening type-parameter scope.
fn non_type_parameter_parent(
    index: &ty_python_core::SemanticIndex<'_>,
    scope: FileScopeId,
) -> Option<FileScopeId> {
    let parent = index.parent_scope_id(scope)?;
    if index.scope(parent).kind() == ScopeKind::TypeParams {
        index.parent_scope_id(parent)
    } else {
        Some(parent)
    }
}

/// Returns whether a static mark supplies this parameter directly or cannot be interpreted.
fn mark_excludes_fixture<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    expression: &ast::Expr,
    parameter_name: &str,
    expression_type: impl Fn(&ast::Expr) -> Option<Type<'db>>,
) -> bool {
    let Some(call) = expression.as_call_expr() else {
        return false;
    };
    if !expression_type(&call.func)
        .is_some_and(|ty| ty.is_instance_of(db, KnownClass::PytestParametrizeMarkDecorator))
    {
        return false;
    }

    let Some(names) = call
        .arguments
        .find_argument_value("argnames", 0)
        .and_then(|argnames| {
            statically_known_parametrize_names(db, definition, argnames, &expression_type)
        })
    else {
        return true;
    };
    if !names.contains(&parameter_name) {
        return false;
    }

    is_indirect(
        db,
        definition,
        &call.arguments,
        parameter_name,
        &expression_type,
    ) != Some(true)
}

/// Returns whether a type is an instance of `class_name` from one of `modules`.
fn is_known_class_instance(
    db: &dyn Db,
    definition: Definition<'_>,
    ty: Option<Type<'_>>,
    class_name: &str,
    modules: &[KnownModule],
) -> bool {
    let Some(Type::NominalInstance(instance)) = ty else {
        return false;
    };
    let environment = ProgramEnvironment::from_file(definition.program_file(db));
    let Some(class) = instance
        .class(db, &environment)
        .class_literal(db)
        .as_static()
    else {
        return false;
    };

    class.name(db) == class_name
        && file_to_module(db, class.program_file(db).resolver_file(db))
            .and_then(|module| module.known(db))
            .is_some_and(|module| modules.contains(&module))
}

/// Returns how `parameter_name` is configured by the `indirect` argument.
///
/// `Some(true)` means the parameter is definitely indirect, `Some(false)` means it is definitely
/// direct, and `None` preserves uncertainty when the argument cannot be interpreted statically.
fn is_indirect<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    arguments: &ast::Arguments,
    parameter_name: &str,
    expression_type: &impl Fn(&ast::Expr) -> Option<Type<'db>>,
) -> Option<bool> {
    let Some(expression) = arguments.find_argument_value("indirect", 2) else {
        return Some(false);
    };
    let ty = expression_type(expression)?;
    if ty == Type::bool_literal(true) {
        return Some(true);
    }
    if ty == Type::bool_literal(false) {
        return Some(false);
    }
    statically_known_parametrize_names(db, definition, expression, expression_type)
        .map(|names| names.contains(&parameter_name))
}

/// Returns statically known pytest parametrization names from a string or fixed-length iterable.
fn statically_known_parametrize_names<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    expression: &ast::Expr,
    expression_type: &impl Fn(&ast::Expr) -> Option<Type<'db>>,
) -> Option<Vec<&'db str>> {
    let ty = expression_type(expression)?;
    if let Some(string) = ty.as_string_literal() {
        return Some(
            string
                .value(db)
                .split(|character: char| character == ',' || character.is_whitespace())
                .filter(|name| !name.is_empty())
                .collect(),
        );
    }

    let environment = ProgramEnvironment::from_file(definition.program_file(db));
    extract_fixed_length_iterable_element_types(db, &environment, expression, |element| {
        expression_type(element).unwrap_or_else(Type::unknown)
    })?
    .iter()
    .map(|element| element.as_string_literal().map(|string| string.value(db)))
    .collect()
}

/// Reads the installed pytest's default plugins in registration order.
fn pytest_default_plugin_names(db: &dyn Db, config_file: ProgramFile<'_>) -> Option<Vec<String>> {
    let definition = end_of_scope_definition(db, config_file, "default_plugins")?;
    // Pytest 6 and 7 unpack a list selected by `sys.version_info`. Only follow
    // inferred conditions here. In project code `TYPE_CHECKING` can differ at runtime.
    static_string_sequence_for_definition(db, definition, InferredConditions::Follow)
}

#[derive(Clone, Copy)]
enum InferredConditions {
    Follow,
    Ignore,
}

/// Returns the statically known string sequence assigned by `definition`.
fn static_string_sequence_for_definition(
    db: &dyn Db,
    definition: Definition<'_>,
    conditions: InferredConditions,
) -> Option<Vec<String>> {
    let module = parsed_module(db, definition.python_file(db)).load(db);
    let expression = match definition.kind(db) {
        DefinitionKind::Assignment(assignment) => Some(assignment.value(&module)),
        DefinitionKind::AnnotatedAssignment(assignment) => assignment.value(&module),
        _ => None,
    }?;
    static_string_sequence_from_expression(db, definition, expression, conditions)
}

fn static_string_sequence_from_expression<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
    expression: &ast::Expr,
    conditions: InferredConditions,
) -> Option<Vec<String>> {
    let environment = ProgramEnvironment::from_definition(definition);
    let expression_type = |expr: &ast::Expr| definition_expression_type(db, definition, expr);
    let string = |ty: Type<'db>| Some(ty.as_string_literal()?.value(db).to_owned());
    if let Some(elements) =
        extract_fixed_length_iterable_element_types(db, &environment, expression, expression_type)
    {
        return elements.iter().copied().map(string).collect();
    }

    // Unlike fixed tuples, lists lose their element types and length in concatenations
    // and conditional expressions. Recover the literals from the operands when possible.
    let sequence =
        |expr: &ast::Expr| static_string_sequence_from_expression(db, definition, expr, conditions);
    match expression {
        ast::Expr::BinOp(binary) if binary.op == ast::Operator::Add => {
            let mut names = sequence(&binary.left)?;
            names.extend(sequence(&binary.right)?);
            Some(names)
        }
        ast::Expr::If(conditional) if matches!(conditions, InferredConditions::Follow) => {
            if expression_type(&conditional.test).as_bool_literal()? {
                sequence(&conditional.body)
            } else {
                sequence(&conditional.orelse)
            }
        }
        ast::Expr::Tuple(tuple) if matches!(conditions, InferredConditions::Follow) => {
            let mut names = Vec::with_capacity(tuple.elts.len());
            for element in &tuple.elts {
                if let ast::Expr::Starred(starred) = element {
                    names.extend(sequence(&starred.value)?);
                } else {
                    names.push(string(expression_type(element))?);
                }
            }
            Some(names)
        }
        _ => None,
    }
}

/// Returns the sole definition bound to a module symbol at the end of its scope.
fn end_of_scope_definition<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    name: &str,
) -> Option<Definition<'db>> {
    let resolution = definitions_for_module_global(db, file, name)?;
    let [definition] = resolution.definitions() else {
        return None;
    };
    Some(*definition)
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;
    use itertools::Itertools;
    use ruff_db::diagnostic::render::{FullRenderer, Renderer};
    use ruff_db::diagnostic::{
        Annotation, Diagnostic, DiagnosticId, DisplayDiagnosticConfig, Severity, SubDiagnostic,
        SubDiagnosticSeverity,
    };
    use ruff_db::files::system_path_to_file;
    use ruff_db::parsed::parsed_module;
    use ruff_db::system::{DbWithWritableSystem, SystemPathBuf};
    use ruff_python_ast as ast;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_text_size::Ranged;
    use ty_python_core::definition::Definition;
    use ty_python_core::semantic_index;

    use super::{
        FixtureExposure, FixtureNameSource, end_of_scope_definition,
        fixture_bindings_for_parameter, fixture_exposures_for_definition,
        pytest_global_plugin_files, pytest_registered_plugin_files_from,
    };
    use crate::Db as _;
    use crate::db::tests::{TestDb, TestDbBuilder};
    use crate::types::{ProgramEnvironment, binding_type};

    #[test]
    fn resolves_same_file_fixture_declarations_and_dependencies() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest
from pytest import fixture as make_fixture, yield_fixture

@pytest.fixture
def database(): ...

@make_fixture()
@pytest.mark.parametrize("database", [1])
def service(database): ...

@yield_fixture()
def legacy_cache(): ...

def test_use(database, service, legacy_cache): ...

def wrapper(function): return lambda: function()

@wrapper
@pytest.fixture
def wrapped(): ...

def test_wrapped(wrapped): ...

@staticmethod
@pytest.fixture
def module_staticmethod(): ...

def test_module_staticmethod(module_staticmethod): ...
"#,
        );

        let service = test.function("service");
        let test_use = test.function("test_use");
        let test_wrapped = test.function("test_wrapped");

        assert_snapshot!(service.fixture_resolution("database"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:10:13
           |
        10 | def service(database): ...
           |             ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:5
          |
        6 | def database(): ...
          |     --------
        ");

        assert_snapshot!(test_use.fixture_resolution("database"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:15:14
           |
        15 | def test_use(database, service, legacy_cache): ...
           |              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:5
          |
        6 | def database(): ...
          |     --------
        ");

        assert_snapshot!(test_use.fixture_resolution("service"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:15:24
           |
        15 | def test_use(database, service, legacy_cache): ...
           |                        ^^^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:10:5
           |
        10 | def service(database): ...
           |     -------
        ");

        assert_snapshot!(test_use.fixture_resolution("legacy_cache"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:15:33
           |
        15 | def test_use(database, service, legacy_cache): ...
           |                                 ^^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:13:5
           |
        13 | def legacy_cache(): ...
           |     ------------
        ");

        assert_snapshot!(test_wrapped.fixture_resolution("wrapped"), @"No fixture resolved for parameter `wrapped`");
        assert_snapshot!(
            test.function("test_module_staticmethod")
                .fixture_resolution("module_staticmethod"),
            @"No fixture resolved for parameter `module_staticmethod`"
        );
    }

    #[test]
    fn resolves_pytest_asyncio_fixtures_and_dependencies() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/.venv/lib/python3.13/site-packages/pytest_asyncio/__init__.pyi",
                    "from .plugin import fixture as fixture",
                ),
                (
                    "/.venv/lib/python3.13/site-packages/pytest_asyncio/plugin.pyi",
                    "def fixture(*args, **kwargs): ...",
                ),
                (
                    "/src/test_example.py",
                    r#"
                    import pytest_asyncio
                    from pytest_asyncio import fixture as async_fixture

                    @pytest_asyncio.fixture
                    async def connection(): ...

                    @async_fixture(name="client")
                    async def make_client(connection): ...

                    async def test_request(client): ...
                    "#,
                ),
            ],
        );

        test.function("make_client").assert_fixture(
            "connection",
            "/src/test_example.py",
            "connection",
        );
        test.function("test_request").assert_fixture(
            "client",
            "/src/test_example.py",
            "make_client",
        );
    }

    #[test]
    fn honors_static_names_and_ignores_dynamic_names() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

def fixture_name() -> str: ...

@pytest.fixture(name="public_name")
def implementation(): ...

@pytest.fixture(name="public_" + "name")
def later_implementation(): ...

@pytest.fixture(name=fixture_name())
def dynamic_implementation(): ...

def test_use(public_name, implementation, dynamic): ...
"#,
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("public_name"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:15:14
           |
        15 | def test_use(public_name, implementation, dynamic): ...
           |              ^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:10:5
           |
        10 | def later_implementation(): ...
           |     --------------------
        ");

        assert_snapshot!(test_use.fixture_resolution("implementation"), @"No fixture resolved for parameter `implementation`");
        assert_snapshot!(test_use.fixture_resolution("dynamic"), @"No fixture resolved for parameter `dynamic`");
    }

    #[test]
    fn prefers_class_fixtures_and_skips_method_receivers() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def value(): ...

class TestExample:
    @pytest.fixture
    def value(self): ...

    @pytest.fixture
    def dependent(self, value): ...

    def test_use(self, value, dependent): ...
"#,
        );

        let test_use = test.function("TestExample.test_use");
        let dependent = test.function("TestExample.dependent");

        assert_snapshot!(test_use.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:14:24
           |
        14 |     def test_use(self, value, dependent): ...
           |                        ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:9:9
          |
        9 |     def value(self): ...
          |         -----
        ");

        assert_snapshot!(dependent.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:12:25
           |
        12 |     def dependent(self, value): ...
           |                         ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:9:9
          |
        9 |     def value(self): ...
          |         -----
        ");

        assert_snapshot!(test_use.fixture_resolution("self"), @"No fixture resolved for parameter `self`");
    }

    #[test]
    fn uses_module_fixture_for_same_name_class_override() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def value(): ...

class TestExample:
    @pytest.fixture
    def value(self, value): ...
"#,
        );

        let class_fixture = test.function("TestExample.value");

        assert_snapshot!(class_fixture.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:9:21
          |
        9 |     def value(self, value): ...
          |                     ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:5:5
          |
        5 | def value(): ...
          |     -----
        ");
    }

    #[test]
    fn uses_lexical_context_for_fixture_dependencies() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def dependency(): ...

@pytest.fixture
def consumer(dependency): ...

class TestExample:
    @pytest.fixture
    def dependency(self): ...

    def test_use(self, consumer): ...
"#,
        );

        let consumer = test.function("consumer");

        assert_snapshot!(consumer.fixture_resolution("dependency"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:8:14
          |
        8 | def consumer(dependency): ...
          |              ^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:5:5
          |
        5 | def dependency(): ...
          |     ----------
        ");
    }

    #[test]
    fn resolves_fixtures_in_test_class_bases() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

class Base:
    @pytest.fixture
    def inherited(self): ...

class TestExample(Base):
    def test_use(self, inherited): ...

class TestShadowed(Base):
    inherited = None
    def test_use(self, inherited): ...

class TestAnnotated(Base):
    inherited: object
    def test_use(self, inherited): ...
"#,
        );

        let test_use = test.function("TestExample.test_use");
        let shadowed = test.function("TestShadowed.test_use");
        let annotated = test.function("TestAnnotated.test_use");

        assert_snapshot!(test_use.fixture_resolution("inherited"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:9:24
          |
        9 |     def test_use(self, inherited): ...
          |                        ^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:9
          |
        6 |     def inherited(self): ...
          |         ---------
        ");

        assert_snapshot!(shadowed.fixture_resolution("inherited"), @"No fixture resolved for parameter `inherited`");

        assert_snapshot!(annotated.fixture_resolution("inherited"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:17:24
           |
        17 |     def test_use(self, inherited): ...
           |                        ^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:9
          |
        6 |     def inherited(self): ...
          |         ---------
        ");
    }

    #[test]
    fn follows_test_class_mro() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

class First:
    @pytest.fixture(name="resource")
    def first_fixture(self): ...

class Second:
    @pytest.fixture(name="resource")
    def second_fixture(self): ...

class TestExample(First, Second):
    def test_use(self, resource): ...
"#,
        );

        let test_use = test.function("TestExample.test_use");

        assert_snapshot!(test_use.fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:13:24
           |
        13 |     def test_use(self, resource): ...
           |                        ^^^^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:10:9
           |
        10 |     def second_fixture(self): ...
           |         --------------
        ");
    }

    #[test]
    fn classifies_only_supported_fixture_requests() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def value(): ...

def helper(value): ...

def test_defaults(positional_only, /, value=None, *args, **kwargs): ...

class Example:
    def test_method(value): ...
"#,
        );

        let helper = test.function("helper");
        let test_defaults = test.function("test_defaults");
        let example_method = test.function("Example.test_method");

        assert_snapshot!(helper.fixture_resolution("value"), @"No fixture resolved for parameter `value`");
        assert_snapshot!(test_defaults.fixture_resolution("positional_only"), @"No fixture resolved for parameter `positional_only`");
        assert_snapshot!(test_defaults.fixture_resolution("value"), @"No fixture resolved for parameter `value`");
        assert_snapshot!(test_defaults.fixture_resolution("args"), @"No fixture resolved for parameter `args`");
        assert_snapshot!(test_defaults.fixture_resolution("kwargs"), @"No fixture resolved for parameter `kwargs`");
        assert_snapshot!(example_method.fixture_resolution("value"), @"No fixture resolved for parameter `value`");
    }

    #[test]
    fn excludes_mock_patch_and_unittest_parameters() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import unittest
from unittest import mock

import pytest

@pytest.fixture
def patched(): ...

@pytest.fixture
def value(): ...

@mock.patch("module.target")
def test_patched(patched, value): ...

class TestUnit(unittest.TestCase):
    def test_method(self, value): ...

@mock.patch.multiple("module", value=mock.DEFAULT)
def test_patch_multiple(value): ...

@mock.patch("module.target")
def test_legacy_patch(__patched, value): ...

@mock.patch.object(object, "attribute")
def test_patch_object(patched, value): ...

@mock.patch("module.target", new=mock.DEFAULT)
def test_explicit_default(patched, value): ...
"#,
        );

        let patched = test.function("test_patched");
        let unittest_method = test.function("TestUnit.test_method");
        let patch_multiple = test.function("test_patch_multiple");
        let legacy_patch = test.function("test_legacy_patch");
        let patch_object = test.function("test_patch_object");
        let explicit_default = test.function("test_explicit_default");

        assert_snapshot!(patched.fixture_resolution("patched"), @"No fixture resolved for parameter `patched`");
        assert_snapshot!(patch_object.fixture_resolution("patched"), @"No fixture resolved for parameter `patched`");
        assert_snapshot!(explicit_default.fixture_resolution("patched"), @"No fixture resolved for parameter `patched`");

        assert_snapshot!(patched.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:14:27
           |
        14 | def test_patched(patched, value): ...
           |                           ^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:11:5
           |
        11 | def value(): ...
           |     -----
        ");

        assert_snapshot!(unittest_method.fixture_resolution("value"), @"No fixture resolved for parameter `value`");

        assert_snapshot!(patch_multiple.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:20:25
           |
        20 | def test_patch_multiple(value): ...
           |                         ^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:11:5
           |
        11 | def value(): ...
           |     -----
        ");

        assert_snapshot!(legacy_patch.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:23:34
           |
        23 | def test_legacy_patch(__patched, value): ...
           |                                  ^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:11:5
           |
        11 | def value(): ...
           |     -----
        ");
    }

    #[test]
    fn resolves_fixtures_for_nested_test_classes() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def value(): ...

class TestOuter:
    @pytest.fixture
    def outer(self): ...

    class TestInner:
        def test_method(self, value, outer): ...
"#,
        );

        let nested_method = test.function("TestOuter.TestInner.test_method");

        assert_snapshot!(nested_method.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:12:31
           |
        12 |         def test_method(self, value, outer): ...
           |                               ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:5:5
          |
        5 | def value(): ...
          |     -----
        ");

        assert_snapshot!(nested_method.fixture_resolution("outer"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:12:38
           |
        12 |         def test_method(self, value, outer): ...
           |                                      ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:9:9
          |
        9 |     def outer(self): ...
          |         -----
        ");
    }

    #[test]
    fn resolves_fixture_after_positional_only_method_receiver() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def value(): ...

class TestExample:
    def test_method(self, /, value): ...
"#,
        );

        let test_method = test.function("TestExample.test_method");

        assert_snapshot!(test_method.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:8:30
          |
        8 |     def test_method(self, /, value): ...
          |                              ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:5:5
          |
        5 | def value(): ...
          |     -----
        ");
    }

    #[test]
    fn excludes_direct_parameters_and_keeps_indirect_parameters() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest
from pytest import mark as aliased_mark

@pytest.fixture
def value(): ...

@pytest.fixture
def other(): ...

@pytest.mark.parametrize("value", [1])
def test_direct(value): ...

@pytest.mark.parametrize("value", [1], True)
def test_indirect(value): ...

@pytest.mark.parametrize("value, other", [(1, 2)], indirect=["value"])
def test_mixed(value, other): ...

@aliased_mark.parametrize("value", [1])
def test_aliased_direct(value): ...

@aliased_mark.parametrize("value", [1], indirect=True)
def test_aliased_indirect(value): ...

parametrize = pytest.mark.parametrize

@parametrize("value", [1])
def test_bare_aliased_direct(value): ...

@pytest.mark.parametrize("value", [1])
class TestParametrized:
    def test_value(self, value): ...

@pytest.mark.parametrize("value", [1])
class TestOuter:
    class TestInner:
        def test_value(self, value): ...
"#,
        );

        let test_direct = test.function("test_direct");
        let test_indirect = test.function("test_indirect");
        let test_mixed = test.function("test_mixed");
        let test_aliased_direct = test.function("test_aliased_direct");
        let test_aliased_indirect = test.function("test_aliased_indirect");
        let test_bare_aliased_direct = test.function("test_bare_aliased_direct");
        let test_class_parametrized = test.function("TestParametrized.test_value");
        let test_outer_class_parametrized = test.function("TestOuter.TestInner.test_value");

        assert_snapshot!(test_direct.fixture_resolution("value"), @"No fixture resolved for parameter `value`");

        assert_snapshot!(test_indirect.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:15:19
           |
        15 | def test_indirect(value): ...
           |                   ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:5
          |
        6 | def value(): ...
          |     -----
        ");

        assert_snapshot!(test_mixed.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:18:16
           |
        18 | def test_mixed(value, other): ...
           |                ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:5
          |
        6 | def value(): ...
          |     -----
        ");

        assert_snapshot!(test_mixed.fixture_resolution("other"), @"No fixture resolved for parameter `other`");
        assert_snapshot!(test_aliased_direct.fixture_resolution("value"), @"No fixture resolved for parameter `value`");

        assert_snapshot!(test_bare_aliased_direct.fixture_resolution("value"), @"No fixture resolved for parameter `value`");

        assert_snapshot!(test_aliased_indirect.fixture_resolution("value"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:24:27
           |
        24 | def test_aliased_indirect(value): ...
           |                           ^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:5
          |
        6 | def value(): ...
          |     -----
        ");

        assert_snapshot!(test_class_parametrized.fixture_resolution("value"), @"No fixture resolved for parameter `value`");
        assert_snapshot!(test_outer_class_parametrized.fixture_resolution("value"), @"No fixture resolved for parameter `value`");
    }

    #[test]
    fn requires_a_default_pytest_test_module_name() {
        let test = PytestTestCase::new(
            "/src/example.py",
            r#"
import pytest

@pytest.fixture
def value(): ...

def test_use(value): ...
"#,
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("value"), @"No fixture resolved for parameter `value`");
    }

    #[test]
    fn resolves_imported_fixture_exposures() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/fixtures.py",
                    r#"
import pytest

@pytest.fixture
def resource(): ...

@pytest.fixture(name="public_name")
def implementation(): ...
"#,
                ),
                (
                    "/src/reexports.py",
                    r#"
from fixtures import resource as middle
"#,
                ),
                (
                    "/src/star_fixtures.py",
                    r#"
import pytest

@pytest.fixture
def star_fixture(): ...
"#,
                ),
                // Import the same explicitly named fixture twice to verify that its exposures are
                // deduplicated.
                (
                    "/src/test_example.py",
                    r#"
from fixtures import implementation, implementation as second_exposure
from reexports import middle as chained
from star_fixtures import *

def test_use(
    chained,
    public_name,
    resource,
    star_fixture,
): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("chained"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:7:5
          |
        7 |     chained,
          |     ^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/fixtures.py:5:5
          |
        5 | def resource(): ...
          |     --------
        ");

        assert_snapshot!(test_use.fixture_resolution("public_name"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:8:5
          |
        8 |     public_name,
          |     ^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/fixtures.py:8:5
          |
        8 | def implementation(): ...
          |     --------------
        ");

        assert_snapshot!(test_use.fixture_resolution("star_fixture"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:10:5
           |
        10 |     star_fixture,
           |     ^^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/star_fixtures.py:5:5
          |
        5 | def star_fixture(): ...
          |     ------------
        ");

        assert_snapshot!(test_use.fixture_resolution("resource"), @"No fixture resolved for parameter `resource`");
    }

    #[test]
    fn resolves_fixture_alongside_cyclic_reexport() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/a.py",
                    r#"
import pytest

flag: bool
if flag:
    from b import resource
else:
    @pytest.fixture
    def resource(): ...
"#,
                ),
                (
                    "/src/b.py",
                    r#"
from a import resource
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from a import resource

def test_use(resource): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:4:14
          |
        4 | def test_use(resource): ...
          |              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/a.py:9:9
          |
        9 |     def resource(): ...
          |         --------
        ");
    }

    #[test]
    fn resolves_imported_fixture_declarations_from_source_when_available() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                // Use the same symbol and fixture name at module and class scope so
                // stub mapping must preserve the class path.
                (
                    "/src/fixtures.py",
                    r#"
import pytest

@pytest.fixture(name="public_name")
def implementation(): ...

class Base:
    @pytest.fixture(name="public_name")
    def implementation(self): ...
"#,
                ),
                // Expose `implementation` only through a synthetic lazy binding in the stub.
                // The binding must survive long enough for fixture discovery to inspect the source.
                (
                    "/src/fixtures.pyi",
                    r#"
def initialize() -> None:
    global implementation
    implementation = ...

class Base:
    def implementation(self): ...
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from fixtures import Base, implementation

def test_use(public_name): ...

class TestExample(Base):
    def test_inherited(self, public_name): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("public_name"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:4:14
          |
        4 | def test_use(public_name): ...
          |              ^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/fixtures.py:5:5
          |
        5 | def implementation(): ...
          |     --------------
        ");

        let test_inherited = test.function("TestExample.test_inherited");

        assert_snapshot!(test_inherited.fixture_resolution("public_name"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:7:30
          |
        7 |     def test_inherited(self, public_name): ...
          |                              ^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/fixtures.py:9:9
          |
        9 |     def implementation(self): ...
          |         --------------
        ");

        let fixture = test.function_definition("/src/fixtures.py", "implementation");
        let stub = test.global_definition("/src/fixtures.pyi", "implementation");
        assert_single_exposure(&test.db, "public_name", stub, fixture, None);
    }

    #[test]
    fn resolves_fixture_declarations_from_stub_only_classes() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/plugin.pyi",
                    r#"
import pytest

class Plugin:
    @pytest.fixture
    def resource(self): ...
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from plugin import Plugin

class TestExample(Plugin):
    def test_use(self, resource): ...
"#,
                ),
            ],
        );

        let test_use = test.function("TestExample.test_use");

        assert_snapshot!(test_use.fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:5:24
          |
        5 |     def test_use(self, resource): ...
          |                        ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/plugin.pyi:6:9
          |
        6 |     def resource(self): ...
          |         --------
        ");
    }

    #[test]
    fn resolves_fixture_reexports_through_stub_only_modules() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/origin.pyi",
                    r#"
import pytest

@pytest.fixture
def module_fixture(): ...

@pytest.fixture
def class_fixture(): ...

@pytest.fixture
def star_fixture(): ...
"#,
                ),
                (
                    "/src/plugin.pyi",
                    r#"
from origin import module_fixture as module_fixture
from origin import *

class Plugin:
    from origin import class_fixture as class_fixture
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from plugin import Plugin, module_fixture, star_fixture

def test_module(module_fixture, star_fixture): ...

class TestExample(Plugin):
    def test_use(self, class_fixture): ...
"#,
                ),
            ],
        );

        let test_module = test.function("test_module");
        let test_use = test.function("TestExample.test_use");

        assert_snapshot!(test_module.fixture_resolution("module_fixture"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:4:17
          |
        4 | def test_module(module_fixture, star_fixture): ...
          |                 ^^^^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/origin.pyi:5:5
          |
        5 | def module_fixture(): ...
          |     --------------
        ");
        assert_snapshot!(test_module.fixture_resolution("star_fixture"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:4:33
          |
        4 | def test_module(module_fixture, star_fixture): ...
          |                                 ^^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/origin.pyi:11:5
           |
        11 | def star_fixture(): ...
           |     ------------
        ");
        assert_snapshot!(test_use.fixture_resolution("class_fixture"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:7:24
          |
        7 |     def test_use(self, class_fixture): ...
          |                        ^^^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/origin.pyi:8:5
          |
        8 | def class_fixture(): ...
          |     -------------
        ");
    }

    #[test]
    fn ignores_overwritten_imported_fixtures() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/origin.py",
                    r#"
import pytest

@pytest.fixture
def resource(): ...
"#,
                ),
                (
                    "/src/provider.py",
                    r#"
from origin import resource

resource = object()
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from origin import resource as local_resource
from provider import resource

local_resource = object()

def test_use(local_resource, resource): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("local_resource"), @"No fixture resolved for parameter `local_resource`");
        assert_snapshot!(test_use.fixture_resolution("resource"), @"No fixture resolved for parameter `resource`");
    }

    #[test]
    fn preserves_conditional_imported_fixture_definitions() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/first.py",
                    r#"
import pytest

@pytest.fixture
def first(): ...
"#,
                ),
                (
                    "/src/second.py",
                    r#"
import pytest

@pytest.fixture
def second(): ...
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
flag: bool

if flag:
    from first import first as resource
else:
    from second import second as resource

def test_use(resource): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:9:14
          |
        9 | def test_use(resource): ...
          |              ^^^^^^^^ fixture requested here
        info: Found 2 fixtures
         --> src/first.py:5:5
          |
        5 | def first(): ...
          |     -----
          |
         ::: src/second.py:5:5
          |
        5 | def second(): ...
          |     ------
        ");
    }

    #[test]
    fn ignores_local_fixture_declarations_unavailable_at_runtime() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
from typing import TYPE_CHECKING
import pytest

if TYPE_CHECKING:
    @pytest.fixture
    def typing_only(): ...

class Base:
    @pytest.fixture
    def resource(self): ...

class TestDerived(Base):
    if TYPE_CHECKING:
        @pytest.fixture
        def resource(self): ...

    def test_inherited(self, resource): ...

def test_use(typing_only): ...
"#,
        );

        let test_inherited = test.function("TestDerived.test_inherited");
        let test_use = test.function("test_use");

        assert_snapshot!(test_inherited.fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:18:30
           |
        18 |     def test_inherited(self, resource): ...
           |                              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
          --> src/test_example.py:11:9
           |
        11 |     def resource(self): ...
           |         --------
        ");

        assert_snapshot!(test_use.fixture_resolution("typing_only"), @"No fixture resolved for parameter `typing_only`");
    }

    #[test]
    fn resolves_dependencies_for_fixture_declarations_unavailable_at_runtime() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
from typing import type_check_only
import pytest

@pytest.fixture
def dependency(): ...

@pytest.fixture
@type_check_only
def hidden(dependency): ...
"#,
        );

        let hidden = test.function("hidden");

        assert_snapshot!(hidden.fixture_resolution("dependency"), @"
        info[pytest-fixture]: Resolve fixture for parameter
          --> src/test_example.py:10:12
           |
        10 | def hidden(dependency): ...
           |            ^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:6:5
          |
        6 | def dependency(): ...
          |     ----------
        ");
    }

    #[test]
    fn ignores_imported_fixture_exposures_unavailable_at_runtime() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/fixtures.py",
                    r#"
import pytest

@pytest.fixture
def resource(): ...
"#,
                ),
                (
                    "/src/provider.py",
                    r#"
from typing import TYPE_CHECKING
import pytest

if TYPE_CHECKING:
    from fixtures import resource as typing_only_reexport

    @pytest.fixture
    def typing_only_declaration(): ...
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from typing import TYPE_CHECKING

from provider import *

if False:
    from fixtures import resource as unreachable

if TYPE_CHECKING:
    from fixtures import resource as typing_only

def test_use(unreachable, typing_only, typing_only_declaration, typing_only_reexport): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("unreachable"), @"No fixture resolved for parameter `unreachable`");
        assert_snapshot!(test_use.fixture_resolution("typing_only"), @"No fixture resolved for parameter `typing_only`");
        assert_snapshot!(test_use.fixture_resolution("typing_only_declaration"), @"No fixture resolved for parameter `typing_only_declaration`");
        assert_snapshot!(test_use.fixture_resolution("typing_only_reexport"), @"No fixture resolved for parameter `typing_only_reexport`");
    }

    #[test]
    fn resolves_conftest_fixtures_within_the_cutoff() {
        let test = PytestTestCase::with_files(
            "/src/tests/test_example.py",
            &[
                (
                    "/conftest.py",
                    r#"
import pytest

@pytest.fixture
def outside_root(): ...
"#,
                ),
                (
                    "/src/conftest.py",
                    r#"
import pytest

@pytest.fixture
def root_fixture(): ...

@pytest.fixture
def shadowed(): ...
"#,
                ),
                (
                    "/src/tests/conftest.py",
                    r#"
import pytest

@pytest.fixture
def shadowed(): ...
"#,
                ),
                (
                    "/src/sibling/conftest.py",
                    r#"
import pytest

@pytest.fixture
def sibling_fixture(): ...
"#,
                ),
                (
                    "/src/tests/test_example.py",
                    r#"
def test_use(
    root_fixture,
    shadowed,
    outside_root,
    sibling_fixture,
): ...
"#,
                ),
            ],
        );

        let test_use = test.function("test_use");

        assert_snapshot!(test_use.fixture_resolution("root_fixture"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/tests/test_example.py:3:5
          |
        3 |     root_fixture,
          |     ^^^^^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/conftest.py:5:5
          |
        5 | def root_fixture(): ...
          |     ------------
        ");

        assert_snapshot!(test_use.fixture_resolution("shadowed"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/tests/test_example.py:4:5
          |
        4 |     shadowed,
          |     ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/tests/conftest.py:5:5
          |
        5 | def shadowed(): ...
          |     --------
        ");

        assert_snapshot!(test_use.fixture_resolution("outside_root"), @"No fixture resolved for parameter `outside_root`");

        assert_snapshot!(test_use.fixture_resolution("sibling_fixture"), @"No fixture resolved for parameter `sibling_fixture`");
    }

    #[test]
    fn resolves_conftest_fixtures_outside_the_project_root() {
        let test = PytestTestCase::with_files_and_src_roots(
            "/shared/test_example.py",
            &[
                (
                    "/shared/conftest.py",
                    "
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    ",
                ),
                ("/shared/test_example.py", "def test_use(resource): ..."),
            ],
            vec![SystemPathBuf::from("/shared")],
        );

        test.function("test_use")
            .assert_fixture("resource", "/shared/conftest.py", "resource");
    }

    #[test]
    fn resolves_pytest_plugins_registered_above_the_import_root() {
        let test = PytestTestCase::with_files_and_src_roots(
            "/src/tests/test_example.py",
            &[
                ("/src/conftest.py", r#"pytest_plugins = ["resources"]"#),
                ("/src/tests/conftest.py", ""),
                (
                    "/src/tests/resources.py",
                    r#"
import pytest

@pytest.fixture
def resource(): ...
"#,
                ),
                ("/src/tests/test_example.py", "def test_use(resource): ..."),
            ],
            vec![SystemPathBuf::from("/src/tests")],
        );

        test.function("test_use")
            .assert_fixture("resource", "/src/tests/resources.py", "resource");

        // A narrower cutoff excludes the registration in /src/conftest.py even when the
        // nearest conftest stays the same.
        let db = &test.db;
        let conftest = system_path_to_file(db, "/src/tests/conftest.py").unwrap();
        let registration_file = db.program_file(conftest);
        assert!(
            pytest_registered_plugin_files_from(db, registration_file, "/src/tests".into())
                .is_empty()
        );
    }

    #[test]
    fn resolves_conftest_fixture_dependency_from_parent_conftest() {
        let test = PytestTestCase::with_files(
            "/src/project/conftest.py",
            &[
                (
                    "/src/conftest.py",
                    r#"
import pytest

@pytest.fixture
def resource(): ...
"#,
                ),
                (
                    "/src/project/conftest.py",
                    r#"
import pytest

@pytest.fixture
def consumer(resource): ...
"#,
                ),
            ],
        );

        let fixture = test.function("consumer");

        assert_snapshot!(fixture.fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/project/conftest.py:5:14
          |
        5 | def consumer(resource): ...
          |              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/conftest.py:5:5
          |
        5 | def resource(): ...
          |     --------
        ");
    }

    #[test]
    fn editing_fixture_decorators_updates_the_inferred_parameter_type() {
        let mut test = PytestTestCase::new("/src/test_example.py", "def test_use(resource): ...");

        for (name, decorator, expected) in [
            ("resource", "", "str"),
            ("resource", "@wrap", "bytes"),
            ("other", "@wrap", "Unknown"),
        ] {
            test.write_file(
                "/src/conftest.py",
                &format!(
                    r#"
                    from typing import Callable
                    import pytest

                    def wrap(fn: Callable[[], str]) -> Callable[[], bytes]: ...

                    @pytest.fixture(name="{name}")
                    {decorator}
                    def provide() -> str: ...
                    "#
                ),
            );
            assert_eq!(
                test.function("test_use").parameter_type("resource"),
                expected,
                "fixture name {name:?}, decorator {decorator:?}",
            );
        }
    }

    #[test]
    fn creating_conftest_updates_fixture_resolution() {
        let mut test = PytestTestCase::new(
            "/src/project/test_example.py",
            r#"
def test_use(resource): ...
"#,
        );

        assert_snapshot!(test.function("test_use").fixture_resolution("resource"), @"No fixture resolved for parameter `resource`");

        test.write_file(
            "/src/project/conftest.py",
            r#"
import pytest

@pytest.fixture
def resource(): ...
"#,
        );
        assert_snapshot!(test.function("test_use").fixture_resolution("resource"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/project/test_example.py:2:14
          |
        2 | def test_use(resource): ...
          |              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/project/conftest.py:5:5
          |
        5 | def resource(): ...
          |     --------
        ");
    }

    #[test]
    fn resolves_comma_separated_pytest_plugins_string() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins = "invalid-name,missing,custom_fixtures""#,
                ),
                (
                    "/src/custom_fixtures.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(resource): ..."),
            ],
        );

        test.function("test_use")
            .assert_fixture("resource", "/src/custom_fixtures.py", "resource");
    }

    #[test]
    fn resolves_pytest_plugins_imported_as_tuple() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                ("/src/conftest.py", "from registry import pytest_plugins"),
                (
                    "/src/registry.py",
                    r#"pytest_plugins = ("first", "second")"#,
                ),
                (
                    "/src/first.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                (
                    "/src/second.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(resource): ..."),
            ],
        );

        test.function("test_use")
            .assert_fixture("resource", "/src/second.py", "resource");
    }

    #[test]
    fn resolves_conditional_pytest_plugins() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"
                    def enabled() -> bool: ...

                    if enabled():
                        pytest_plugins = ["custom_fixtures"]
                    else:
                        pytest_plugins = []
                    "#,
                ),
                (
                    "/src/custom_fixtures.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(resource): ..."),
            ],
        );

        test.function("test_use")
            .assert_fixture("resource", "/src/custom_fixtures.py", "resource");
    }

    #[test]
    fn ignores_pytest_plugins_bound_only_when_type_checking() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"
                    from typing import TYPE_CHECKING

                    if TYPE_CHECKING:
                        pytest_plugins = ["custom_fixtures"]
                    "#,
                ),
                (
                    "/src/custom_fixtures.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                (
                    "/src/test_example.py",
                    r#"
                    from typing import TYPE_CHECKING

                    pytest_plugins = ["custom_fixtures"] if TYPE_CHECKING else []

                    def test_use(resource): ...
                    "#,
                ),
            ],
        );

        let test_use = test.function("test_use");
        let parameter = test_use.parameter_definition("resource");
        assert!(fixture_bindings_for_parameter(&test.db, parameter).is_empty());
    }

    #[test]
    fn resolves_pytest_plugins_from_registering_module_directories() {
        let test = PytestTestCase::with_files(
            "/src/tests/unit/test_example.py",
            &[
                // `tests` is not a package, so pytest adds it to `sys.path` when importing its
                // conftest.
                (
                    "/src/tests/conftest.py",
                    r#"pytest_plugins = ["fixtures.resources"]"#,
                ),
                (
                    "/src/tests/fixtures/resources.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                (
                    "/src/tests/unit/test_example.py",
                    "def test_use(resource): ...",
                ),
            ],
        );

        test.function("test_use").assert_fixture(
            "resource",
            "/src/tests/fixtures/resources.py",
            "resource",
        );
    }

    #[test]
    fn pytest_plugins_register_depth_first() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins = ["first", "second"]"#,
                ),
                (
                    "/src/first.py",
                    r#"
                    import pytest

                    pytest_plugins = ["nested"]

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                // `first` is already registered, so pytest skips it here.
                (
                    "/src/nested.py",
                    r#"
                    import pytest

                    pytest_plugins = ["first"]

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                (
                    "/src/second.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(resource): ..."),
            ],
        );

        // Pytest registers `nested` while registering `first`, so `second` is registered last and
        // its fixture takes precedence.
        test.function("test_use")
            .assert_fixture("resource", "/src/second.py", "resource");
    }

    #[test]
    fn pytest_plugins_register_each_name_once() {
        let test = PytestTestCase::with_files(
            "/src/tests/unit/test_example.py",
            &[
                ("/src/tests/conftest.py", r#"pytest_plugins = ["helper"]"#),
                (
                    "/src/tests/helper.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                (
                    "/src/tests/unit/helper.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                // The conftest already registered `helper`, so pytest skips this registration.
                (
                    "/src/tests/unit/test_example.py",
                    r#"
                    pytest_plugins = ["helper"]

                    def test_use(resource): ...
                    "#,
                ),
            ],
        );

        test.function("test_use")
            .assert_fixture("resource", "/src/tests/helper.py", "resource");
    }

    #[test]
    fn pytest_plugins_follow_conftest_and_test_module_registration_order() {
        let mut test = PytestTestCase::with_files(
            "/src/tests/test_example.py",
            &[
                ("/src/conftest.py", r#"pytest_plugins = ["first"]"#),
                ("/src/tests/conftest.py", r#"pytest_plugins = ["second"]"#),
                (
                    "/src/first.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                (
                    "/src/second.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/test_plugin.py", r#"pytest_plugins = ["unrelated"]"#),
                (
                    "/src/unrelated.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/tests/test_example.py", "def test_use(resource): ..."),
            ],
        );

        test.function("test_use")
            .assert_fixture("resource", "/src/second.py", "resource");

        test.write_file(
            "/src/tests/test_example.py",
            r#"
            pytest_plugins = ["unrelated"]

            def test_use(resource): ...
            "#,
        );
        test.function("test_use")
            .assert_fixture("resource", "/src/unrelated.py", "resource");
    }

    #[test]
    fn pytest_plugins_rank_below_local_fixtures_and_above_core_plugins() {
        let test = PytestTestCase::with_files(
            "/src/tests/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins = ["custom_fixtures"]"#,
                ),
                (
                    "/src/custom_fixtures.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def conftest_override(): ...

                    @pytest.fixture
                    def module_override(): ...

                    @pytest.fixture
                    def tmp_path(): ...
                    "#,
                ),
                (
                    "/src/tests/conftest.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def conftest_override(): ...
                    "#,
                ),
                (
                    "/src/tests/test_example.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def module_override(): ...

                    def test_use(conftest_override, module_override, tmp_path): ...
                    "#,
                ),
            ],
        );

        let test_use = test.function("test_use");
        test_use.assert_fixture(
            "conftest_override",
            "/src/tests/conftest.py",
            "conftest_override",
        );
        test_use.assert_fixture(
            "module_override",
            "/src/tests/test_example.py",
            "module_override",
        );
        // The installed tmpdir plugin also defines `tmp_path`.
        test_use.assert_fixture("tmp_path", "/src/custom_fixtures.py", "tmp_path");
    }

    #[test]
    fn legacy_tmpdir_plugin_takes_precedence_over_conftest_pytest_plugins() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins = ["custom_fixtures"]"#,
                ),
                (
                    "/src/custom_fixtures.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def tmpdir(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(tmpdir): ..."),
            ],
        );

        test.function("test_use").assert_fixture(
            "tmpdir",
            "/.venv/lib/python3.13/site-packages/_pytest/legacypath.py",
            "LegacyTmpdirPlugin.tmpdir",
        );
    }

    #[test]
    fn resolves_builtin_pytest_plugin_names_before_project_modules() {
        let test = PytestTestCase::with_config(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins = ["pytester", "custom_fixtures", "baseplugin"]"#,
                ),
                (
                    "/.venv/lib/python3.13/site-packages/_pytest/pytester.py",
                    r#"
                    import pytest

                    pytest_plugins = ["pytester_assertions"]

                    @pytest.fixture
                    def pytester(): ...
                    "#,
                ),
                (
                    "/.venv/lib/python3.13/site-packages/_pytest/pytester_assertions.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def assertions(): ...
                    "#,
                ),
                (
                    "/src/pytester.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def pytester(): ...
                    "#,
                ),
                (
                    "/src/baseplugin.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def core_value(): ...
                    "#,
                ),
                (
                    "/src/custom_fixtures.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def core_value(): ...
                    "#,
                ),
                (
                    "/src/test_example.py",
                    "def test_use(pytester, assertions, core_value): ...",
                ),
            ],
            r#"
            default_plugins = ("baseplugin",)
            builtin_plugins = {*default_plugins, "pytester", "pytester_assertions"}
            "#,
        );

        let test_use = test.function("test_use");
        test_use.assert_fixture(
            "pytester",
            "/.venv/lib/python3.13/site-packages/_pytest/pytester.py",
            "pytester",
        );
        test_use.assert_fixture(
            "assertions",
            "/.venv/lib/python3.13/site-packages/_pytest/pytester_assertions.py",
            "assertions",
        );
        // `baseplugin` names the default plugin that pytest already registered, so the project
        // module with the same name is not registered.
        test_use.assert_fixture("core_value", "/src/custom_fixtures.py", "core_value");
    }

    #[test]
    fn resolves_builtin_pytest_plugin_names_added_before_pytest_9() {
        let test = PytestTestCase::with_config(
            "/src/test_example.py",
            &[
                ("/src/conftest.py", r#"pytest_plugins = ["pytester"]"#),
                (
                    "/.venv/lib/python3.13/site-packages/_pytest/pytester.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def pytester(): ...
                    "#,
                ),
                (
                    "/src/pytester.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def pytester(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(pytester): ..."),
            ],
            r#"
            default_plugins = ("baseplugin",)
            builtin_plugins = set(default_plugins)
            builtin_plugins.add("pytester")
            "#,
        );

        test.function("test_use").assert_fixture(
            "pytester",
            "/.venv/lib/python3.13/site-packages/_pytest/pytester.py",
            "pytester",
        );
    }

    #[test]
    fn resolves_plugin_fixture_dependencies_through_registering_conftest() {
        let test = PytestTestCase::with_files(
            "/src/plugins/consumer.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins = ["plugins.consumer", "plugins.provider"]"#,
                ),
                (
                    "/src/plugins/consumer.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def consumer(resource): ...
                    "#,
                ),
                (
                    "/src/plugins/provider.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
            ],
        );

        test.function("consumer").assert_fixture(
            "resource",
            "/src/plugins/provider.py",
            "resource",
        );
    }

    #[test]
    fn creating_pytest_plugin_and_updating_registration_updates_resolution() {
        let mut test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/conftest.py",
                    r#"pytest_plugins: list[str] = ["custom_fixtures"]"#,
                ),
                ("/src/test_example.py", "def test_use(resource): ..."),
            ],
        );
        assert_snapshot!(test.function("test_use").fixture_resolution("resource"), @"No fixture resolved for parameter `resource`");

        test.write_file(
            "/src/custom_fixtures.py",
            r#"
            import pytest

            @pytest.fixture
            def resource(): ...
            "#,
        );
        test.function("test_use")
            .assert_fixture("resource", "/src/custom_fixtures.py", "resource");

        test.write_file("/src/conftest.py", "pytest_plugins = []");
        assert_snapshot!(test.function("test_use").fixture_resolution("resource"), @"No fixture resolved for parameter `resource`");
    }

    #[test]
    fn updating_nested_pytest_plugin_registration_updates_resolution() {
        let mut test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                ("/src/conftest.py", r#"pytest_plugins = ["first"]"#),
                (
                    "/src/first/__init__.py",
                    r#"pytest_plugins = ["first.second"]"#,
                ),
                (
                    "/src/first/second.py",
                    r#"
                    import pytest

                    @pytest.fixture
                    def resource(): ...
                    "#,
                ),
                ("/src/test_example.py", "def test_use(resource): ..."),
            ],
        );
        test.function("test_use")
            .assert_fixture("resource", "/src/first/second.py", "resource");

        test.write_file("/src/first/__init__.py", "pytest_plugins = []");
        assert_snapshot!(test.function("test_use").fixture_resolution("resource"), @"No fixture resolved for parameter `resource`");
    }

    #[test]
    fn discovers_installed_core_plugins() {
        let test =
            PytestTestCase::new("/src/test_example.py", "def test_use(tmpdir, request): ...");

        assert_eq!(
            test.global_plugin_files(),
            [
                "/.venv/lib/python3.13/site-packages/_pytest/baseplugin.py",
                "/.venv/lib/python3.13/site-packages/_pytest/legacypath.py",
                "/.venv/lib/python3.13/site-packages/_pytest/tmpdir.py",
            ]
        );

        let test_use = test.function("test_use");
        assert_snapshot!(test_use.fixture_resolution("tmpdir"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:1:14
          |
        1 | def test_use(tmpdir, request): ...
          |              ^^^^^^ fixture requested here
        info: Found 1 fixture
         --> .venv/lib/python3.13/site-packages/_pytest/legacypath.py:7:9
          |
        7 |     def tmpdir(): ...
          |         ------
        ");
        // Pytest creates `request` on demand, so there is no fixture declaration to resolve.
        assert_snapshot!(test_use.fixture_resolution("request"), @"No fixture resolved for parameter `request`");
    }

    #[test]
    fn resolves_known_core_fixtures_in_reverse_registration_order() {
        let mut test = PytestTestCase::with_config(
            "/src/test_example.py",
            &[(
                "/src/test_example.py",
                "def test_use(tmp_path, core_value): ...",
            )],
            "default_plugins = ('tmpdir', 'baseplugin')",
        );
        let test_use = test.function("test_use");
        test_use.assert_fixture(
            "tmp_path",
            "/.venv/lib/python3.13/site-packages/_pytest/tmpdir.py",
            "tmp_path",
        );
        // `baseplugin` defines `core_value`, but it isn't a known built-in fixture name.
        assert_snapshot!(test_use.fixture_resolution("core_value"), @"No fixture resolved for parameter `core_value`");

        let plugin = "/.venv/lib/python3.13/site-packages/_pytest/baseplugin.py";
        test.write_file(
            plugin,
            "from _pytest.fixtures import fixture\n@fixture\ndef tmp_path(): ...",
        );
        test.function("test_use")
            .assert_fixture("tmp_path", plugin, "tmp_path");
    }

    #[test]
    fn resolves_multiple_builtin_fixtures_from_one_plugin() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            "def test_use(tmp_path, tmp_path_factory): ...",
        );
        let plugin = "/.venv/lib/python3.13/site-packages/_pytest/tmpdir.py";
        let test_use = test.function("test_use");

        test_use.assert_fixture("tmp_path", plugin, "tmp_path");
        test_use.assert_fixture("tmp_path_factory", plugin, "tmp_path_factory");
    }

    #[test]
    fn resolves_tmpdir_fixtures_before_pytest_7() {
        let plugin = "/.venv/lib/python3.13/site-packages/_pytest/tmpdir.py";
        let test = PytestTestCase::with_config(
            "/src/test_example.py",
            &[
                (
                    "/src/test_example.py",
                    "def test_use(tmpdir, tmpdir_factory): ...",
                ),
                (
                    plugin,
                    r#"
                    import pytest

                    @pytest.fixture
                    def tmpdir(): ...

                    @pytest.fixture
                    def tmpdir_factory(): ...
                    "#,
                ),
            ],
            r#"
            import sys

            essential_plugins = ("baseplugin",)
            default_plugins = essential_plugins + (
                *(["tmpdir"] if sys.version_info >= (3, 8) else []),
            )
            "#,
        );

        let test_use = test.function("test_use");
        for name in ["tmpdir", "tmpdir_factory"] {
            test_use.assert_fixture(name, plugin, name);
        }
    }

    #[test]
    fn updating_core_plugin_registry_updates_fixture_resolution() {
        let mut test = PytestTestCase::new("/src/test_example.py", "def test_use(tmp_path): ...");
        let config = "/.venv/lib/python3.13/site-packages/_pytest/config/__init__.py";

        assert_snapshot!(test.function("test_use").fixture_resolution("tmp_path"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:1:14
          |
        1 | def test_use(tmp_path): ...
          |              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> .venv/lib/python3.13/site-packages/_pytest/tmpdir.py:5:5
          |
        5 | def tmp_path(): ...
          |     --------
        ");

        test.write_file(config, "default_plugins = ()");
        assert_snapshot!(test.function("test_use").fixture_resolution("tmp_path"), @"No fixture resolved for parameter `tmp_path`");
    }

    #[test]
    fn project_fixtures_shadow_installed_core_plugins() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def tmp_path(): ...

def test_use(tmp_path): ...
"#,
        );
        assert_snapshot!(test.function("test_use").fixture_resolution("tmp_path"), @"
        info[pytest-fixture]: Resolve fixture for parameter
         --> src/test_example.py:7:14
          |
        7 | def test_use(tmp_path): ...
          |              ^^^^^^^^ fixture requested here
        info: Found 1 fixture
         --> src/test_example.py:5:5
          |
        5 | def tmp_path(): ...
          |     --------
        ");
    }

    #[test]
    fn declines_dynamic_core_plugin_registries() {
        let test = PytestTestCase::with_config(
            "/src/test_example.py",
            &[("/src/test_example.py", "def test_use(tmp_path): ...")],
            r#"
def plugins() -> tuple[str, ...]:
    return ("tmpdir",)

default_plugins = plugins()
"#,
        );

        assert_snapshot!(test.function("test_use").fixture_resolution("tmp_path"), @"No fixture resolved for parameter `tmp_path`");
    }

    #[test]
    fn skips_invalid_core_plugin_names() {
        let test = PytestTestCase::with_config(
            "/src/test_example.py",
            &[(
                "/src/test_example.py",
                r#"
"#,
            )],
            r#"
default_plugins = ("not-valid", "baseplugin")
"#,
        );

        assert_eq!(
            test.global_plugin_files(),
            ["/.venv/lib/python3.13/site-packages/_pytest/baseplugin.py"]
        );
    }

    #[test]
    fn preserves_fixture_exposure_provenance_across_imports() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/fixtures.py",
                    r#"
import pytest

@pytest.fixture
def resource(): ...
"#,
                ),
                (
                    "/src/reexports.py",
                    r#"
from fixtures import resource as helper
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from reexports import helper

def test_use(helper): ...
"#,
                ),
            ],
        );

        let fixture = test.function_definition("/src/fixtures.py", "resource");
        let alias = test.global_definition("/src/reexports.py", "helper");
        let imported_alias = test.global_definition("/src/test_example.py", "helper");

        let fixture_exposure = assert_single_exposure(&test.db, "resource", fixture, fixture, None);
        assert_eq!(
            fixture_exposure.name_source(&test.db),
            FixtureNameSource::Binding(fixture)
        );

        assert_single_exposure(&test.db, "helper", alias, fixture, Some(fixture));

        let imported_exposure =
            assert_single_exposure(&test.db, "helper", imported_alias, fixture, Some(alias));

        let test_use = test.function("test_use");
        let request = test_use.parameter_definition("helper");
        let bindings = fixture_bindings_for_parameter(&test.db, request);
        let [binding] = bindings else {
            panic!("fixture request should have one binding");
        };
        assert_eq!(binding.fixture(&test.db), fixture);
        assert_eq!(binding.exposures(), [imported_exposure]);
    }

    #[test]
    fn preserves_explicit_fixture_name_declarations() {
        let test = PytestTestCase::with_files(
            "/src/test_example.py",
            &[
                (
                    "/src/fixtures.py",
                    r#"
import pytest

@pytest.fixture(name="resource")
def implementation(): ...
"#,
                ),
                (
                    "/src/test_example.py",
                    r#"
from fixtures import implementation as helper

def test_use(resource): ...
"#,
                ),
            ],
        );

        let fixture = test.function_definition("/src/fixtures.py", "implementation");
        let alias = test.global_definition("/src/test_example.py", "helper");
        let alias_exposure =
            assert_single_exposure(&test.db, "resource", alias, fixture, Some(fixture));

        let FixtureNameSource::Explicit {
            fixture: declaring_fixture,
            declaration: Some(declaration),
        } = alias_exposure.name_source(&test.db)
        else {
            panic!("literal fixture name should retain its declaration range");
        };
        assert_eq!(declaring_fixture, fixture);
        let source = ruff_db::source::source_text(&test.db, declaration.file());
        assert_eq!(&source[declaration.range()], "resource");

        let test_use = test.function("test_use");
        let request = test_use.parameter_definition("resource");
        let bindings = fixture_bindings_for_parameter(&test.db, request);
        let [binding] = bindings else {
            panic!("explicit fixture request should have one binding");
        };
        assert_eq!(binding.exposures(), [alias_exposure]);
    }

    #[test]
    fn excludes_unavailable_definitions_from_fixture_exposures() {
        let test = PytestTestCase::new(
            "/src/test_example.py",
            r#"
import pytest

@pytest.fixture
def resource(): ...

resource = None
"#,
        );
        let fixture = test.function_definition("/src/test_example.py", "resource");

        assert!(fixture_exposures_for_definition(&test.db, fixture).is_empty());
    }

    struct PytestTestCase {
        db: TestDb,
        path: &'static str,
    }

    impl PytestTestCase {
        fn new(path: &'static str, source: &'static str) -> Self {
            Self {
                db: pytest_db(path, source),
                path,
            }
        }

        fn with_files(path: &'static str, files: &[(&'static str, &'static str)]) -> Self {
            Self {
                db: pytest_db_with_files(files),
                path,
            }
        }

        fn with_files_and_src_roots(
            path: &'static str,
            files: &[(&'static str, &'static str)],
            src_roots: Vec<SystemPathBuf>,
        ) -> Self {
            Self {
                db: pytest_db_with_files_and_src_roots(files, src_roots),
                path,
            }
        }

        fn with_config(
            path: &'static str,
            files: &[(&'static str, &'static str)],
            config: &'static str,
        ) -> Self {
            Self {
                db: pytest_db_with_config(files, config),
                path,
            }
        }

        fn write_file(&mut self, path: &'static str, source: &str) {
            self.db
                .write_file(path, dedent(source))
                .expect("valid pytest test file update");
        }

        /// Returns the function `name` in the test case's main file.
        fn function<'test>(&'test self, name: &str) -> PytestTestFunction<'test> {
            PytestTestFunction {
                test: self,
                name: name.to_owned(),
            }
        }

        fn global_plugin_files(&self) -> Vec<String> {
            let file = system_path_to_file(&self.db, self.path).expect("test file exists");
            let file = self.db.program_file(file);
            pytest_global_plugin_files(&self.db, file.program(&self.db))
                .iter()
                .map(|file| {
                    file.file(&self.db)
                        .path(&self.db)
                        .to_string()
                        .replace('\\', "/")
                })
                .collect()
        }

        fn function_definition<'db>(&'db self, path: &str, name: &str) -> Definition<'db> {
            let file = system_path_to_file(&self.db, path).expect("test file exists");
            let file = self.db.program_file(file);
            let module = parsed_module(&self.db, file.python_file(&self.db)).load(&self.db);
            let function = find_function(module.suite(), name).expect("function exists");
            semantic_index(&self.db, file).expect_single_definition(&self.db, function)
        }

        fn global_definition<'db>(&'db self, path: &str, name: &str) -> Definition<'db> {
            let file = system_path_to_file(&self.db, path).expect("test file exists");
            let file = self.db.program_file(file);
            end_of_scope_definition(&self.db, file, name).expect("global definition exists")
        }
    }

    struct PytestTestFunction<'test> {
        test: &'test PytestTestCase,
        name: String,
    }

    impl PytestTestFunction<'_> {
        #[track_caller]
        fn assert_fixture(&self, parameter_name: &str, path: &str, name: &str) {
            let parameter = self.parameter_definition(parameter_name);
            let fixtures = fixture_bindings_for_parameter(&self.test.db, parameter);
            assert_eq!(
                fixtures
                    .iter()
                    .map(|binding| binding.fixture(&self.test.db))
                    .collect::<Vec<_>>(),
                [self.test.function_definition(path, name)],
            );
        }

        fn fixture_resolution(&self, parameter_name: &str) -> String {
            let db = &self.test.db;
            let parameter = self.parameter_definition(parameter_name);
            let fixtures = fixture_bindings_for_parameter(db, parameter);
            if fixtures.is_empty() {
                return format!("No fixture resolved for parameter `{parameter_name}`");
            }

            let parameter_module = parsed_module(db, parameter.python_file(db)).load(db);
            let mut diagnostic = Diagnostic::new(
                DiagnosticId::lint("pytest-fixture"),
                Severity::Info,
                "Resolve fixture for parameter",
            );
            diagnostic.annotate(
                Annotation::primary(parameter.focus_range(db, &parameter_module).into())
                    .message("fixture requested here"),
            );

            let mut resolved = SubDiagnostic::new(
                SubDiagnosticSeverity::Info,
                format_args!(
                    "Found {} fixture{}",
                    fixtures.len(),
                    if fixtures.len() == 1 { "" } else { "s" }
                ),
            );
            for binding in fixtures {
                let fixture = binding.fixture(db);
                let module = parsed_module(db, fixture.python_file(db)).load(db);
                resolved.annotate(Annotation::secondary(
                    fixture.focus_range(db, &module).into(),
                ));
            }
            diagnostic.sub(resolved);

            FullRenderer::new(db, &DisplayDiagnosticConfig::new("ty").context(0))
                .display(&[diagnostic])
                .to_string()
                .replace('\\', "/")
        }

        fn parameter_type(&self, name: &str) -> String {
            let db = &self.test.db;
            let parameter = self.parameter_definition(name);
            let env = ProgramEnvironment::from_definition(parameter);
            binding_type(db, parameter).display(db, &env).to_string()
        }

        fn parameter_definition<'db>(&'db self, parameter_name: &str) -> Definition<'db> {
            let db = &self.test.db;
            let file = system_path_to_file(db, self.test.path).expect("test file exists");
            let file = db.program_file(file);
            let module = parsed_module(db, file.python_file(db)).load(db);
            let function = find_function(module.suite(), &self.name).expect("test function exists");
            let index = semantic_index(db, file);
            let parameter = function
                .parameters
                .iter()
                .find(|candidate| candidate.name().as_str() == parameter_name)
                .expect("test parameter exists");
            index.expect_single_definition(db, parameter)
        }
    }

    #[track_caller]
    fn assert_single_exposure<'db>(
        db: &'db TestDb,
        name: &str,
        local_binding: Definition<'db>,
        fixture: Definition<'db>,
        source_binding: Option<Definition<'db>>,
    ) -> FixtureExposure<'db> {
        let exposure = fixture_exposures_for_definition(db, local_binding)
            .into_iter()
            .exactly_one()
            .expect("expected exactly one fixture exposure");
        assert_eq!(exposure.name(), name);
        assert_eq!(exposure.local_binding(), local_binding);
        assert_eq!(exposure.fixture(db), fixture);
        assert_eq!(exposure.source_binding(), source_binding);
        exposure
    }

    fn find_function<'ast>(
        statements: &'ast [ast::Stmt],
        selector: &str,
    ) -> Option<&'ast ast::StmtFunctionDef> {
        if let Some((class_name, nested)) = selector.split_once('.') {
            return statements.iter().find_map(|statement| {
                let class = statement.as_class_def_stmt()?;
                (class.name.as_str() == class_name)
                    .then(|| find_function(&class.body, nested))
                    .flatten()
            });
        }

        statements.iter().find_map(|statement| {
            statement
                .as_function_def_stmt()
                .filter(|function| function.name.as_str() == selector)
        })
    }

    fn pytest_db(path: &'static str, source: &'static str) -> TestDb {
        pytest_db_with_files(&[(path, source)])
    }

    fn pytest_db_with_files(files: &[(&'static str, &'static str)]) -> TestDb {
        pytest_db_with_files_and_src_roots(files, vec![SystemPathBuf::from("/src")])
    }

    fn pytest_db_with_files_and_src_roots(
        files: &[(&'static str, &'static str)],
        src_roots: Vec<SystemPathBuf>,
    ) -> TestDb {
        pytest_db_with_config_and_src_roots(
            files,
            src_roots,
            r#"
essential_plugins = ("baseplugin",)
default_plugins = (
    *essential_plugins,
    "legacypath",
    "tmpdir",
    "_pytest.tmpdir",
)
"#,
        )
    }

    fn pytest_db_with_config(
        files: &[(&'static str, &'static str)],
        config: &'static str,
    ) -> TestDb {
        pytest_db_with_config_and_src_roots(files, vec![SystemPathBuf::from("/src")], config)
    }

    fn pytest_db_with_config_and_src_roots(
        files: &[(&'static str, &'static str)],
        src_roots: Vec<SystemPathBuf>,
        config: &'static str,
    ) -> TestDb {
        let config = dedent(config);
        let sources: Vec<_> = files
            .iter()
            .map(|(path, source)| (*path, dedent(source)))
            .collect();
        let mut builder = TestDbBuilder::new()
            .with_src_roots(src_roots)
            .with_third_party_packages()
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/__init__.py",
                r#"
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/__init__.pyi",
                r#"
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/config/__init__.py",
                &config,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/mark/__init__.pyi",
                "",
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/mark/structures.pyi",
                r#"
class MarkDecorator:
    def __call__(self, *args: object, **kwargs: object) -> object: ...

class _ParametrizeMarkDecorator(MarkDecorator): ...

class MarkGenerator:
    parametrize: _ParametrizeMarkDecorator
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/fixtures.pyi",
                r#"
from typing import Any, Callable

def fixture(
    function: Callable[..., Any] | None = ...,
    *,
    name: str | None = ...,
) -> Any: ...

def yield_fixture(
    function: Callable[..., Any] | None = ...,
    *,
    name: str | None = ...,
) -> Any: ...
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/pytest/__init__.pyi",
                r#"
from _pytest.fixtures import fixture as fixture, yield_fixture as yield_fixture
from _pytest.mark.structures import MarkGenerator

mark: MarkGenerator
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/baseplugin.py",
                r#"
from _pytest.fixtures import fixture

@fixture
def core_value(): ...
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/legacypath.py",
                r#"
from _pytest.fixtures import fixture

class LegacyTmpdirPlugin:
    @staticmethod
    @fixture
    def tmpdir(): ...
"#,
            )
            .with_file(
                "/.venv/lib/python3.13/site-packages/_pytest/tmpdir.py",
                r#"
from _pytest.fixtures import fixture

@fixture
def tmp_path(): ...

@fixture
def tmp_path_factory(): ...
"#,
            );
        for (path, source) in &sources {
            builder = builder.with_file(*path, source);
        }
        builder.build().expect("valid pytest test database")
    }
}
