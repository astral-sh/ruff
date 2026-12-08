use crate::docstring::Docstring;
pub use crate::goto_declaration::goto_declaration;
pub use crate::goto_definition::goto_definition;
pub use crate::goto_type_definition::goto_type_definition;
use ty_python_semantic::Db;

use std::borrow::Cow;

use crate::NavigationTarget;
use crate::stub_mapping::StubMapper;
use ruff_db::parsed::ParsedModuleRef;
use ruff_python_ast::find_node::{CoveringNode, covering_node};
use ruff_python_ast::token::{Token, TokenAt, TokenKind, Tokens};
use ruff_python_ast::{self as ast, AnyNodeRef, ExprRef};
use ruff_text_size::{Ranged, TextRange, TextSize};

use ty_python_core::ProgramFile;
use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_semantic::types::Type;
use ty_python_semantic::types::ide_support::{
    call_signature_details, call_type_simplified_by_overloads, constructor_signature,
    definitions_and_overloads_for_function, definitions_for_keyword_argument, overload_definitions,
    selected_overload_definitions, typed_dict_key_definition,
};
use ty_python_semantic::{Db as SemanticDb, ResolvedDefinition};
use ty_python_semantic::{
    HasDefinition, HasType, ImportAliasResolution, ProgramEnvironment, SemanticModel,
    TypeQualifiers, definitions_for_imported_symbol, definitions_for_name,
    fixture_bindings_for_parameter,
};

#[derive(Clone, Debug)]
pub(crate) enum GotoTarget<'a> {
    Expression(ast::ExprRef<'a>),
    FunctionDef(&'a ast::StmtFunctionDef),
    ClassDef(&'a ast::StmtClassDef),
    Parameter(&'a ast::Parameter),

    /// Go to on the operator of a binary operation.
    ///
    /// ```py
    /// a + b
    ///   ^
    /// ```
    BinOp {
        expression: &'a ast::ExprBinOp,
        operator_range: TextRange,
    },

    /// Go to where the operator of a unary operation is defined.
    ///
    /// ```py
    /// -a
    /// ^
    /// ```
    UnaryOp {
        expression: &'a ast::ExprUnaryOp,
        operator_range: TextRange,
    },

    /// Multi-part module names
    /// Handles both `import foo.bar` and `from foo.bar import baz` cases
    /// ```py
    /// import foo.bar
    ///        ^^^
    /// from foo.bar import baz
    ///          ^^^
    /// ```
    ImportModuleComponent {
        module_name: String,
        level: u32,
        component_index: usize,
        component_range: TextRange,
    },

    /// Import alias in standard import statement
    /// ```py
    /// import foo.bar as baz
    ///                   ^^^
    /// ```
    ImportModuleAlias {
        alias: &'a ast::Alias,
        asname: &'a ast::Identifier,
    },

    /// In an import statement, the named under which the symbol is exported
    /// in the imported file.
    ///
    /// ```py
    /// from foo import bar as baz
    ///                 ^^^
    /// ```
    ImportExportedName {
        alias: &'a ast::Alias,
        import_from: &'a ast::StmtImportFrom,
    },

    /// Import alias in from import statement
    /// ```py
    /// from foo import bar as baz
    ///                        ^^^
    /// ```
    ImportSymbolAlias {
        alias: &'a ast::Alias,
        asname: &'a ast::Identifier,
    },

    /// Go to on the exception handler variable
    /// ```py
    /// try: ...
    /// except Exception as e: ...
    ///                     ^
    /// ```
    ExceptVariable(&'a ast::ExceptHandlerExceptHandler),

    /// Go to on a keyword argument
    /// ```py
    /// test(a = 1)
    ///      ^
    /// ```
    KeywordArgument {
        keyword: &'a ast::Keyword,
        call_expression: &'a ast::ExprCall,
    },

    /// Go to on the rest parameter of a pattern match
    ///
    /// ```py
    /// match x:
    ///     case {"a": a, "b": b, **rest}: ...
    ///                             ^^^^
    /// ```
    PatternMatchRest(&'a ast::PatternMatchMapping),

    /// Go to on a keyword argument of a class pattern
    ///
    /// ```py
    /// match Point3D(0, 0, 0):
    ///     case Point3D(x=0, y=0, z=0): ...
    ///                  ^    ^    ^
    /// ```
    PatternKeywordArgument(&'a ast::PatternKeyword),

    /// Go to on a pattern star argument
    ///
    /// ```py
    /// match array:
    ///     case [*args]: ...
    ///            ^^^^
    PatternMatchStarName(&'a ast::PatternMatchStar),

    /// Go to on the name of a pattern match as pattern
    ///
    /// ```py
    /// match x:
    ///     case [x] as y: ...
    ///                 ^
    PatternMatchAsName(&'a ast::PatternMatchAs),

    /// Go to on the name of a type variable
    ///
    /// ```py
    /// type Alias[T: int = bool] = list[T]
    ///            ^
    /// ```
    TypeParamTypeVarName(&'a ast::TypeParamTypeVar),

    /// Go to on the name of a type param spec
    ///
    /// ```py
    /// type Alias[**P = [int, str]] = Callable[P, int]
    ///              ^
    /// ```
    TypeParamParamSpecName(&'a ast::TypeParamParamSpec),

    /// Go to on the name of a type var tuple
    ///
    /// ```py
    /// type Alias[*Ts = ()] = tuple[*Ts]
    ///             ^^
    /// ```
    TypeParamTypeVarTupleName(&'a ast::TypeParamTypeVarTuple),

    NonLocal {
        identifier: &'a ast::Identifier,
    },
    Globals {
        identifier: &'a ast::Identifier,
    },
    /// Go to on the invocation of a callable
    ///
    /// ```py
    /// x = mymodule.MyClass(1, 2)
    ///              ^^^^^^^
    /// ```
    ///
    /// This is equivalent to `GotoTarget::Expression(callable)` but enriched
    /// with information about the actual callable implementation.
    ///
    /// That is, if you click on `MyClass` in `MyClass()` it is *both* a
    /// reference to the class and to the initializer of the class. Therefore
    /// it would be ideal for goto-* and docstrings to be some intelligent
    /// merging of both the class and the initializer.
    Call {
        /// The callable that can actually be selected by a cursor
        callable: ast::ExprRef<'a>,
        /// The call of the callable
        call: &'a ast::ExprCall,
        /// Whether the cursor is positioned on the parenthesis.
        ///
        /// This is useful for tweaking the behavior of goto-def.
        /// e.g., When on the name of a class, we jump to its
        /// class definition. When on the paren, we jump to its
        /// constructor (if present).
        on_parenthesis: bool,
    },

    /// Go to on a sub-expression of a string annotation's sub-AST
    ///
    /// ```py
    /// x: "int | None"
    ///           ^^^^
    /// ```
    ///
    /// This is equivalent to `GotoTarget::Expression` but the expression
    /// isn't actually in the AST.
    StringAnnotationSubexpr {
        /// The string literal that is a string annotation.
        string_expr: &'a ast::ExprStringLiteral,
        /// The range to query in the sub-AST for the sub-expression.
        subrange: TextRange,
        /// "How many levels of sub-ASTs are you on?"
        /// "idk maybe 1 or 2?"
        /// "You are like ch-- actually that's the hardcoded limit we don't allow more"
        levels: usize,
        /// If the expression is a Name of some kind this is the name (just a cached result).
        name: Option<String>,
    },

    /// Go to on a string-literal subscript key (e.g. `person["name"]`).
    SubscriptStringLiteralKey {
        subscript: &'a ast::ExprSubscript,
        literal_key: &'a str,
    },
}

/// The resolved definitions for a `GotoTarget`
#[derive(Debug)]
pub(crate) struct Definitions<'db>(Vec<ResolvedDefinition<'db>>);

impl<'db> Definitions<'db> {
    pub(crate) fn new(mut resolved: Vec<ResolvedDefinition<'db>>) -> Self {
        for index in (1..resolved.len()).rev() {
            if resolved[..index].contains(&resolved[index]) {
                resolved.remove(index);
            }
        }

        Self(resolved)
    }

    pub(crate) fn from_ty(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
    ) -> Option<Self> {
        let ty_def = ty.definition(db, env)?;
        let resolved = match ty_def {
            ty_python_semantic::types::TypeDefinition::Module(module) => {
                ResolvedDefinition::Module(ProgramFile::new(db, module.file(db)?, env.program(db)))
            }
            ty_python_semantic::types::TypeDefinition::StaticClass(definition)
            | ty_python_semantic::types::TypeDefinition::DynamicClass(definition)
            | ty_python_semantic::types::TypeDefinition::Function(definition)
            | ty_python_semantic::types::TypeDefinition::TypeVar(definition)
            | ty_python_semantic::types::TypeDefinition::TypeAlias(definition)
            | ty_python_semantic::types::TypeDefinition::SpecialForm(definition)
            | ty_python_semantic::types::TypeDefinition::NewType(definition)
            | ty_python_semantic::types::TypeDefinition::EnumMember(definition) => {
                ResolvedDefinition::Definition(definition)
            }
        };
        Some(Self::new(vec![resolved]))
    }

    /// Apply the "goto declaration" interpretation to these definitions.
    pub(crate) fn goto_declaration(
        self,
        model: &SemanticModel<'db>,
        goto_target: &GotoTarget<'_>,
    ) -> Option<Definitions<'db>> {
        let mut definitions = self.0;

        // When our target is a class constructor, we want to exclude
        // navigation targets to its `__init__` or `__new__` methods.
        //
        // ... unless the cursor is on the parenthesis of the call,
        // in which case we want to prefer the constructor methods
        // if available.
        //
        // See: https://github.com/astral-sh/ty/issues/2218
        if let GotoTarget::Call { on_parenthesis, .. } = *goto_target
            && goto_target
                .inferred_type(model)
                .is_some_and(|ty| ty.is_class_literal())
        {
            let is_constructor_method =
                |resolved_def: &ty_python_semantic::ResolvedDefinition<'_>| {
                    let Some(def) = resolved_def.definition() else {
                        return false;
                    };
                    if !matches!(*def.kind(model.db()), DefinitionKind::Function(_)) {
                        return false;
                    }
                    def.name(model.db())
                        .is_some_and(|name| name == "__init__" || name == "__new__")
                };

            if on_parenthesis {
                // Only limit to constructor methods if we have at least one.
                // Otherwise we could end up removing all navigation targets.
                // e.g., See `goto_definition_dynamic_namedtuple_literal_parenthesis`
                // test.
                if definitions.iter().any(is_constructor_method) {
                    definitions.retain(|resolved_def| is_constructor_method(resolved_def));
                }
            } else {
                definitions.retain(|resolved_def| !is_constructor_method(resolved_def));
            }
        }

        if definitions.is_empty() {
            None
        } else {
            Some(Self::new(definitions))
        }
    }

    /// Narrows the overloads of a called function to those selected by the call's arguments.
    ///
    /// ```py
    /// @overload
    /// def f(x: int) -> int: ...
    /// @overload
    /// def f(x: str) -> str: ...
    /// def f(x): ...
    ///
    /// f(1)  # Navigates to the first overload only
    /// ```
    ///
    /// If no overload matches the call, all definitions are kept so that users can still
    /// navigate to the overload they meant to call.
    ///
    /// Only use this for navigation. Rename and find references need every overload,
    /// regardless of which one a call selects.
    pub(crate) fn select_called_overloads(
        mut self,
        model: &SemanticModel<'db>,
        goto_target: &GotoTarget<'_>,
    ) -> Self {
        let GotoTarget::Call { call, .. } = goto_target else {
            return self;
        };
        let Some(overloaded) = goto_target
            .inferred_type(model)
            .and_then(|ty| overload_definitions(model.db(), ty))
        else {
            return self;
        };

        let selected = selected_overload_definitions(model, call);
        if !self
            .iter()
            .filter_map(ResolvedDefinition::definition)
            .any(|definition| selected.contains(&definition))
        {
            return self;
        }

        self.0.retain(|resolved| match resolved.definition() {
            Some(definition) if overloaded.contains(model.db(), definition) => {
                selected.contains(&definition)
            }
            _ => true,
        });
        self
    }

    /// Replaces the overloads of a referenced or called function with its implementation.
    ///
    /// The overloads only declare the function's signatures; the implementation is where the
    /// function is actually defined.
    ///
    /// ```py
    /// @overload
    /// def f(x: int) -> int: ...
    /// @overload
    /// def f(x: str) -> str: ...
    /// def f(x): ...
    ///
    /// f(1)  # Navigates to `def f(x)`
    /// ```
    ///
    /// Functions without an implementation, which is common in stub files and protocols, keep
    /// their overloads.
    fn replace_overloads_with_implementation(
        self,
        model: &SemanticModel<'db>,
        goto_target: &GotoTarget<'_>,
    ) -> Self {
        if !matches!(
            goto_target,
            GotoTarget::Expression(_) | GotoTarget::Call { .. }
        ) {
            return self;
        }
        let Some(overloaded) = goto_target
            .inferred_type(model)
            .and_then(|ty| overload_definitions(model.db(), ty))
        else {
            return self;
        };
        let Some(implementation) = overloaded.implementation else {
            return self;
        };

        Self::new(
            self.0
                .into_iter()
                .map(|resolved| match resolved.definition() {
                    Some(definition) if overloaded.contains(model.db(), definition) => {
                        ResolvedDefinition::Definition(implementation)
                    }
                    _ => resolved,
                })
                .collect(),
        )
    }

    /// Get the "goto-definition" interpretation of this definition
    ///
    /// In this case we apply stub-mapping to try to find the "real" implementation
    /// if the definition we have is found in a stub file.
    pub(crate) fn goto_definition(
        self,
        model: &SemanticModel<'db>,
        goto_target: &GotoTarget<'_>,
    ) -> Option<Definitions<'db>> {
        let mut definitions = self;

        if let GotoTarget::Parameter(parameter) = goto_target {
            let fixture_bindings =
                fixture_bindings_for_parameter(model.db(), parameter.definition(model));

            if !fixture_bindings.is_empty() {
                definitions = Self::new(
                    fixture_bindings
                        .iter()
                        .map(|binding| ResolvedDefinition::Definition(binding.fixture()))
                        .collect(),
                );
            }
        }

        Some(
            definitions
                .goto_declaration(model, goto_target)?
                .select_called_overloads(model, goto_target)
                .replace_overloads_with_implementation(model, goto_target)
                .map_stubs(model.db()),
        )
    }

    /// Map definitions from stub files to corresponding source implementations.
    fn map_stubs(self, db: &'db dyn ty_python_semantic::Db) -> Definitions<'db> {
        let resolved = StubMapper::new(db).map_definitions(self.0);
        Self::new(resolved)
    }

    /// Map stub definitions to corresponding source implementations for implementation lookup.
    ///
    /// Stub definitions without source mappings are discarded. Returns `None` if no definitions
    /// remain.
    pub(crate) fn map_stubs_for_implementation(
        self,
        db: &'db dyn ty_python_semantic::Db,
    ) -> Option<Definitions<'db>> {
        let stub_mapper = StubMapper::new(db);
        let resolved: Vec<_> = self
            .0
            .into_iter()
            .flat_map(|definition| {
                if definition.focus_range(db).file().is_stub(db) {
                    stub_mapper
                        .map_definition_to_source(&definition)
                        .unwrap_or_default()
                } else {
                    vec![definition]
                }
            })
            .collect();

        if resolved.is_empty() {
            None
        } else {
            Some(Self::new(resolved))
        }
    }

    /// Convert these semantic definitions to editor-facing navigation targets.
    pub(crate) fn into_navigation_targets(
        self,
        db: &'db dyn ty_python_semantic::Db,
    ) -> crate::NavigationTargets {
        self.0
            .into_iter()
            .map(|definition| match definition {
                ResolvedDefinition::Definition(definition) => {
                    let module =
                        ruff_db::parsed::parsed_module(db, definition.python_file(db)).load(db);

                    let focus_range = definition.focus_range(db, &module);
                    let full_range = definition.full_range(db, &module);

                    NavigationTarget {
                        file: focus_range.file(),
                        focus_range: focus_range.range(),
                        full_range: full_range.range(),
                    }
                }
                ResolvedDefinition::Module(file) => {
                    NavigationTarget::new(file.file(db), TextRange::default())
                }
                ResolvedDefinition::FileWithRange(file_range) => NavigationTarget::from(file_range),
            })
            .collect()
    }

    /// Get the docstring for this definition
    ///
    /// Typically documentation only appears on implementations and not stubs,
    /// so this will check both the goto-declarations and goto-definitions (in that order)
    /// and return the first one found.
    pub(crate) fn docstring(self, db: &'db dyn SemanticDb) -> Option<Docstring> {
        for definition in &self {
            // If we got a docstring from the original definition, use it
            if let Some(docstring) = definition.docstring(db) {
                return Some(Docstring::new(docstring));
            }
        }

        // If the definition is located within a stub file and no docstring
        // is present, try to map the symbol to an implementation file and extract
        // the docstring from that location.
        let stub_mapper = StubMapper::new(db);

        // Try to find the corresponding implementation definition
        for definition in stub_mapper.map_definitions(self.0) {
            if let Some(docstring) = definition.docstring(db) {
                return Some(Docstring::new(docstring));
            }
        }

        None
    }

    /// Return true if `self` and `other` contain at least one shared `definition`.
    ///
    /// A symbol can resolve to multiple definitions (for example, overload groups,
    /// property getter/setter co-definitions, or an import binding plus its
    /// underlying definition). Intersection semantics avoid missing valid
    /// references/renames when target ordering differs or when one occurrence
    /// exposes only part of the co-definition set.
    pub(crate) fn intersects(&self, other: &Self) -> bool {
        self.iter().any(|definition| other.0.contains(definition))
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, ResolvedDefinition<'db>> {
        self.0.iter()
    }
}

impl<'a, 'db> IntoIterator for &'a Definitions<'db> {
    type Item = &'a ResolvedDefinition<'db>;
    type IntoIter = std::slice::Iter<'a, ResolvedDefinition<'db>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Resolve the docstring for a call-signature's resolved definition.
///
/// Tries the definition's own docstring first (stub-mapped when appropriate)
/// and falls back to [`ResolvedDefinition::implementation_docstring`], which
/// uses type-aware overload-chain matching to pick up the runtime
/// implementation's docstring for overloaded functions whose stubs carry none.
///
/// Shared by hover and signature help so both surfaces render the same
/// docstring for a given call site.
pub(crate) fn docstring_for_call_definition<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<Docstring> {
    let resolved = ResolvedDefinition::Definition(definition);
    Definitions::new(vec![resolved.clone()])
        .docstring(db)
        .or_else(|| resolved.implementation_docstring(db).map(Docstring::new))
}

/// A parameter written in a `def` gets its documentation from the function docstring.
/// A generated dataclass constructor has no `def __init__` to read. In `Foo(bar=True)`,
/// `bar` points back to the field in the class body, where a string literal immediately
/// following the field can document it.
pub(crate) fn docstring_for_parameter_field<'db>(
    db: &'db dyn Db,
    definition: Option<Definition<'db>>,
) -> Option<Docstring> {
    let definition = definition?;
    if definition.kind(db).is_parameter_def() {
        return None;
    }
    Definitions::new(vec![ResolvedDefinition::Definition(definition)]).docstring(db)
}

impl GotoTarget<'_> {
    pub(crate) fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
        match self {
            GotoTarget::Expression(expression) => expression.inferred_type(model),
            GotoTarget::FunctionDef(function) => function.inferred_type(model),
            GotoTarget::ClassDef(class) => class.inferred_type(model),
            GotoTarget::Parameter(parameter) => parameter.inferred_type(model),
            GotoTarget::ImportSymbolAlias { alias, .. }
            | GotoTarget::ImportModuleAlias { alias, .. }
            | GotoTarget::ImportExportedName { alias, .. } => alias.inferred_type(model),
            GotoTarget::ExceptVariable(except) => except.inferred_type(model),
            GotoTarget::KeywordArgument { keyword, .. } => keyword.value.inferred_type(model),
            // When asking the type of a callable, usually you want the callable itself?
            // (i.e. the type of `MyClass` in `MyClass()` is `<class MyClass>` and not `() -> MyClass`)
            GotoTarget::Call { callable, .. } => callable.inferred_type(model),
            GotoTarget::TypeParamTypeVarName(typevar) => typevar.inferred_type(model),
            GotoTarget::TypeParamParamSpecName(typevar) => typevar.inferred_type(model),
            GotoTarget::ImportModuleComponent {
                module_name,
                component_index,
                level,
                ..
            } => {
                // We don't currently support hovering the bare `.` so there is always a name
                let module = import_name(module_name, *component_index);
                model.resolve_module_type(Some(module), *level)
            }
            GotoTarget::StringAnnotationSubexpr {
                string_expr,
                subrange,
                levels,
                ..
            } => {
                let model_to_use;
                let expr_to_use;
                let subsubast;
                let (subast, submodel) = model.enter_string_annotation(string_expr)?;
                // Must filter to exprs to get ExprStringLiteral over StringLiteral
                let subexpr = covering_node(subast.syntax().into(), *subrange)
                    .find_first(AnyNodeRef::is_expression)
                    .ok()?
                    .node()
                    .as_expr_ref()?;
                if *levels == 2
                    && let ExprRef::StringLiteral(string_expr) = subexpr
                {
                    // Do it again if we're a nested string annotation!
                    let (new_subast, subsubmodel) =
                        submodel.enter_string_annotation(string_expr)?;
                    subsubast = new_subast;
                    model_to_use = subsubmodel;
                    expr_to_use = covering_node(subsubast.syntax().into(), *subrange)
                        .find_first(AnyNodeRef::is_expression)
                        .ok()?
                        .node()
                        .as_expr_ref()?;
                } else {
                    model_to_use = submodel;
                    expr_to_use = subexpr;
                }
                expr_to_use.inferred_type(&model_to_use)
            }
            GotoTarget::BinOp { expression, .. } => {
                let (_, ty) = ty_python_semantic::definitions_for_bin_op(model, expression)?;
                Some(ty)
            }
            GotoTarget::UnaryOp { expression, .. } => {
                let (_, ty) = ty_python_semantic::definitions_for_unary_op(model, expression)?;
                Some(ty)
            }
            GotoTarget::SubscriptStringLiteralKey { subscript, .. } => {
                subscript.inferred_type(model)
            }
            // TODO: Support identifier targets
            GotoTarget::PatternMatchRest(_)
            | GotoTarget::PatternKeywordArgument(_)
            | GotoTarget::PatternMatchStarName(_)
            | GotoTarget::PatternMatchAsName(_)
            | GotoTarget::TypeParamTypeVarTupleName(_)
            | GotoTarget::NonLocal { .. }
            | GotoTarget::Globals { .. } => None,
        }
    }

    /// Returns the type qualifiers (e.g. `Final`, `ClassVar`) for this goto target.
    pub(crate) fn type_qualifiers(&self, model: &SemanticModel<'_>) -> TypeQualifiers {
        match self {
            GotoTarget::Expression(expr) => model.type_qualifiers(*expr),
            _ => TypeQualifiers::empty(),
        }
    }

    /// Try to get a call signature for this target.
    pub(crate) fn call_signature(&self, model: &SemanticModel) -> Option<String> {
        if let GotoTarget::Call { call, .. } = self {
            constructor_signature(model, call)
                .or_else(|| call_type_simplified_by_overloads(model, call))
        } else {
            None
        }
    }

    /// Gets definitions for the underlying expression, excluding call dispatch targets.
    pub(crate) fn expression_definitions<'db>(
        &self,
        model: &SemanticModel<'db>,
        alias_resolution: ImportAliasResolution,
    ) -> Option<Definitions<'db>> {
        let expression = match self {
            GotoTarget::Expression(expression)
            | GotoTarget::Call {
                callable: expression,
                ..
            } => *expression,
            _ => return None,
        };

        definitions_for_expression(model, expression, alias_resolution).map(Definitions::new)
    }

    /// Gets the definitions for this goto target.
    ///
    /// The `alias_resolution` parameter controls whether import aliases
    /// (i.e. "x" in "from a import b as x") are resolved or returned as is.
    /// We want to resolve them in some cases (like "goto declaration") but not in others
    /// (like find references or rename).
    pub(crate) fn definitions<'db>(
        &self,
        model: &SemanticModel<'db>,
        alias_resolution: ImportAliasResolution,
    ) -> Option<Definitions<'db>> {
        let definitions = match self {
            GotoTarget::Expression(expression) => {
                definitions_for_expression(model, *expression, alias_resolution)
            }
            // For already-defined symbols, they are their own definitions.
            // For property setters/deleters, the getter is a co-definition of
            // the same logical symbol.
            GotoTarget::FunctionDef(function) => {
                let mut defs = definitions_and_overloads_for_function(model, function);
                defs.extend(
                    property_getter_definitions(function, model, alias_resolution)
                        .into_iter()
                        .flatten(),
                );
                Some(defs)
            }

            GotoTarget::ClassDef(class) => Some(vec![ResolvedDefinition::Definition(
                class.definition(model),
            )]),

            GotoTarget::Parameter(parameter) => Some(vec![ResolvedDefinition::Definition(
                parameter.definition(model),
            )]),

            // For import aliases (offset within 'y' or 'z' in "from x import y as z")
            GotoTarget::ImportSymbolAlias { asname, .. } => Some(definitions_for_name(
                model,
                asname.as_str(),
                AnyNodeRef::from(*asname),
                alias_resolution,
            )),

            GotoTarget::ImportExportedName { alias, import_from } => {
                let symbol_name = alias.name.as_str();
                Some(definitions_for_imported_symbol(
                    model,
                    import_from,
                    symbol_name,
                    alias_resolution,
                ))
            }

            GotoTarget::ImportModuleComponent {
                module_name,
                component_index,
                level,
                ..
            } => {
                // We don't currently support hovering the bare `.` so there is always a name
                let module = import_name(module_name, *component_index);
                definitions_for_module(model, Some(module), *level)
            }

            // Handle import aliases (offset within 'z' in "import x.y as z")
            GotoTarget::ImportModuleAlias { asname, .. } => Some(definitions_for_name(
                model,
                asname.as_str(),
                AnyNodeRef::from(*asname),
                alias_resolution,
            )),

            // Handle keyword arguments in call expressions
            GotoTarget::KeywordArgument {
                keyword,
                call_expression,
            } => Some(definitions_for_keyword_argument(
                model,
                keyword,
                call_expression,
            )),

            // Exception handler names are bindings but not expressions, so look them up by ident.
            GotoTarget::ExceptVariable(except_handler) => {
                except_handler.name.as_ref().map(|name| {
                    definitions_for_name(
                        model,
                        name.as_str(),
                        AnyNodeRef::Identifier(name),
                        alias_resolution,
                    )
                })
            }

            // Patterns are glorified assignments but we have to look them up by ident
            // because they're not expressions
            GotoTarget::PatternMatchRest(pattern_mapping) => {
                pattern_mapping.rest.as_ref().map(|name| {
                    definitions_for_name(
                        model,
                        name.as_str(),
                        AnyNodeRef::Identifier(name),
                        alias_resolution,
                    )
                })
            }

            GotoTarget::PatternMatchAsName(pattern_as) => pattern_as.name.as_ref().map(|name| {
                definitions_for_name(
                    model,
                    name.as_str(),
                    AnyNodeRef::Identifier(name),
                    alias_resolution,
                )
            }),

            GotoTarget::PatternKeywordArgument(pattern_keyword) => {
                let name = &pattern_keyword.attr;
                Some(definitions_for_name(
                    model,
                    name.as_str(),
                    AnyNodeRef::Identifier(name),
                    alias_resolution,
                ))
            }

            GotoTarget::PatternMatchStarName(pattern_star) => {
                pattern_star.name.as_ref().map(|name| {
                    definitions_for_name(
                        model,
                        name.as_str(),
                        AnyNodeRef::Identifier(name),
                        alias_resolution,
                    )
                })
            }

            // For callables, both the definition of the callable and the actual function impl are relevant.
            //
            // Prefer the function impl over the callable so that its docstrings win if defined.
            GotoTarget::Call { callable, call, .. } => {
                let mut definitions = Vec::new();

                // We prefer the specific overload for hover, go-to-def etc. However,
                // `definitions_for_callable` always resolves import aliases. That's why we
                // skip it in cases import alias resolution is turned of (rename, highlight references).
                if alias_resolution == ImportAliasResolution::ResolveAliases {
                    definitions.extend(definitions_for_callable(model, call));
                }

                let expr_definitions =
                    definitions_for_expression(model, *callable, alias_resolution)
                        .unwrap_or_default();
                definitions.extend(expr_definitions);

                if definitions.is_empty() {
                    None
                } else {
                    Some(definitions)
                }
            }

            GotoTarget::BinOp { expression, .. } => {
                let (definitions, _) =
                    ty_python_semantic::definitions_for_bin_op(model, expression)?;

                Some(definitions)
            }

            GotoTarget::UnaryOp { expression, .. } => {
                let (definitions, _) =
                    ty_python_semantic::definitions_for_unary_op(model, expression)?;

                Some(definitions)
            }

            // String annotations sub-expressions require us to recurse into the sub-AST
            GotoTarget::StringAnnotationSubexpr {
                string_expr,
                subrange,
                levels,
                ..
            } => {
                let model_to_use;
                let expr_to_use;
                let subsubast;
                let (subast, submodel) = model.enter_string_annotation(string_expr)?;
                // Must filter to exprs to get ExprStringLiteral over StringLiteral
                let subexpr = covering_node(subast.syntax().into(), *subrange)
                    .find_first(AnyNodeRef::is_expression)
                    .ok()?
                    .node()
                    .as_expr_ref()?;
                if *levels == 2
                    && let ExprRef::StringLiteral(string_expr) = subexpr
                {
                    // Do it again if we're a nested string annotation!
                    let (new_subast, subsubmodel) =
                        submodel.enter_string_annotation(string_expr)?;
                    subsubast = new_subast;
                    model_to_use = subsubmodel;
                    expr_to_use = covering_node(subsubast.syntax().into(), *subrange)
                        .find_first(AnyNodeRef::is_expression)
                        .ok()?
                        .node()
                        .as_expr_ref()?;
                } else {
                    model_to_use = submodel;
                    expr_to_use = subexpr;
                }
                definitions_for_expression(&model_to_use, expr_to_use, alias_resolution)
            }

            // nonlocal and global are essentially loads, but again they're statements,
            // so we need to look them up by ident
            GotoTarget::NonLocal { identifier } | GotoTarget::Globals { identifier } => {
                Some(definitions_for_name(
                    model,
                    identifier.as_str(),
                    AnyNodeRef::Identifier(identifier),
                    alias_resolution,
                ))
            }

            // These are declarations of sorts, but they're stmts and not exprs, so look up by ident.
            GotoTarget::TypeParamTypeVarName(type_var) => {
                let name = &type_var.name;
                Some(definitions_for_name(
                    model,
                    name.as_str(),
                    AnyNodeRef::Identifier(name),
                    alias_resolution,
                ))
            }

            GotoTarget::TypeParamParamSpecName(name) => {
                let name = &name.name;
                Some(definitions_for_name(
                    model,
                    name.as_str(),
                    AnyNodeRef::Identifier(name),
                    alias_resolution,
                ))
            }

            GotoTarget::TypeParamTypeVarTupleName(name) => {
                let name = &name.name;
                Some(definitions_for_name(
                    model,
                    name.as_str(),
                    AnyNodeRef::Identifier(name),
                    alias_resolution,
                ))
            }

            GotoTarget::SubscriptStringLiteralKey {
                subscript,
                literal_key,
            } => typed_dict_key_definition(model, subscript, literal_key)
                .map(|definition| vec![definition]),
        };
        definitions.map(Definitions::new)
    }

    /// Returns the text representation of this goto target.
    /// Returns `None` if no meaningful string representation can be provided.
    /// This is used by the "references" feature, which looks for references
    /// to this goto target.
    pub(crate) fn to_string(&self) -> Option<Cow<'_, str>> {
        match self {
            GotoTarget::Call {
                callable: expression,
                ..
            }
            | GotoTarget::Expression(expression) => match expression {
                ast::ExprRef::Name(name) => Some(Cow::Borrowed(name.id.as_str())),
                ast::ExprRef::Attribute(attr) => Some(Cow::Borrowed(attr.attr.as_str())),
                _ => None,
            },
            GotoTarget::StringAnnotationSubexpr { name, .. } => name.as_deref().map(Cow::Borrowed),
            GotoTarget::FunctionDef(function) => Some(Cow::Borrowed(function.name.as_str())),
            GotoTarget::ClassDef(class) => Some(Cow::Borrowed(class.name.as_str())),
            GotoTarget::Parameter(parameter) => Some(Cow::Borrowed(parameter.name.as_str())),
            GotoTarget::ImportSymbolAlias { asname, .. } => Some(Cow::Borrowed(asname.as_str())),
            GotoTarget::ImportExportedName { alias, .. } => {
                Some(Cow::Borrowed(alias.name.as_str()))
            }
            GotoTarget::ImportModuleComponent {
                module_name,
                component_index,
                ..
            } => {
                let components: Vec<&str> = module_name.split('.').collect();
                if let Some(component) = components.get(*component_index) {
                    Some(Cow::Borrowed(*component))
                } else {
                    Some(Cow::Borrowed(module_name))
                }
            }
            GotoTarget::ImportModuleAlias { asname, .. } => Some(Cow::Borrowed(asname.as_str())),
            GotoTarget::ExceptVariable(except) => {
                Some(Cow::Borrowed(except.name.as_ref()?.as_str()))
            }
            GotoTarget::KeywordArgument { keyword, .. } => {
                Some(Cow::Borrowed(keyword.arg.as_ref()?.as_str()))
            }
            GotoTarget::PatternMatchRest(rest) => Some(Cow::Borrowed(rest.rest.as_ref()?.as_str())),
            GotoTarget::PatternKeywordArgument(keyword) => {
                Some(Cow::Borrowed(keyword.attr.as_str()))
            }
            GotoTarget::PatternMatchStarName(star) => {
                Some(Cow::Borrowed(star.name.as_ref()?.as_str()))
            }
            GotoTarget::PatternMatchAsName(as_name) => {
                Some(Cow::Borrowed(as_name.name.as_ref()?.as_str()))
            }
            GotoTarget::TypeParamTypeVarName(type_var) => {
                Some(Cow::Borrowed(type_var.name.as_str()))
            }
            GotoTarget::TypeParamParamSpecName(spec) => Some(Cow::Borrowed(spec.name.as_str())),
            GotoTarget::TypeParamTypeVarTupleName(tuple) => {
                Some(Cow::Borrowed(tuple.name.as_str()))
            }
            GotoTarget::NonLocal { identifier, .. } => Some(Cow::Borrowed(identifier.as_str())),
            GotoTarget::Globals { identifier, .. } => Some(Cow::Borrowed(identifier.as_str())),
            GotoTarget::BinOp { .. }
            | GotoTarget::UnaryOp { .. }
            | GotoTarget::SubscriptStringLiteralKey { .. } => None,
        }
    }

    fn subscript_target<'a>(
        covering_node: &CoveringNode<'a>,
        offset: TextSize,
    ) -> Option<GotoTarget<'a>> {
        // Special-case subscripts: if the cursor lands on a literal index/key, slice bound, or
        // slice inside `value[...]`, retarget to the parent `ExprSubscript` (or a string-literal
        // key target). Non-literal subscripts (e.g. `value[a<CURSOR>b]`) still hover the
        // identifier itself. This avoids "no hover" on literals and lets hover/goto show the
        // subscript result type.
        if let Some(expr) = covering_node.node().as_expr_ref() {
            let enclosing_subscript_with_slice_range =
                |range: TextRange| -> Option<&'a ast::ExprSubscript> {
                    covering_node.ancestors().find_map(|node| {
                        let AnyNodeRef::ExprSubscript(subscript) = node else {
                            return None;
                        };
                        (subscript.slice.range() == range).then_some(subscript)
                    })
                };

            // 1. Cursor on the `ExprSlice` itself (e.g. `values[<CURSOR>:2]`,
            // `values[:<CURSOR>2]`).
            if expr.is_slice_expr()
                && let Some(subscript) = enclosing_subscript_with_slice_range(expr.range())
            {
                return Some(GotoTarget::Expression(subscript.into()));
            }

            // 2. Cursor on a literal or signed-literal `ExprSubscript.slice` (e.g. `values[0]`,
            // `person["name"]`, `values[-1]` where the covering node is the bracketed
            // expression).
            let slice_expr_range = if expr.is_literal_expr() {
                Some(expr.range())
            } else if let Some(unary_op) = expr.unary_op_expr()
                && matches!(unary_op.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd)
                && unary_op.operand.is_literal_expr()
            {
                Some(unary_op.range())
            } else {
                None
            };

            if let Some(slice_range) = slice_expr_range
                && let Some(subscript) = enclosing_subscript_with_slice_range(slice_range)
            {
                if let Some(literal) = subscript.slice.as_string_literal_expr() {
                    let key = literal.value.to_str();
                    return Some(GotoTarget::SubscriptStringLiteralKey {
                        subscript,
                        literal_key: key,
                    });
                }
                return Some(GotoTarget::Expression(subscript.into()));
            }

            // 3. Cursor on the unary-op operand for `values[-1]` (e.g. `values[-<CURSOR>1]`,
            // covering node is the inner literal and parent is `ExprUnaryOp`).
            if expr.is_literal_expr()
                && let Some(AnyNodeRef::ExprUnaryOp(unary_op)) = covering_node.parent()
                && matches!(unary_op.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd)
                && unary_op.operand.is_literal_expr()
                && unary_op.operand.range() == expr.range()
                && let Some(subscript) = enclosing_subscript_with_slice_range(unary_op.range())
            {
                return Some(GotoTarget::Expression(subscript.into()));
            }

            // 4. Cursor on a literal or signed-literal `ExprSlice` bound (e.g. `values[1:<CURSOR>2]`,
            // `values[:-<CURSOR>1]`).
            if slice_expr_range.is_some()
                && let Some(slice) = covering_node.ancestors().find_map(|node| match node {
                    AnyNodeRef::ExprSlice(slice) => Some(slice),
                    _ => None,
                })
                && let Some(subscript) = enclosing_subscript_with_slice_range(slice.range())
            {
                return Some(GotoTarget::Expression(subscript.into()));
            }

            // 5. Cursor immediately before the `[` (e.g. `values<CURSOR>[0]` or
            // `values<CURSOR>[1:]`).
            if let Some(AnyNodeRef::ExprSubscript(subscript)) = covering_node.parent()
                && subscript.value.range() == expr.range()
                && expr.range().end() == offset
            {
                return Some(GotoTarget::Expression(subscript.into()));
            }
        }

        None
    }

    /// Find References and the call hierarchy visit names in the AST directly.
    /// We know the target is the name itself, so we don't need tokens to check
    /// whether the cursor is on the parentheses of a call.
    pub(crate) fn from_name<'a>(covering_node: &CoveringNode<'a>) -> Option<GotoTarget<'a>> {
        debug_assert!(matches!(
            covering_node.node(),
            AnyNodeRef::Identifier(_) | AnyNodeRef::ExprName(_)
        ));
        Self::from_name_or_expression(covering_node, covering_node.node().start(), false)
    }

    fn from_name_or_expression<'a>(
        covering_node: &CoveringNode<'a>,
        offset: TextSize,
        on_parenthesis: bool,
    ) -> Option<GotoTarget<'a>> {
        match covering_node.node() {
            AnyNodeRef::Identifier(identifier) => match covering_node.parent() {
                Some(AnyNodeRef::StmtFunctionDef(function)) => {
                    Some(GotoTarget::FunctionDef(function))
                }
                Some(AnyNodeRef::StmtClassDef(class)) => Some(GotoTarget::ClassDef(class)),
                Some(AnyNodeRef::Parameter(parameter)) => Some(GotoTarget::Parameter(parameter)),
                Some(AnyNodeRef::Alias(alias)) => {
                    // Find the containing import statement to determine the type
                    let import_stmt = covering_node.ancestors().find(|node| {
                        matches!(
                            node,
                            AnyNodeRef::StmtImport(_) | AnyNodeRef::StmtImportFrom(_)
                        )
                    });

                    match import_stmt {
                        Some(AnyNodeRef::StmtImport(_)) => {
                            // Regular import statement like "import x.y as z"

                            // Is the offset within the alias name (asname) part?
                            if let Some(asname) = &alias.asname {
                                if asname.range.contains_inclusive(offset) {
                                    return Some(GotoTarget::ImportModuleAlias { alias, asname });
                                }
                            }

                            // Is the offset in the module name part?
                            if alias.name.range.contains_inclusive(offset) {
                                let full_name = alias.name.as_str();

                                if let Some((component_index, component_range)) =
                                    find_module_component(
                                        full_name,
                                        alias.name.range.start(),
                                        offset,
                                    )
                                {
                                    return Some(GotoTarget::ImportModuleComponent {
                                        module_name: full_name.to_string(),
                                        level: 0,
                                        component_index,
                                        component_range,
                                    });
                                }
                            }

                            None
                        }
                        Some(AnyNodeRef::StmtImportFrom(import_from)) => {
                            // From import statement like "from x import y as z"

                            // Is the offset within the alias name (asname) part?
                            if let Some(asname) = &alias.asname {
                                if asname.range.contains_inclusive(offset) {
                                    return Some(GotoTarget::ImportSymbolAlias { alias, asname });
                                }
                            }

                            // Is the offset in the original name part?
                            if alias.name.range.contains_inclusive(offset) {
                                return Some(GotoTarget::ImportExportedName { alias, import_from });
                            }

                            None
                        }
                        _ => None,
                    }
                }
                Some(AnyNodeRef::StmtImportFrom(from)) => {
                    // Handle offset within module name in from import statements
                    if let Some(module_expr) = &from.module {
                        let full_module_name = module_expr.to_string();
                        if let Some((component_index, component_range)) =
                            find_module_component(&full_module_name, module_expr.start(), offset)
                        {
                            return Some(GotoTarget::ImportModuleComponent {
                                module_name: full_module_name,
                                level: from.level,
                                component_index,
                                component_range,
                            });
                        }
                    }

                    None
                }
                Some(AnyNodeRef::ExceptHandlerExceptHandler(handler)) => handler
                    .name
                    .is_some()
                    .then_some(GotoTarget::ExceptVariable(handler)),
                Some(AnyNodeRef::Keyword(keyword)) => {
                    // Find the containing call expression from the ancestor chain
                    let call_expression = covering_node
                        .ancestors()
                        .find_map(ruff_python_ast::AnyNodeRef::expr_call)?;
                    Some(GotoTarget::KeywordArgument {
                        keyword,
                        call_expression,
                    })
                }
                Some(AnyNodeRef::PatternMatchMapping(mapping)) => {
                    Some(GotoTarget::PatternMatchRest(mapping))
                }
                Some(AnyNodeRef::PatternKeyword(keyword)) => {
                    Some(GotoTarget::PatternKeywordArgument(keyword))
                }
                Some(AnyNodeRef::PatternMatchStar(star)) => {
                    Some(GotoTarget::PatternMatchStarName(star))
                }
                Some(AnyNodeRef::PatternMatchAs(as_pattern)) => {
                    Some(GotoTarget::PatternMatchAsName(as_pattern))
                }
                Some(AnyNodeRef::TypeParamTypeVar(var)) => {
                    Some(GotoTarget::TypeParamTypeVarName(var))
                }
                Some(AnyNodeRef::TypeParamParamSpec(bound)) => {
                    Some(GotoTarget::TypeParamParamSpecName(bound))
                }
                Some(AnyNodeRef::TypeParamTypeVarTuple(var_tuple)) => {
                    Some(GotoTarget::TypeParamTypeVarTupleName(var_tuple))
                }
                Some(AnyNodeRef::ExprAttribute(attribute)) => {
                    // Check if this is seemingly a callable being invoked (the `y` in `x.y(...)`)
                    let grandparent_expr = covering_node.ancestors().nth(2);
                    let attribute_expr = attribute.into();
                    if let Some(AnyNodeRef::ExprCall(call)) = grandparent_expr {
                        if ruff_python_ast::ExprRef::from(&call.func) == attribute_expr {
                            return Some(GotoTarget::Call {
                                call,
                                callable: attribute_expr,
                                on_parenthesis,
                            });
                        }
                    }
                    Some(GotoTarget::Expression(attribute_expr))
                }
                Some(AnyNodeRef::StmtNonlocal(_)) => Some(GotoTarget::NonLocal { identifier }),
                Some(AnyNodeRef::StmtGlobal(_)) => Some(GotoTarget::Globals { identifier }),
                None => None,
                Some(parent) => {
                    tracing::debug!(
                        "Missing `GoToTarget` for identifier with parent {:?}",
                        parent.kind()
                    );
                    None
                }
            },

            node => {
                // Check if this is seemingly a callable being invoked (the `x` in `x(...)`).
                //
                // Note that `node` might be the `foo()` call itself or
                // the name `foo` inside of `foo()`. So we check both the
                // parent and the current node for a callable target.
                for node in covering_node
                    .parent()
                    .into_iter()
                    .chain(std::iter::once(node))
                {
                    if let AnyNodeRef::ExprCall(call) = node
                        && let ast::Expr::Name(ref name) = *call.func
                    {
                        return Some(GotoTarget::Call {
                            call,
                            callable: name.into(),
                            on_parenthesis,
                        });
                    }
                }
                node.as_expr_ref().map(GotoTarget::Expression)
            }
        }
    }

    fn from_covering_node<'a>(
        model: &SemanticModel,
        covering_node: &CoveringNode<'a>,
        offset: TextSize,
        tokens: &Tokens,
        on_parenthesis: bool,
    ) -> Option<GotoTarget<'a>> {
        tracing::trace!("Covering node is of kind {:?}", covering_node.node().kind());

        let node = covering_node.node();
        let string_annotation = match node {
            AnyNodeRef::ExprStringLiteral(string_expr) => {
                model.enter_string_annotation(string_expr)
            }
            _ => None,
        };

        if string_annotation.is_none()
            && let Some(target) = Self::subscript_target(covering_node, offset)
        {
            return Some(target);
        }

        match node {
            AnyNodeRef::ExprBinOp(binary) => {
                if offset >= binary.left.end() && offset < binary.right.start() {
                    let between_operands =
                        tokens.in_range(TextRange::new(binary.left.end(), binary.right.start()));
                    if let Some(operator_token) = between_operands
                        .iter()
                        .find(|token| token.kind().as_binary_operator().is_some())
                        && operator_token.range().contains_inclusive(offset)
                    {
                        return Some(GotoTarget::BinOp {
                            expression: binary,
                            operator_range: operator_token.range(),
                        });
                    }
                }

                Some(GotoTarget::Expression(binary.into()))
            }

            AnyNodeRef::ExprUnaryOp(unary) => {
                if offset >= unary.start() && offset < unary.operand.start() {
                    let before_operand =
                        tokens.in_range(TextRange::new(unary.start(), unary.operand.start()));

                    if let Some(operator_token) = before_operand
                        .iter()
                        .find(|token| token.kind().as_unary_operator().is_some())
                        && operator_token.range().contains_inclusive(offset)
                    {
                        return Some(GotoTarget::UnaryOp {
                            expression: unary,
                            operator_range: operator_token.range(),
                        });
                    }
                }
                Some(GotoTarget::Expression(unary.into()))
            }

            node @ AnyNodeRef::ExprStringLiteral(string_expr) => {
                // Check if we've clicked on a sub-GotoTarget inside a string annotation's sub-AST
                if let Some((subast, submodel)) = string_annotation
                    && let Some(sub_goto_target) = find_goto_target_impl(
                        &submodel,
                        subast.tokens(),
                        subast.syntax().into(),
                        offset,
                    )
                {
                    match sub_goto_target {
                        // Regrettably, nested string annotations are supported
                        GotoTarget::StringAnnotationSubexpr {
                            string_expr: _,
                            subrange,
                            levels,
                            name,
                        } => Some(GotoTarget::StringAnnotationSubexpr {
                            string_expr,
                            subrange,
                            levels: levels + 1,
                            name,
                        }),
                        GotoTarget::Expression(subexpr) => {
                            let name = match subexpr {
                                ast::ExprRef::Name(name) => Some(name.id.to_string()),
                                ast::ExprRef::Attribute(attr) => Some(attr.attr.to_string()),
                                _ => None,
                            };
                            Some(GotoTarget::StringAnnotationSubexpr {
                                string_expr,
                                subrange: subexpr.range(),
                                levels: 1,
                                name,
                            })
                        }
                        _ => node.as_expr_ref().map(GotoTarget::Expression),
                    }
                } else {
                    node.as_expr_ref().map(GotoTarget::Expression)
                }
            }

            _ => Self::from_name_or_expression(covering_node, offset, on_parenthesis),
        }
    }
}

impl Ranged for GotoTarget<'_> {
    fn range(&self) -> TextRange {
        match self {
            GotoTarget::Call {
                callable: expression,
                ..
            }
            | GotoTarget::Expression(expression) => match expression {
                ast::ExprRef::Attribute(attribute) => attribute.attr.range,
                _ => expression.range(),
            },
            GotoTarget::FunctionDef(function) => function.name.range,
            GotoTarget::ClassDef(class) => class.name.range,
            GotoTarget::Parameter(parameter) => parameter.name.range,
            GotoTarget::ImportSymbolAlias { asname, .. } => asname.range,
            Self::ImportExportedName { alias, .. } => alias.name.range,
            GotoTarget::ImportModuleComponent {
                component_range, ..
            } => *component_range,
            GotoTarget::StringAnnotationSubexpr { subrange, .. } => *subrange,
            GotoTarget::ImportModuleAlias { asname, .. } => asname.range,
            GotoTarget::ExceptVariable(except) => except
                .name
                .as_ref()
                .map_or(except.range(), |name| name.range),
            GotoTarget::KeywordArgument { keyword, .. } => keyword.arg.as_ref().unwrap().range,
            GotoTarget::PatternMatchRest(rest) => rest.rest.as_ref().unwrap().range,
            GotoTarget::PatternKeywordArgument(keyword) => keyword.attr.range,
            GotoTarget::PatternMatchStarName(star) => star.name.as_ref().unwrap().range,
            GotoTarget::PatternMatchAsName(as_name) => as_name.name.as_ref().unwrap().range,
            GotoTarget::TypeParamTypeVarName(type_var) => type_var.name.range,
            GotoTarget::TypeParamParamSpecName(spec) => spec.name.range,
            GotoTarget::TypeParamTypeVarTupleName(tuple) => tuple.name.range,
            GotoTarget::NonLocal { identifier, .. } => identifier.range,
            GotoTarget::Globals { identifier, .. } => identifier.range,
            GotoTarget::BinOp { operator_range, .. }
            | GotoTarget::UnaryOp { operator_range, .. } => *operator_range,
            GotoTarget::SubscriptStringLiteralKey { subscript, .. } => subscript.slice.range(),
        }
    }
}

/// If a function is a property setter or deleter (e.g., decorated with
/// `@my_property.setter`), return the definitions for the property getter.
/// This ensures that the setter/deleter function name is recognized as a
/// co-definition of the same logical symbol as the getter.
fn property_getter_definitions<'db>(
    function: &ast::StmtFunctionDef,
    model: &SemanticModel<'db>,
    alias_resolution: ImportAliasResolution,
) -> Option<Vec<ResolvedDefinition<'db>>> {
    for decorator in &function.decorator_list {
        if let Some(attr_expr) = decorator.expression.as_attribute_expr()
            && matches!(attr_expr.attr.as_str(), "setter" | "deleter")
            && matches!(
                attr_expr.value.inferred_type(model),
                Some(Type::PropertyInstance(_))
            )
        {
            return definitions_for_expression(model, (&*attr_expr.value).into(), alias_resolution);
        }
    }
    None
}

/// Shared helper to get definitions for an expr (that is presumably a name/attr)
fn definitions_for_expression<'db>(
    model: &SemanticModel<'db>,
    expression: ruff_python_ast::ExprRef<'_>,
    alias_resolution: ImportAliasResolution,
) -> Option<Vec<ResolvedDefinition<'db>>> {
    match expression {
        ast::ExprRef::Name(name) => Some(definitions_for_name(
            model,
            name.id.as_str(),
            expression.into(),
            alias_resolution,
        )),
        ast::ExprRef::Attribute(attribute) => Some(ty_python_semantic::definitions_for_attribute(
            model, attribute,
        )),
        _ => None,
    }
}

fn definitions_for_callable<'db>(
    model: &SemanticModel<'db>,
    call: &ast::ExprCall,
) -> Vec<ResolvedDefinition<'db>> {
    // Attempt to refine to a specific call
    let signature_info = call_signature_details(model, call);
    signature_info
        .into_iter()
        .filter_map(|signature| signature.definition.map(ResolvedDefinition::Definition))
        .collect()
}

/// A call or type hierarchy item usually points at a declaration name. Resolve it
/// directly so expanding an item in a dependency doesn't need its tokens.
pub(crate) fn find_hierarchy_target<'a>(
    model: &'a SemanticModel,
    parsed: &'a ParsedModuleRef,
    offset: TextSize,
) -> Option<GotoTarget<'a>> {
    let syntax = parsed.syntax();
    if syntax.range().contains(offset) {
        let node = covering_node(syntax.into(), TextRange::at(offset, TextSize::new(1)));
        if matches!(node.node(), AnyNodeRef::Identifier(_))
            && matches!(
                node.parent(),
                Some(AnyNodeRef::StmtFunctionDef(_) | AnyNodeRef::StmtClassDef(_))
            )
        {
            return GotoTarget::from_name(&node);
        }
    }

    find_goto_target(model, parsed, offset)
}

pub(crate) fn find_goto_target<'a>(
    model: &'a SemanticModel,
    parsed: &'a ParsedModuleRef,
    offset: TextSize,
) -> Option<GotoTarget<'a>> {
    find_goto_target_impl(
        model,
        parsed.tokens(model.db()),
        parsed.syntax().into(),
        offset,
    )
}

pub(crate) fn find_goto_target_impl<'a>(
    model: &'a SemanticModel,
    tokens: &'a Tokens,
    syntax: AnyNodeRef<'a>,
    offset: TextSize,
) -> Option<GotoTarget<'a>> {
    let parenthesis = parenthesis_token(tokens, offset);
    let token = parenthesis.or_else(|| {
        tokens
            .at_offset(offset)
            .max_by_key(|token| match token.kind() {
                TokenKind::Identifier
                | TokenKind::String
                | TokenKind::Complex
                | TokenKind::Float
                | TokenKind::Int => 1,

                TokenKind::Comment => -1,

                // if we have a<CURSOR>+b`, prefer the `+` token (by respecting the token ordering)
                // This matches VS Code's behavior where it sends the start of the clicked token as offset.
                kind if kind.as_binary_operator().is_some()
                    || kind.as_unary_operator().is_some() =>
                {
                    1
                }
                _ => 0,
            })
    })?;

    if token.kind().is_comment() {
        return None;
    }

    let covering_node = covering_node(syntax, token.range())
        .find_first(|node| {
            node.is_identifier() || node.is_expression() || node.is_stmt_import_from()
        })
        .ok()?;

    GotoTarget::from_covering_node(model, &covering_node, offset, tokens, parenthesis.is_some())
}

/// Helper function to resolve a module name and create a navigation target.
fn definitions_for_module<'db>(
    model: &SemanticModel<'db>,
    module: Option<&str>,
    level: u32,
) -> Option<Vec<ResolvedDefinition<'db>>> {
    let module = model.resolve_module(module, level)?;
    let file = ProgramFile::new(model.db(), module.file(model.db())?, model.program());
    Some(vec![ResolvedDefinition::Module(file)])
}

/// Helper function to extract module component information from a dotted module name
fn find_module_component(
    full_module_name: &str,
    module_start: TextSize,
    offset: TextSize,
) -> Option<(usize, TextRange)> {
    let pos_in_module = offset - module_start;
    let pos_in_module = pos_in_module.to_usize();

    // Split the module name into components and find which one contains the offset
    let mut current_pos = 0;
    for (i, component) in full_module_name.split('.').enumerate() {
        let component_start = current_pos;
        let component_end = current_pos + component.len();

        // Check if the offset is within this component or at its right boundary
        if pos_in_module >= component_start && pos_in_module <= component_end {
            let component_range = TextRange::new(
                module_start + TextSize::from(u32::try_from(component_start).ok()?),
                module_start + TextSize::from(u32::try_from(component_end).ok()?),
            );
            return Some((i, component_range));
        }

        // Move past this component and the dot
        current_pos = component_end + 1; // +1 for the dot
    }

    None
}

/// Helper to get the module name up to the given component index
fn import_name(module_name: &str, component_index: usize) -> &str {
    // We want everything to the left of the nth `.`
    // If there's no nth `.` then we want the whole thing.
    let idx = module_name
        .match_indices('.')
        .nth(component_index)
        .map(|(idx, _)| idx)
        .unwrap_or(module_name.len());

    &module_name[..idx]
}

/// Helper to return a parenthesis token only when the cursor (at
/// `offset`) is on a parenthesis token.
fn parenthesis_token(tokens: &Tokens, offset: TextSize) -> Option<Token> {
    match tokens.at_offset(offset) {
        TokenAt::Single(tok) => {
            if matches!(tok.kind(), TokenKind::Lpar | TokenKind::Rpar) {
                return Some(tok);
            }
        }
        // Note that we specifically only look for a opening parenthesis
        // here. Matching on a closing parenthesis seems ambiguous. e.g.,
        // what do you do in the case of `func(a<CURSOR>)`? Arguably the
        // cursor is "inside" the function call. In any case, when AG tried
        // to match on a closing parenthesis here, a bunch of tests failed
        // in an undesirable way.
        //
        // ... Except, we allow a closing parenthesis when the left token
        // is an opening parenthesis. i.e., There's no ambiguity with
        // `foo(<CURSOR>)`.
        TokenAt::Between(left, right) => match (left.kind(), right.kind()) {
            (_, TokenKind::Lpar) | (TokenKind::Lpar, TokenKind::Rpar) => return Some(left),
            _ => {}
        },
        TokenAt::None => {}
    }
    None
}
