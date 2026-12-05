use compact_str::CompactString;
use ruff_db::PythonFile;
use ruff_db::files::{File, FilePath};
use ruff_db::parsed::{parsed_module, parsed_string_annotation};
use ruff_db::source::{line_index, source_text};
use ruff_python_ast::find_node::CoveringNode;
use ruff_python_ast::{self as ast, ExprStringLiteral, ModExpression};
use ruff_python_ast::{Expr, ExprRef, name::Name};
use ruff_python_parser::Parsed;
use ruff_source_file::LineIndex;
use ruff_text_size::Ranged;
use rustc_hash::{FxHashMap, FxHashSet};
use ty_module_resolver::{
    ImportingFile, KnownModule, Module, ModuleName, list_modules, resolve_module,
    resolve_module_for_import_from,
};

use crate::Db;
use crate::place::definitions::{DefinitionResolution, definitions_for_module_global};
use crate::place::implicit_globals::all_implicit_module_globals;
use crate::place::{builtins_module_scope, implicit_builtins_symbol_scope};
use crate::place_load::{PlaceLoadMode, PlaceLoadResolver};
use crate::reachability::{guard_allows_all_matches, match_case_fallthrough_type};
use crate::types::ide_support::{ImportAliasResolution, definition_for_name};
use crate::types::list_members::{MemberNames, all_members, reachable_members};
use crate::types::{
    ComparisonSoundnessPolicy, CycleDetector, DisplaySettings, MemberLookupPolicy,
    ProgramEnvironment, SpecialFormType, Type, TypeQualifiers, UnionType, binding_type,
    enum_member_path, equality_truthiness, infer_complete_scope_types, infer_definition_types,
    inferred_declaration, is_discarded_dict_key_assignment, match_subject_values,
    pattern_binding_fallthrough_type,
};
use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::place::PlaceExpr;
use ty_python_core::place_table;
use ty_python_core::predicate::PatternPredicateKind;
use ty_python_core::scope::{FileScopeId, Scope};
use ty_python_core::semantic_index;
use ty_python_core::symbol::Symbol;
use ty_python_core::{Program, ProgramFile, Truthiness};

/// The primary interface the LSP should use for querying semantic information about a [`File`].
///
/// Although you can in principle freely construct this type given a `db` and `file`, you should
/// try to construct this at the start of your analysis and thread the same instance through
/// the full analysis.
///
/// The primary reason for this is that it manages traversing into the sub-ASTs of string
/// annotations (see [`Self::enter_string_annotation`]). When you do this you will be handling
/// AST nodes that don't belong to the file's AST (or *any* file's AST). These kinds of nodes
/// will result in panics and confusing results if handed to the wrong subsystem. `SemanticModel`
/// methods will automatically handle using the string literal's AST node when necessary.
pub struct SemanticModel<'db> {
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    /// If `Some` then this `SemanticModel` is for analyzing the sub-AST of a string annotation.
    /// This expression will be used as a witness to the scope/location we're analyzing.
    in_string_annotation_expr: Option<Box<Expr>>,
}

impl<'db> SemanticModel<'db> {
    pub fn new(db: &'db dyn Db, file: ProgramFile<'db>) -> Self {
        Self {
            db,
            file,
            in_string_annotation_expr: None,
        }
    }

    pub fn db(&self) -> &'db dyn Db {
        self.db
    }

    pub fn file(&self) -> File {
        self.file.file(self.db)
    }

    pub fn python_file(&self) -> PythonFile<'db> {
        self.file.python_file(self.db)
    }

    pub fn program_file(&self) -> ProgramFile<'db> {
        self.file
    }

    pub fn program(&self) -> Program<'db> {
        self.file.program(self.db)
    }

    pub fn program_environment(&self) -> ProgramEnvironment<'db> {
        ProgramEnvironment::from_file(self.program_file())
    }

    pub fn file_path(&self) -> &FilePath {
        self.file().path(self.db)
    }

    pub fn line_index(&self) -> LineIndex {
        line_index(self.db, self.file())
    }

    /// Returns whether `name` refers to a standard builtin in the scope containing `node`.
    ///
    /// This method uses a simplified implementation of name resolution: any binding or declaration
    /// in a visible scope shadows the builtin, even if it does not reach `node`. As a result, it
    /// can return `false` when the builtin is actually available. That is acceptable when deciding
    /// whether to offer an autofix: we can safely omit the fix in edge cases where resolving the
    /// name precisely would require more complex analysis.
    ///
    /// Definitions in a project-level `__builtins__.pyi` also shadow standard builtins.
    pub(crate) fn definitely_has_builtin_binding(
        &self,
        name: &str,
        node: ast::AnyNodeRef<'_>,
    ) -> bool {
        let index = semantic_index(self.db, self.program_file());
        let Some(scope) = self.scope(node) else {
            return false;
        };

        if index.visible_ancestor_scopes(scope).any(|(scope, _)| {
            index
                .place_table(scope)
                .symbol_by_name(name)
                .is_some_and(|symbol| symbol.is_bound() || symbol.is_declared())
        }) {
            return false;
        }

        let env = self.program_environment();
        implicit_builtins_symbol_scope(self.db, &env, name)
            .is_some_and(|scope| Some(scope) == builtins_module_scope(self.db, &env))
    }

    /// Returns the type and definition site of each requested name visible at `node`.
    pub(crate) fn members_in_scope_at(
        &self,
        node: ast::AnyNodeRef<'_>,
        names: MemberNames<'_>,
    ) -> FxHashMap<Name, MemberDefinition<'db>> {
        let db = self.db;
        let mut members = FxHashMap::default();
        let program_file = self.program_file();
        let index = semantic_index(self.db, program_file);
        let Some(file_scope) = self.scope(node) else {
            return members;
        };
        for (file_scope, _) in index
            .visible_ancestor_scopes(file_scope)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            let scope_id = file_scope.to_scope_id(db, program_file);
            for memberdef in reachable_members(db, scope_id, names) {
                members.insert(
                    memberdef.member.name,
                    MemberDefinition {
                        ty: memberdef.member.ty,
                        first_reachable_definition: memberdef.first_reachable_definition,
                    },
                );
            }
        }
        members
    }

    /// Resolve the given import made in this file to a Type
    pub fn resolve_module_type(&self, module: Option<&str>, level: u32) -> Option<Type<'db>> {
        let module = self.resolve_module(module, level)?;
        Some(Type::module_literal(self.db, self.program_file(), module))
    }

    /// Resolve the given import made in this file to a Module
    pub fn resolve_module(&self, module: Option<&str>, level: u32) -> Option<Module<'db>> {
        let importing_file = self.file.as_importing_file(self.db);
        let module_name =
            ModuleName::from_identifier_parts(self.db, importing_file, module, level).ok()?;
        resolve_module(self.db, importing_file, &module_name)
    }

    /// Returns completions for symbols available in a `import <CURSOR>` context.
    pub fn import_completions(&self) -> Vec<Completion<'db>> {
        let resolver_environment = self.program_environment().resolver_environment(self.db);
        list_modules(self.db, resolver_environment)
            .iter()
            .copied()
            .map(|module| {
                let builtin = module.is_known(self.db, KnownModule::Builtins);
                let ty = Type::module_literal(self.db, self.program_file(), module);
                Completion {
                    name: CompactString::new(module.name(self.db).as_str()),
                    ty: Some(ty),
                    builtin,
                    is_type_check_only: false,
                }
            })
            .collect()
    }

    /// Returns completions for symbols available in a `from module import <CURSOR>` context.
    pub fn from_import_completions(&self, import: &ast::StmtImportFrom) -> Vec<Completion<'db>> {
        let module_name = match ModuleName::from_import_statement(
            self.db,
            self.file.as_importing_file(self.db),
            import,
        ) {
            Ok(module_name) => module_name,
            Err(err) => {
                tracing::debug!(
                    "Could not extract module name from `{module:?}` with level {level}: {err:?}",
                    module = import.module,
                    level = import.level,
                );
                return vec![];
            }
        };
        self.module_completions(&module_name)
    }

    /// Returns submodule-only completions for the given module.
    pub fn import_submodule_completions_for_name(
        &self,
        module_name: &ModuleName,
    ) -> Vec<Completion<'db>> {
        let Some(module) =
            resolve_module(self.db, self.file.as_importing_file(self.db), module_name)
        else {
            tracing::debug!("Could not resolve module from `{module_name:?}`");
            return vec![];
        };
        self.submodule_completions(&module)
    }

    /// Returns completions for symbols available in the given module as if
    /// it were imported by this model's `File`.
    fn module_completions(&self, module_name: &ModuleName) -> Vec<Completion<'db>> {
        let db = self.db;
        let Some(module) =
            resolve_module(self.db, self.file.as_importing_file(self.db), module_name)
        else {
            tracing::debug!("Could not resolve module from `{module_name:?}`");
            return vec![];
        };
        let ty = Type::module_literal(self.db, self.program_file(), module);
        let builtin = module.is_known(self.db, KnownModule::Builtins);

        let mut completions = vec![];
        #[expect(
            clippy::iter_over_hash_type,
            reason = "completion order is determined later by relevance ranking"
        )]
        for member in all_members(db, &self.program_environment(), ty) {
            completions.push(Completion {
                name: CompactString::new(member.name),
                ty: Some(member.ty),
                builtin,
                is_type_check_only: member.is_type_check_only,
            });
        }
        completions.extend(self.submodule_completions(&module));
        completions
    }

    /// Returns completions for submodules of the given module.
    fn submodule_completions(&self, module: &Module<'db>) -> Vec<Completion<'db>> {
        let builtin = module.is_known(self.db, KnownModule::Builtins);

        let mut completions = vec![];
        for submodule in module.all_submodules(self.db) {
            let ty = Type::module_literal(self.db, self.program_file(), *submodule);
            let base = submodule.name(self.db).last_component();
            completions.push(Completion {
                name: CompactString::new(base),
                ty: Some(ty),
                builtin,
                is_type_check_only: false,
            });
        }
        completions
    }

    /// Returns completions for symbols available in a `object.<CURSOR>` context.
    pub fn attribute_completions(&self, node: &ast::ExprAttribute) -> Vec<Completion<'db>> {
        let db = self.db;
        let Some(ty) = node.value.inferred_type(self) else {
            return Vec::new();
        };

        all_members(db, &self.program_environment(), ty)
            .into_iter()
            .map(|member| Completion {
                name: CompactString::new(member.name),
                ty: Some(member.ty),
                builtin: false,
                is_type_check_only: member.is_type_check_only,
            })
            .collect()
    }

    /// Returns completions for symbols available in the scope containing the
    /// given expression.
    ///
    /// If a scope could not be determined, then completions for the global
    /// scope of this model's `File` are returned.
    pub fn scoped_completions(&self, node: ast::AnyNodeRef<'_>) -> Vec<Completion<'db>> {
        let db = self.db;
        let program_file = self.program_file();
        let index = semantic_index(self.db, program_file);
        let Some(file_scope) = self.scope(node) else {
            return vec![];
        };
        let mut completions = vec![];
        for (file_scope, _) in index.ancestor_scopes(file_scope) {
            let scope_id = file_scope.to_scope_id(db, program_file);
            completions.extend(reachable_members(db, scope_id, MemberNames::All).map(
                |memberdef| Completion {
                    name: CompactString::new(memberdef.member.name),
                    ty: Some(memberdef.member.ty),
                    builtin: false,
                    is_type_check_only: memberdef.member.is_type_check_only,
                },
            ));
        }

        // Add implicit module globals (like `__file__`, `__name__`, etc.) with their
        // correct types. These are added before builtins so that the deduplication
        // keeps the correct types (e.g., `__file__` is `str` for the current module,
        // not `str | None`).
        completions.extend(
            all_implicit_module_globals(self.db, self.file).map(|(name, ty)| Completion {
                name: CompactString::new(name),
                ty: Some(ty),
                builtin: true,
                is_type_check_only: false,
            }),
        );

        // Project-level builtins take precedence over the standard builtins.
        let project_builtins = ModuleName::new_static("__builtins__").unwrap();
        let importing_file = self.file.as_importing_file(self.db);
        if resolve_module(self.db, importing_file, &project_builtins).is_some() {
            completions.extend(
                self.module_completions(&project_builtins)
                    .into_iter()
                    .filter(|completion| !completion.is_type_check_only)
                    .map(|mut completion| {
                        completion.builtin = true;
                        completion
                    }),
            );
        }

        // Builtins are available in all scopes.
        let builtins = KnownModule::Builtins.name();
        completions.extend(
            self.module_completions(&builtins)
                .into_iter()
                .filter(|completion| !completion.is_type_check_only),
        );

        // The above can sometimes result in duplicates. Get rid of them.
        completions.sort_by(|c1, c2| c1.name.cmp(&c2.name));
        completions.dedup_by(|c1, c2| c1.name == c2.name);

        completions
    }

    /// Returns `true` if the given class definition's name was previously
    /// bound in the same scope (i.e., the class definition is a re-assignment).
    pub fn is_class_name_reassigned(&self, class_def: &ast::StmtClassDef) -> bool {
        let index = semantic_index(self.db, self.program_file());
        let definition = index.expect_single_definition(self.db, class_def);
        let scope = definition.scope(self.db);
        let table = place_table(self.db, scope);
        let place = table.place(definition.place(self.db));
        place.as_symbol().is_some_and(Symbol::is_reassigned)
    }

    /// Returns the scope in which `node` is defined (handles string annotations).
    pub fn scope(&self, node: ast::AnyNodeRef<'_>) -> Option<FileScopeId> {
        let index = semantic_index(self.db, self.program_file());
        match self.node_in_ast(node) {
            ast::AnyNodeRef::Identifier(identifier) => index.try_expression_scope_id(identifier),

            // Nodes implementing `HasDefinition`
            ast::AnyNodeRef::StmtFunctionDef(function) => Some(
                function
                    .definition(self)
                    .scope(self.db)
                    .file_scope_id(self.db),
            ),
            ast::AnyNodeRef::StmtClassDef(class) => {
                Some(class.definition(self).scope(self.db).file_scope_id(self.db))
            }
            ast::AnyNodeRef::Parameter(parameter) => Some(
                parameter
                    .definition(self)
                    .scope(self.db)
                    .file_scope_id(self.db),
            ),
            ast::AnyNodeRef::ParameterWithDefault(parameter) => Some(
                parameter
                    .definition(self)
                    .scope(self.db)
                    .file_scope_id(self.db),
            ),
            ast::AnyNodeRef::ExceptHandlerExceptHandler(handler) => handler
                .optional_definition(self)
                .map(|definition| definition.scope(self.db).file_scope_id(self.db))
                .or_else(|| index.try_expression_scope_id(handler.type_.as_deref()?))
                .or(Some(FileScopeId::global())),
            ast::AnyNodeRef::TypeParamTypeVar(var) => {
                Some(var.definition(self).scope(self.db).file_scope_id(self.db))
            }

            // Fallback
            node => match node.as_expr_ref() {
                // If we couldn't identify a specific
                // expression that we're in, then just
                // fall back to the global scope.
                None => Some(FileScopeId::global()),
                Some(expr) => index.try_expression_scope_id(&expr),
            },
        }
    }

    /// Returns the scopes enclosing `node`, starting with the scope containing
    /// the node itself.
    ///
    /// Like [`Self::scope`], this handles nodes inside string annotations.
    pub fn ancestor_scopes(
        &self,
        node: ast::AnyNodeRef<'_>,
    ) -> impl Iterator<Item = (FileScopeId, &Scope)> + '_ {
        let index = semantic_index(self.db, self.program_file());
        self.scope(node)
            .into_iter()
            .flat_map(move |scope| index.ancestor_scopes(scope))
    }

    /// Returns the definitions that may supply the value read by this use of a name.
    ///
    /// An unbound name and a name supplied by a builtin can both have an empty list of
    /// definitions. [`DefinitionResolution::identifies_all_bindings()`] distinguishes these cases.
    ///
    /// Returns `None` if the scope is unavailable, the name is a plain assignment or deletion
    /// target, or inference skipped the name inside a string annotation.
    pub fn reaching_definitions(&self, name: &ast::ExprName) -> Option<DefinitionResolution<'db>> {
        if name.ctx.is_del() {
            return None;
        }

        let index = semantic_index(self.db, self.file);
        let expression = ast::ExprRef::Name(name);

        // Require an expression use ID to exclude plain stores. Names in parsed string annotations
        // have no use IDs, so check them after inference instead.
        if self.in_string_annotation_expr.is_none() {
            index.try_expression_use_id(expression)?;
        }

        let env = self.program_environment();
        let scope = self.scope(name.into())?.to_scope_id(self.db, self.file);
        let place_expr = PlaceExpr::from_expr_name(name);
        let scope_inference = infer_complete_scope_types(self.db, scope);

        // Exclude names in scopes that inference skipped, such as lambda bodies.
        if self.in_string_annotation_expr.is_some() {
            scope_inference.try_expression_type(expression)?;
        }

        let mode = if self.in_string_annotation_expr.is_some() {
            PlaceLoadMode::StringAnnotation
        } else if scope_inference.is_deferred_name_load(name) {
            PlaceLoadMode::Deferred
        } else {
            PlaceLoadMode::AtExpression(expression)
        };
        let resolver = PlaceLoadResolver::new(self.db, &env, index, scope, &place_expr, mode, None);

        Some(DefinitionResolution::from_resolver(self.db, resolver))
    }

    /// Returns the definitions that may supply a module global at the end of its scope.
    ///
    /// Returns `None` if the module has no file or the name has no symbol-table entry.
    pub fn definitions_for_module_global(
        &self,
        module: Module<'db>,
        name: &str,
    ) -> Option<DefinitionResolution<'db>> {
        let file = ProgramFile::new(self.db(), module.file(self.db())?, self.program());
        definitions_for_module_global(self.db(), file, name)
    }

    /// Returns the first local definition created by `covering_node`, if any.
    ///
    /// A local definition is a user-visible definition associated with `covering_node` itself, or
    /// one of its ancestors, whose focus range covers the queried node. This returns only the first
    /// match because one syntax node can represent multiple semantic definitions, for example
    /// `from module import *`. This helper is intended for classifying the local occurrence, such as
    /// deciding whether it is a binding or declaration, not for enumerating every symbol introduced
    /// by the syntax.
    pub fn first_local_definition(
        &self,
        covering_node: &CoveringNode<'_>,
    ) -> Option<Definition<'db>> {
        let index = semantic_index(self.db, self.program_file());
        let parsed = parsed_module(self.db, self.python_file()).load(self.db);
        let target_range = covering_node.node().range();

        for node in covering_node.ancestors() {
            let Some(definitions) = index.try_definitions(self.db, node) else {
                continue;
            };

            if let Some(definition) = definitions.iter().copied().find(|definition| {
                let kind = definition.kind(self.db);
                kind.is_user_visible()
                    && definition
                        .focus_range(self.db, &parsed)
                        .range()
                        .contains_range(target_range)
            }) {
                return Some(definition);
            }
        }

        None
    }

    /// Get a "safe" [`ast::AnyNodeRef`] to use for referring to the given (sub-)AST node.
    ///
    /// If we're analyzing a string annotation, it will return the string literal's node.
    /// Otherwise it will return the input.
    fn node_in_ast<'a>(&'a self, node: ast::AnyNodeRef<'a>) -> ast::AnyNodeRef<'a> {
        if let Some(string_annotation) = &self.in_string_annotation_expr {
            (&**string_annotation).into()
        } else {
            node
        }
    }

    /// Get a "safe" [`Expr`] to use for referring to the given (sub-)expression.
    ///
    /// If we're analyzing a string annotation, it will return the string literal's expression.
    /// Otherwise it will return the input.
    fn expr_in_ast<'a>(&'a self, expr: &'a Expr) -> &'a Expr {
        if let Some(string_annotation) = &self.in_string_annotation_expr {
            string_annotation
        } else {
            expr
        }
    }

    /// Get a "safe" [`ExprRef`] to use for referring to the given (sub-)expression.
    ///
    /// If we're analyzing a string annotation, it will return the string literal's expression.
    /// Otherwise it will return the input.
    fn expr_ref_in_ast<'a>(&'a self, expr: ExprRef<'a>) -> ExprRef<'a> {
        if let Some(string_annotation) = &self.in_string_annotation_expr {
            ExprRef::from(string_annotation)
        } else {
            expr
        }
    }

    /// Given a string expression, determine if it's a string annotation, and if it is,
    /// yield the parsed sub-AST and a sub-model that knows it's analyzing a sub-AST.
    ///
    /// Analysis of the sub-AST should only be done with the sub-model, or else things
    /// may return nonsense results or even panic!
    pub fn enter_string_annotation(
        &self,
        string_expr: &ExprStringLiteral,
    ) -> Option<(Parsed<ModExpression>, Self)> {
        // Ask the inference engine whether this is actually a string annotation
        let expr = ExprRef::StringLiteral(string_expr);
        let index = semantic_index(self.db, self.program_file());
        // When looking up scopes, use the expr in the top-level AST
        // (we might be trying to enter a sub-sub-AST, so this isn't silly)
        let file_scope = index.expression_scope_id(&self.expr_ref_in_ast(expr));
        let scope = file_scope.to_scope_id(self.db, self.program_file());
        // When querying whether the expr is a string annotation, we do however use the actual expr
        // (the inference engine should record this information even for sub-nodes)
        if !infer_complete_scope_types(self.db, scope).is_string_annotation(expr) {
            return None;
        }

        // Parse the sub-AST and create a semantic model that knows it's in a sub-AST
        //
        // The string_annotation will be used as the expr/node for any query that needs
        // to look up a node in the AST to prevent panics, because these sub-AST nodes
        // are not in the File's AST!
        let source = source_text(self.db, self.file());
        let string_literal = string_expr.as_single_part_string()?;
        let ast = parsed_string_annotation(source.as_str(), string_literal).ok()?;
        let model = Self {
            db: self.db,
            file: self.file,
            // Use expr_in_ast here because we might be entering a sub-sub-AST
            in_string_annotation_expr: Some(Box::new(
                self.expr_in_ast(&Expr::StringLiteral(string_expr.clone()))
                    .clone(),
            )),
        };
        Some((ast, model))
    }

    /// Returns whether `annotation` declares a PEP 613 type alias.
    pub fn is_type_alias_annotation(&self, annotation: &Expr) -> bool {
        matches!(
            annotation.inferred_type(self),
            Some(Type::SpecialForm(SpecialFormType::TypeAlias))
        )
    }

    /// Returns whether `definition` defines a PEP 613 or PEP 695 type alias.
    pub fn is_type_alias_definition(&self, definition: Definition<'db>) -> bool {
        match definition.kind(self.db) {
            DefinitionKind::TypeAlias(_) => true,
            DefinitionKind::AnnotatedAssignment(assignment) => {
                let parsed = parsed_module(self.db, definition.python_file(self.db));
                let model = Self::new(self.db, definition.program_file(self.db));
                model.is_type_alias_annotation(assignment.annotation(&parsed.load(self.db)))
            }
            _ => false,
        }
    }

    /// Returns the type qualifiers (e.g. `Final`, `ClassVar`) for a given expression,
    /// if the expression refers to a name or attribute with declared qualifiers.
    pub fn type_qualifiers(&self, expr: ExprRef<'_>) -> TypeQualifiers {
        let db = self.db;
        match expr {
            ExprRef::Name(name) => {
                let Some(definition) =
                    definition_for_name(self, name, ImportAliasResolution::ResolveAliases)
                else {
                    return TypeQualifiers::empty();
                };
                let definition_file = definition.file(self.db);
                let module = parsed_module(self.db, definition.python_file(self.db)).load(self.db);
                if !definition
                    .kind(self.db)
                    .category(definition_file.is_stub(self.db), &module)
                    .is_declaration()
                {
                    return TypeQualifiers::empty();
                }
                let Some(declared) = inferred_declaration(self.db(), definition).declared() else {
                    return TypeQualifiers::empty();
                };
                declared.qualifiers()
            }
            ExprRef::Attribute(attr) => {
                let Some(value_ty) = attr.value.inferred_type(self) else {
                    return TypeQualifiers::empty();
                };
                value_ty
                    .member_lookup_with_policy(
                        db,
                        &self.program_environment(),
                        &attr.attr.id,
                        crate::types::MemberLookupPolicy::default(),
                    )
                    .qualifiers
            }
            _ => TypeQualifiers::empty(),
        }
    }

    /// Returns completion candidates from a string's expected type and dictionary initializer.
    ///
    /// If provided, `subscript` must have `string_expr` as its complete slice.
    /// Initializer keys are suggestions, not a guarantee that a mutable dictionary still contains
    /// them or that it contains no other keys.
    pub fn expected_string_literal_completions(
        &self,
        string_expr: &ast::ExprStringLiteral,
        subscript: Option<&ast::ExprSubscript>,
    ) -> Vec<ExpectedStringLiteralCompletion<'db>> {
        struct StringLiteralCandidates;
        type StringLiteralCandidatesVisitor<'db> = CycleDetector<
            'db,
            StringLiteralCandidates,
            Type<'db>,
            Vec<ExpectedStringLiteralCompletion<'db>>,
            3,
        >;

        fn collect<'db>(
            db: &'db dyn Db,
            ty: Type<'db>,
            visitor: &StringLiteralCandidatesVisitor<'db>,
        ) -> Vec<ExpectedStringLiteralCompletion<'db>> {
            match ty {
                Type::LiteralValue(literal) => {
                    literal.as_string().map_or_default(|string_literal| {
                        let value = string_literal.value(db).to_string();
                        vec![ExpectedStringLiteralCompletion {
                            ty: Type::string_literal(db, &*value),
                            value,
                        }]
                    })
                }
                Type::Union(union) => union
                    .elements(db)
                    .iter()
                    .flat_map(|element| collect(db, *element, visitor))
                    .collect(),
                Type::Intersection(intersection) => intersection
                    .positive(db)
                    .iter()
                    .flat_map(|element| collect(db, *element, visitor))
                    .collect(),
                Type::TypeAlias(alias) => {
                    visitor.visit(db, ty, || collect(db, alias.value_type(db), visitor))
                }
                Type::Recursive(recursive) => visitor.visit(db, ty, || {
                    recursive
                        .unfold(db, &recursive.environment(db))
                        .map(|unfolded| collect(db, unfolded, visitor))
                        .unwrap_or_else(Vec::new)
                }),
                _ => Vec::new(),
            }
        }
        let db = self.db;

        let expected_ty = self.string_literal_completion_expected_type(string_expr);
        let mut candidates = expected_ty.map_or_default(|expected_ty| {
            collect(db, expected_ty, &StringLiteralCandidatesVisitor::default())
        });
        // Finite choices from the expected type take precedence. A string used as the complete
        // subscript key can fall back to initializer keys that fit any known expected type.
        if candidates.is_empty()
            && self.in_string_annotation_expr.is_none()
            && let Some(subscript) = subscript
        {
            self.dictionary_initializer_keys(
                &subscript.value,
                &mut FxHashSet::default(),
                &mut candidates,
            );
            if let Some(expected_ty) = expected_ty {
                candidates.retain(|candidate| {
                    candidate
                        .ty
                        .is_assignable_to(db, &self.program_environment(), expected_ty)
                });
            }
        }
        candidates.sort_unstable_by(|left, right| left.value.cmp(&right.value));
        candidates.dedup_by(|left, right| left.value == right.value);
        candidates
    }

    /// Returns the values the subject of `match_stmt` can take, as candidates for the pattern
    /// being typed in `case`.
    ///
    /// `alternative_index` is the position of the `|` alternative being typed when `case` has an
    /// OR pattern. Values that an earlier case, or an earlier alternative in `case`, already
    /// matches are still returned, with [`MatchCaseCompletion::already_matched`] set. An earlier
    /// case only counts if it has no guard or its guard is always true.
    pub fn match_case_completions(
        &self,
        match_stmt: &ast::StmtMatch,
        case: &ast::MatchCase,
        alternative_index: Option<usize>,
    ) -> Vec<MatchCaseCompletion<'db>> {
        let db = self.db;
        let env = self.program_environment();
        let Some(subject_ty) = match_stmt.subject.inferred_type(self) else {
            return Vec::new();
        };

        let index = semantic_index(db, self.program_file());
        let resolve_expr = &mut |expr: &ast::Expr| index.try_expression(expr).ok_or(());
        let values = match_subject_values(db, &env, subject_ty);
        let mut remaining_ty = UnionType::from_elements(db, &env, values.iter().copied());
        let typed_pattern = match (&case.pattern, alternative_index) {
            (ast::Pattern::MatchOr(pattern), Some(index)) => pattern.patterns.get(index),
            (pattern, _) => Some(pattern),
        };
        let shadowed_capture = match typed_pattern {
            Some(ast::Pattern::MatchAs(ast::PatternMatchAs {
                pattern: None,
                name: Some(name),
                ..
            })) => self
                .match_capture_outer_type(&match_stmt.subject, name)
                .map(|ty| (name.id.as_str(), ty)),
            _ => None,
        };
        let mut recovered_values = Vec::new();

        for earlier in match_stmt
            .cases
            .iter()
            .take_while(|earlier| earlier.range() != case.range())
        {
            if let Ok(pattern) = PatternPredicateKind::from_ast(&earlier.pattern, resolve_expr)
                && let Ok(guard) = earlier.guard.as_deref().map(&mut *resolve_expr).transpose()
            {
                remaining_ty = match_case_fallthrough_type(db, &env, &pattern, guard, remaining_ty);
                if let Some(capture) = shadowed_capture
                    && guard_allows_all_matches(db, guard)
                {
                    self.recover_match_value_patterns(
                        &earlier.pattern,
                        capture,
                        &env,
                        &mut recovered_values,
                    );
                }
            }
        }

        if let Some(current) = alternative_index
            && let ast::Pattern::MatchOr(match_or) = &case.pattern
        {
            for alternative in match_or.patterns.iter().take(current) {
                if let Ok(pattern) = PatternPredicateKind::from_ast(alternative, resolve_expr) {
                    remaining_ty =
                        pattern_binding_fallthrough_type(db, &env, &pattern, remaining_ty);
                    if let Some(capture) = shadowed_capture {
                        self.recover_match_value_patterns(
                            alternative,
                            capture,
                            &env,
                            &mut recovered_values,
                        );
                    }
                }
            }
        }
        let comparison_policy = (!recovered_values.is_empty()).then(|| {
            ComparisonSoundnessPolicy::from_analysis_settings(db.analysis_settings(self.file()))
        });

        values
            .into_iter()
            .map(|ty| MatchCaseCompletion {
                label: ty
                    .representation(db, &env, DisplaySettings::default())
                    .to_string(),
                ty,
                already_matched: !ty.is_subtype_of(db, &env, remaining_ty)
                    || comparison_policy.is_some_and(|policy| {
                        recovered_values.iter().any(|matched| {
                            equality_truthiness(db, &env, ty, *matched, policy)
                                == Truthiness::AlwaysTrue
                        })
                    }),
                literal_value: match ty {
                    Type::LiteralValue(literal) => literal
                        .as_string()
                        .map(|string| MatchCaseLiteralValue::String(string.value(db)))
                        .or_else(|| {
                            literal
                                .as_bytes()
                                .map(|bytes| MatchCaseLiteralValue::Bytes(bytes.value(db)))
                        }),
                    _ => None,
                },
                enum_member: enum_member_path(db, ty)
                    .map(|(file, path)| MatchCaseEnumMember { file, path }),
            })
            .collect()
    }

    /// Recover the enclosing binding hidden by the capture currently being completed.
    ///
    /// In `case C.RED | C<CURSOR>`, the unfinished `C` makes `C` local, so ordinary inference
    /// cannot resolve the earlier `C.RED`. Ignore that binding for completions, but only when
    /// there are no other local definitions or declarations of `C`.
    fn match_capture_outer_type(
        &self,
        subject: &ast::Expr,
        capture: &ast::Identifier,
    ) -> Option<Type<'db>> {
        let db = self.db;
        let index = semantic_index(db, self.program_file());
        let scope = self.scope(subject.into())?;
        let table = index.place_table(scope);
        let symbol = table.symbol_id(capture.id.as_str())?;
        if table.symbol(symbol).is_declared() || table.symbol(symbol).has_scope_declaration() {
            return None;
        }
        let module = parsed_module(db, self.program_file().python_file(db)).load(db);
        let mut definitions = index
            .use_def_map(db, scope)
            .reachable_symbol_bindings(symbol)
            .filter_map(|binding| binding.binding.definition());
        let definition = definitions.next()?;
        if definition.kind(db).target_range(&module) != capture.range()
            || definitions
                .any(|definition| definition.kind(db).target_range(&module) != capture.range())
        {
            return None;
        }
        for (outer, _) in index.visible_ancestor_scopes(scope).skip(1) {
            if index
                .place_table(outer)
                .symbol_by_name(capture.id.as_str())
                .is_some_and(Symbol::is_local)
            {
                return reachable_members(
                    db,
                    outer.to_scope_id(db, self.program_file()),
                    MemberNames::Only(&[capture.id.as_str()]),
                )
                .next()
                .map(|member| member.member.ty);
            }
        }
        None
    }

    fn recover_match_value_patterns(
        &self,
        pattern: &ast::Pattern,
        capture: (&str, Type<'db>),
        env: &ProgramEnvironment<'db>,
        values: &mut Vec<Type<'db>>,
    ) {
        fn resolve<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            expr: &ast::Expr,
            capture: (&str, Type<'db>),
        ) -> Option<Type<'db>> {
            match expr {
                ast::Expr::Name(name) if name.id == capture.0 => Some(capture.1),
                ast::Expr::Attribute(attribute) => resolve(db, env, &attribute.value, capture)?
                    .member_lookup_with_policy(
                        db,
                        env,
                        attribute.attr.as_str(),
                        MemberLookupPolicy::default(),
                    )
                    .place
                    .ignore_possibly_undefined(),
                _ => None,
            }
        }

        match pattern {
            ast::Pattern::MatchValue(pattern) => {
                if let Some(ty) = resolve(self.db, env, &pattern.value, capture) {
                    values.push(ty);
                }
            }
            ast::Pattern::MatchOr(pattern) => {
                for alternative in &pattern.patterns {
                    self.recover_match_value_patterns(alternative, capture, env, values);
                }
            }
            ast::Pattern::MatchAs(ast::PatternMatchAs {
                pattern: Some(pattern),
                ..
            }) => self.recover_match_value_patterns(pattern, capture, env, values),
            _ => {}
        }
    }

    /// Appends literal string keys from dictionary initializers that can reach `receiver`.
    ///
    /// Follows reaching definitions, aliases, `from` imports, and nested dictionary lookups,
    /// ignoring unreachable or discarded assignments. The caller's `visited` set breaks
    /// definition cycles. The caller filters candidates against the expected type, sorts them,
    /// and removes duplicates.
    fn dictionary_initializer_keys(
        &self,
        receiver: &ast::Expr,
        visited: &mut FxHashSet<Definition<'db>>,
        candidates: &mut Vec<ExpectedStringLiteralCompletion<'db>>,
    ) {
        if let ast::Expr::Dict(dict) = receiver {
            candidates.extend(dict.items.iter().filter_map(|item| {
                let ast::Expr::StringLiteral(key) = item.key.as_ref()? else {
                    return None;
                };
                let value = key.value.to_string();
                Some(ExpectedStringLiteralCompletion {
                    ty: Type::string_literal(self.db, value.as_str()),
                    value,
                })
            }));
            return;
        }

        let mut definitions = self.definitions_for_dictionary_key_completion(receiver);
        while let Some(definition) = definitions.pop() {
            if !visited.insert(definition) {
                continue;
            }
            let kind = definition.kind(self.db);
            if kind.is_import() {
                self.extend_imported_definitions(definition, &mut definitions);
                continue;
            }
            let file = definition.program_file(self.db);
            let module = parsed_module(self.db, file.python_file(self.db)).load(self.db);
            let value = match kind {
                DefinitionKind::Assignment(assignment) => assignment
                    .unpack()
                    .is_none()
                    .then(|| assignment.value(&module)),
                DefinitionKind::AnnotatedAssignment(assignment) => assignment.value(&module),
                DefinitionKind::DictKeyAssignment(assignment) => Some(assignment.value(&module)),
                _ => None,
            };
            if let Some(value) = value
                && !infer_definition_types(self.db, definition).discards_dict_key_assignments()
                && !is_discarded_dict_key_assignment(self.db, definition)
            {
                Self::new(self.db, file).dictionary_initializer_keys(value, visited, candidates);
            }
        }
    }

    /// Returns definitions that may supply `receiver`'s value for dictionary key completion.
    ///
    /// Names use [`Self::reaching_definitions()`], including any definitions it finds when
    /// resolution is incomplete.
    /// Other tracked places use the bindings recorded at their use site.
    fn definitions_for_dictionary_key_completion(
        &self,
        receiver: &ast::Expr,
    ) -> Vec<Definition<'db>> {
        if let ast::Expr::Name(name) = receiver {
            return self
                .reaching_definitions(name)
                .map_or_default(|resolution| resolution.definitions().to_vec());
        }

        let index = semantic_index(self.db, self.file);
        let Some(scope) = index.try_expression_scope_id(receiver) else {
            return Vec::new();
        };
        let Some(use_id) = index.try_expression_use_id(receiver.into()) else {
            return Vec::new();
        };
        DefinitionResolution::from_bindings(
            self.db,
            index.use_def_map(self.db, scope).bindings_at_use(use_id),
        )
        .definitions()
        .to_vec()
    }

    /// Appends the reachable bindings of a `from` import's symbol in its target module.
    ///
    /// Follows one import at a time so an overwritten re-export cannot contribute keys.
    fn extend_imported_definitions(
        &self,
        definition: Definition<'db>,
        definitions: &mut Vec<Definition<'db>>,
    ) {
        let file = definition.program_file(self.db);
        let kind = definition.kind(self.db);
        let module = parsed_module(self.db, file.python_file(self.db)).load(self.db);
        let (import, name) = match &kind {
            DefinitionKind::ImportFrom(import) => {
                (import.import(&module), import.alias(&module).name.as_str())
            }
            DefinitionKind::StarImport(import) => {
                let Some(symbol) = semantic_index(self.db, file)
                    .place_table(definition.file_scope(self.db))
                    .place(definition.place(self.db))
                    .as_symbol()
                else {
                    return;
                };
                (import.import(&module), symbol.name().as_str())
            }
            _ => return,
        };
        let env = ProgramEnvironment::from_file(file);
        let importing_file =
            ImportingFile::File(file.file(self.db), env.resolver_environment(self.db));
        let Some(target_file) = resolve_module_for_import_from(self.db, importing_file, import)
            .and_then(|module| module.file(self.db))
        else {
            return;
        };
        let target_file = ProgramFile::new(self.db, target_file, env.program(self.db));
        let index = semantic_index(self.db, target_file);
        let Some(id) = index.place_table(FileScopeId::global()).symbol_id(name) else {
            return;
        };
        let resolution = DefinitionResolution::from_bindings(
            self.db,
            index
                .use_def_map(self.db, FileScopeId::global())
                .end_of_scope_symbol_bindings(id),
        );
        definitions.extend_from_slice(resolution.definitions());
    }

    fn string_literal_completion_expected_type(
        &self,
        string_expr: &ast::ExprStringLiteral,
    ) -> Option<Type<'db>> {
        let expr = ast::ExprRef::from(string_expr);
        let index = semantic_index(self.db, self.program_file());
        let file_scope = index.try_expression_scope_id(&self.expr_ref_in_ast(expr))?;
        let scope = file_scope.to_scope_id(self.db, self.program_file());

        infer_complete_scope_types(self.db, scope).try_expected_type(expr)
    }
}

/// The type and definition of a symbol.
#[derive(Clone, Debug)]
pub(crate) struct MemberDefinition<'db> {
    pub(crate) ty: Type<'db>,
    pub(crate) first_reachable_definition: Definition<'db>,
}

/// A classification of symbol names.
///
/// The ordering here is used for sorting completions.
///
/// This sorts "normal" names first, then dunder names and finally
/// single-underscore names. This matches the order of the variants defined for
/// this enum, which is in turn picked up by the derived trait implementation
/// for `Ord`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum NameKind {
    Normal,
    Dunder,
    Sunder,
}

impl NameKind {
    pub fn classify(name: &str) -> NameKind {
        // Dunder needs a prefix and suffix double underscore.
        // When there's only a prefix double underscore, this
        // results in explicit name mangling. We let that be
        // classified as-if they were single underscore names.
        //
        // Ref: <https://docs.python.org/3/reference/lexical_analysis.html#reserved-classes-of-identifiers>
        if name.starts_with("__") && name.ends_with("__") {
            NameKind::Dunder
        } else if name.starts_with('_') {
            NameKind::Sunder
        } else {
            NameKind::Normal
        }
    }
}

/// A suggestion for code completion.
#[derive(Clone, Debug)]
pub struct Completion<'db> {
    /// The label shown to the user for this suggestion.
    pub name: CompactString,
    /// The type of this completion, if available.
    ///
    /// Generally speaking, this is always available
    /// *unless* this was a completion corresponding to
    /// an unimported symbol. In that case, computing the
    /// type of all such symbols could be quite expensive.
    pub ty: Option<Type<'db>>,
    /// Whether this suggestion came from builtins or not.
    ///
    /// At time of writing (2025-06-26), this information
    /// doesn't make it into the LSP response. Instead, we
    /// use it mainly in tests so that we can write less
    /// noisy tests.
    pub builtin: bool,
    /// Whether this symbol is known to exist only for type checking and should
    /// be ranked below runtime values.
    pub is_type_check_only: bool,
}

#[derive(Clone, Debug)]
pub struct ExpectedStringLiteralCompletion<'db> {
    pub value: String,
    pub ty: Type<'db>,
}

/// A value offered as a `case` pattern in a `match` statement.
#[derive(Clone, Debug)]
pub struct MatchCaseCompletion<'db> {
    /// The pattern text, such as `Color.GREEN`, `"ok"` or `None`.
    pub label: String,
    /// The type of the value, such as `Literal[Color.GREEN]`.
    pub ty: Type<'db>,
    /// Whether an earlier case, or an earlier alternative in the same case, already matches
    /// this value.
    pub already_matched: bool,
    /// The contents of a string or bytes value, such as `ok` for `"ok"`. Completions inside a
    /// string literal (`case "<CURSOR>"`) insert these contents, escaped for the literal's quotes,
    /// instead of the label.
    pub literal_value: Option<MatchCaseLiteralValue<'db>>,
    /// Where the value's enum class is defined, when the value is an enum member. The label
    /// uses the class's bare name, so completions use this to reach the member from a scope or
    /// file where that name isn't bound, such as through an import.
    pub enum_member: Option<MatchCaseEnumMember<'db>>,
}

/// The contents of a string or bytes value offered as a `case` pattern.
#[derive(Clone, Copy, Debug)]
pub enum MatchCaseLiteralValue<'db> {
    String(&'db str),
    Bytes(&'db [u8]),
}

/// Where an enum member offered as a `case` pattern is defined.
#[derive(Clone, Debug)]
pub struct MatchCaseEnumMember<'db> {
    /// The file that defines the enum class.
    pub file: ProgramFile<'db>,
    /// The names that reach the member from that file's global scope, such as
    /// `["Color", "RED"]`, or `["Outer", "Color", "RED"]` for a class nested in `Outer`.
    pub path: Vec<Name>,
}

pub trait HasType {
    /// Returns the inferred type of `self`.
    ///
    /// ## Panics
    /// May panic if `self` is from another file than `model`.
    fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>>;
}

pub trait HasDefinition {
    /// Returns the definition of `self`.
    ///
    /// ## Panics
    /// May panic if `self` is from another file than `model`.
    fn definition<'db>(&self, model: &SemanticModel<'db>) -> Definition<'db>;
}

trait HasOptionalDefinition {
    /// Returns the definition of `self`, if it has one.
    ///
    /// ## Panics
    /// May panic if `self` is from another file than `model`.
    fn optional_definition<'db>(&self, model: &SemanticModel<'db>) -> Option<Definition<'db>>;
}

impl HasType for ast::ExprRef<'_> {
    fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
        let file = model.program_file();
        let index = semantic_index(model.db, file);
        // TODO(#1637): semantic tokens is making this crash even with
        // `try_expr_ref_in_ast` guarding this, for now just use `try_expression_scope_id`.
        // The problematic input is `x: "float` (with a dangling quote). I imagine the issue
        // is we're too eagerly setting `is_string_annotation` in inference.
        let file_scope = index.try_expression_scope_id(&model.expr_ref_in_ast(*self))?;
        let scope = file_scope.to_scope_id(model.db, file);

        infer_complete_scope_types(model.db, scope).try_expression_type(*self)
    }
}

macro_rules! impl_expression_has_type {
    ($ty: ty) => {
        impl HasType for $ty {
            #[inline]
            fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
                let expression_ref = ExprRef::from(self);
                expression_ref.inferred_type(model)
            }
        }
    };
}

impl_expression_has_type!(ast::ExprBoolOp);
impl_expression_has_type!(ast::ExprNamed);
impl_expression_has_type!(ast::ExprBinOp);
impl_expression_has_type!(ast::ExprUnaryOp);
impl_expression_has_type!(ast::ExprLambda);
impl_expression_has_type!(ast::ExprIf);
impl_expression_has_type!(ast::ExprDict);
impl_expression_has_type!(ast::ExprSet);
impl_expression_has_type!(ast::ExprListComp);
impl_expression_has_type!(ast::ExprSetComp);
impl_expression_has_type!(ast::ExprDictComp);
impl_expression_has_type!(ast::ExprGenerator);
impl_expression_has_type!(ast::ExprAwait);
impl_expression_has_type!(ast::ExprYield);
impl_expression_has_type!(ast::ExprYieldFrom);
impl_expression_has_type!(ast::ExprCompare);
impl_expression_has_type!(ast::ExprCall);
impl_expression_has_type!(ast::ExprFString);
impl_expression_has_type!(ast::ExprTString);
impl_expression_has_type!(ast::ExprStringLiteral);
impl_expression_has_type!(ast::ExprBytesLiteral);
impl_expression_has_type!(ast::ExprNumberLiteral);
impl_expression_has_type!(ast::ExprBooleanLiteral);
impl_expression_has_type!(ast::ExprNoneLiteral);
impl_expression_has_type!(ast::ExprEllipsisLiteral);
impl_expression_has_type!(ast::ExprAttribute);
impl_expression_has_type!(ast::ExprSubscript);
impl_expression_has_type!(ast::ExprStarred);
impl_expression_has_type!(ast::ExprName);
impl_expression_has_type!(ast::ExprList);
impl_expression_has_type!(ast::ExprTuple);
impl_expression_has_type!(ast::ExprSlice);
impl_expression_has_type!(ast::ExprIpyEscapeCommand);

impl HasType for ast::Expr {
    fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
        match self {
            Expr::BoolOp(inner) => inner.inferred_type(model),
            Expr::Named(inner) => inner.inferred_type(model),
            Expr::BinOp(inner) => inner.inferred_type(model),
            Expr::UnaryOp(inner) => inner.inferred_type(model),
            Expr::Lambda(inner) => inner.inferred_type(model),
            Expr::If(inner) => inner.inferred_type(model),
            Expr::Dict(inner) => inner.inferred_type(model),
            Expr::Set(inner) => inner.inferred_type(model),
            Expr::ListComp(inner) => inner.inferred_type(model),
            Expr::SetComp(inner) => inner.inferred_type(model),
            Expr::DictComp(inner) => inner.inferred_type(model),
            Expr::Generator(inner) => inner.inferred_type(model),
            Expr::Await(inner) => inner.inferred_type(model),
            Expr::Yield(inner) => inner.inferred_type(model),
            Expr::YieldFrom(inner) => inner.inferred_type(model),
            Expr::Compare(inner) => inner.inferred_type(model),
            Expr::Call(inner) => inner.inferred_type(model),
            Expr::FString(inner) => inner.inferred_type(model),
            Expr::TString(inner) => inner.inferred_type(model),
            Expr::StringLiteral(inner) => inner.inferred_type(model),
            Expr::BytesLiteral(inner) => inner.inferred_type(model),
            Expr::NumberLiteral(inner) => inner.inferred_type(model),
            Expr::BooleanLiteral(inner) => inner.inferred_type(model),
            Expr::NoneLiteral(inner) => inner.inferred_type(model),
            Expr::EllipsisLiteral(inner) => inner.inferred_type(model),
            Expr::Attribute(inner) => inner.inferred_type(model),
            Expr::Subscript(inner) => inner.inferred_type(model),
            Expr::Starred(inner) => inner.inferred_type(model),
            Expr::Name(inner) => inner.inferred_type(model),
            Expr::List(inner) => inner.inferred_type(model),
            Expr::Tuple(inner) => inner.inferred_type(model),
            Expr::Slice(inner) => inner.inferred_type(model),
            Expr::IpyEscapeCommand(inner) => inner.inferred_type(model),
        }
    }
}

macro_rules! impl_binding_has_ty_def {
    ($ty: ty) => {
        impl HasDefinition for $ty {
            #[inline]
            fn definition<'db>(&self, model: &SemanticModel<'db>) -> Definition<'db> {
                let index = semantic_index(model.db, model.program_file());
                index.expect_single_definition(model.db, self)
            }
        }

        impl HasType for $ty {
            #[inline]
            fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
                let binding = HasDefinition::definition(self, model);
                Some(binding_type(model.db(), binding))
            }
        }
    };
}

impl_binding_has_ty_def!(ast::StmtFunctionDef);
impl_binding_has_ty_def!(ast::StmtClassDef);
impl_binding_has_ty_def!(ast::Parameter);
impl_binding_has_ty_def!(ast::ParameterWithDefault);
impl_binding_has_ty_def!(ast::TypeParamTypeVar);
impl_binding_has_ty_def!(ast::TypeParamParamSpec);
impl_binding_has_ty_def!(ast::TypeParamTypeVarTuple);
impl_binding_has_ty_def!(ast::StmtTypeAlias);

impl HasType for ast::Alias {
    fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
        if &self.name == "*" {
            return Some(Type::Never);
        }
        let index = semantic_index(model.db, model.program_file());
        Some(binding_type(
            model.db(),
            index.expect_single_definition(model.db, self),
        ))
    }
}

impl HasOptionalDefinition for ast::ExceptHandlerExceptHandler {
    fn optional_definition<'db>(&self, model: &SemanticModel<'db>) -> Option<Definition<'db>> {
        self.name.as_ref()?;

        let index = semantic_index(model.db, model.program_file());
        Some(index.expect_single_definition(model.db, self))
    }
}

impl HasType for ast::ExceptHandlerExceptHandler {
    fn inferred_type<'db>(&self, model: &SemanticModel<'db>) -> Option<Type<'db>> {
        let definition = self.optional_definition(model)?;
        Some(binding_type(model.db(), definition))
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use crate::db::tests::TestDbBuilder;
    use crate::{DefinitionResolution, HasType, SemanticModel};
    use insta::assert_snapshot;
    use ruff_db::files::system_path_to_file;
    use ruff_db::parsed::parsed_module;
    use ruff_python_ast as ast;
    use ruff_python_ast::visitor::{Visitor, walk_expr};
    use ruff_python_trivia::textwrap::dedent;
    use ruff_source_file::LineIndex;
    use ruff_text_size::{Ranged, TextRange};
    use ty_python_core::ProgramFile;

    #[test]
    fn function_type() -> anyhow::Result<()> {
        let db = TestDbBuilder::new()
            .with_file("/src/foo.py", "def test(): pass")
            .build()?;

        let foo = system_path_to_file(&db, "/src/foo.py").unwrap();

        let foo = ProgramFile::new(&db, foo, db.program_environment().program(&db));
        let ast = parsed_module(&db, foo.python_file(&db)).load(&db);

        let function = ast.suite()[0].as_function_def_stmt().unwrap();
        let model = SemanticModel::new(&db, foo);
        let ty = function.inferred_type(&model).unwrap();

        assert!(ty.is_function_literal());

        Ok(())
    }

    #[test]
    fn class_type() -> anyhow::Result<()> {
        let db = TestDbBuilder::new()
            .with_file("/src/foo.py", "class Test: pass")
            .build()?;

        let foo = system_path_to_file(&db, "/src/foo.py").unwrap();

        let foo = ProgramFile::new(&db, foo, db.program_environment().program(&db));
        let ast = parsed_module(&db, foo.python_file(&db)).load(&db);

        let class = ast.suite()[0].as_class_def_stmt().unwrap();
        let model = SemanticModel::new(&db, foo);
        let ty = class.inferred_type(&model).unwrap();

        assert!(ty.is_class_literal());

        Ok(())
    }

    #[test]
    fn alias_type() -> anyhow::Result<()> {
        let db = TestDbBuilder::new()
            .with_file("/src/foo.py", "class Test: pass")
            .with_file("/src/bar.py", "from foo import Test")
            .build()?;

        let bar = system_path_to_file(&db, "/src/bar.py").unwrap();

        let bar = ProgramFile::new(&db, bar, db.program_environment().program(&db));
        let ast = parsed_module(&db, bar.python_file(&db)).load(&db);

        let import = ast.suite()[0].as_import_from_stmt().unwrap();
        let alias = &import.names[0];
        let model = SemanticModel::new(&db, bar);
        let ty = alias.inferred_type(&model).unwrap();

        assert!(ty.is_class_literal());

        Ok(())
    }

    #[test]
    fn reaching_definitions_follow_statement_order() {
        let source = "
            value = 0
            def function(condition):
                value
                if condition:
                    value = 1
                value
                value = 2
                value
            ";

        assert_snapshot!(render_reaching_definitions(source, "value", "/src/test.py", None), @"
        1 | value = 0
        2 | def function(condition):
        3 |     value
          |     ^^^^^ -> <none>
        4 |     if condition:
        5 |         value = 1
        6 |     value
          |     ^^^^^ -> value = 1 (line 5)
        7 |     value = 2
        8 |     value
          |     ^^^^^ -> value = 2 (line 7)
        ");
    }

    #[test]
    fn reaching_definitions_distinguish_reads_from_deletion_targets() {
        let source = "
            value = 1
            value += 1
            del value
            ";

        assert_snapshot!(render_name_resolutions(source, "/src/test.py", None, |name| name.id == "value"), @"
        1 | value = 1
          | ^^^^^ -> <no resolution>
        2 | value += 1
          | ^^^^^ -> value = 1 (line 1)
        3 | del value
          |     ^^^^^ -> <no resolution>
        ");
    }

    #[test]
    fn reaching_definitions_distinguish_eager_and_deferred_uses() {
        let source = "
            from __future__ import annotations
            from typing import Annotated

            def tagged(tag):
                return lambda function: function

            label = 'first'

            @tagged(label)
            def function(argument: Annotated[str, label] = label):
                return [label for label in (label,)]
            label = 'second'
            ";

        assert_snapshot!(render_reaching_definitions(source, "label", "/src/test.py", None), @"
         1 | from __future__ import annotations
         2 | from typing import Annotated
         3 |
         4 | def tagged(tag):
         5 |     return lambda function: function
         6 |
         7 | label = 'first'
         8 |
         9 | @tagged(label)
           |         ^^^^^ -> label = 'first' (line 7)
        10 | def function(argument: Annotated[str, label] = label):
           |                                       ^^^^^ -> label = 'first' (line 7), label = 'second' (line 12)
           |                                                ^^^^^ -> label = 'first' (line 7)
        11 |     return [label for label in (label,)]
           |             ^^^^^ -> label (line 11)
           |                                 ^^^^^ -> label = 'first' (line 7), label = 'second' (line 12)
        12 | label = 'second'
        ");
    }

    #[test]
    fn reaching_definitions_preserve_deferred_uses_in_function_decorators() {
        let source = "
            def register(cls): ...

            @register(list[Item])
            def handle_items(items): ...

            class Item: ...
            ";

        assert_snapshot!(render_reaching_definitions(source, "Item", "/src/test.pyi", None), @"
        1 | def register(cls): ...
        2 |
        3 | @register(list[Item])
          |                ^^^^ -> class Item: ... (line 6)
        4 | def handle_items(items): ...
        5 |
        6 | class Item: ...
        ");
    }

    #[test]
    fn reaching_definitions_follow_type_dependent_deferredness() {
        let source = "
            from builtins import list as Marker

            Marker[Later]

            class Later: ...
            ";

        assert_snapshot!(render_reaching_definitions(source, "Later", "/src/test.pyi", None), @"
        1 | from builtins import list as Marker
        2 |
        3 | Marker[Later]
          |        ^^^^^ -> class Later: ... (line 5)
        4 |
        5 | class Later: ...
        ");

        let source = "
            Marker: dict[object, object]

            Marker[Later]

            class Later: ...
            ";

        assert_snapshot!(render_reaching_definitions(source, "Later", "/src/test.pyi", None), @"
        1 | Marker: dict[object, object]
        2 |
        3 | Marker[Later]
          |        ^^^^^ -> <none>
        4 |
        5 | class Later: ...
        ");
    }

    #[test]
    fn string_annotations_resolve_forward_references() {
        let source = "
            item: \"Value\"
            class Value: ...
            ";

        assert_snapshot!(render_reaching_definitions(source, "Value", "/src/test.py", None), @r#"
        1 | item: "Value"
          |        ^^^^^ -> class Value: ... (line 2)
        2 | class Value: ...
        "#);
    }

    #[test]
    fn reaching_definitions_skip_unsupported_scopes_in_string_annotations() {
        // Lambdas and comprehensions inside string annotations have no indexed scopes. Resolving
        // names in their bodies against the enclosing scope could return unrelated bindings.
        let source = "
            from typing import Annotated

            tag = 'module'
            plain: \"Annotated[int, tag]\"
            function: \"Annotated[int, lambda tag=tag: tag]\"
            items: \"Annotated[int, [tag for tag in (tag,)]]\"
            ";

        assert_snapshot!(render_reaching_definitions(source, "tag", "/src/test.py", None), @r#"
        1 | from typing import Annotated
        2 |
        3 | tag = 'module'
        4 | plain: "Annotated[int, tag]"
          |                        ^^^ -> tag = 'module' (line 3)
        5 | function: "Annotated[int, lambda tag=tag: tag]"
          |                                      ^^^ -> tag = 'module' (line 3)
          |                                           ^^^ -> <no resolution>
        6 | items: "Annotated[int, [tag for tag in (tag,)]]"
          |                         ^^^ -> <no resolution>
          |                                         ^^^ -> tag = 'module' (line 3)
        "#);
    }

    #[test]
    fn class_scope_loads_resolve_local_and_enclosing_definitions() {
        let source = "
            value = 1
            class C:
                if condition:
                    value = 2
                result = value
                value = 3
                definite = value
            ";

        assert_snapshot!(render_reaching_definitions(source, "value", "/src/test.py", None), @"
        1 | value = 1
        2 | class C:
        3 |     if condition:
        4 |         value = 2
        5 |     result = value
          |              ^^^^^ -> value = 2 (line 4), value = 1 (line 1)
        6 |     value = 3
        7 |     definite = value
          |                ^^^^^ -> value = 3 (line 6)
        ");
    }

    #[test]
    fn scope_declarations_are_reported_when_crossed() {
        let source = "
            value = 1
            def with_global():
                global value
                return value
            value = 2

            def outer():
                value = 3
                def with_nonlocal():
                    nonlocal value
                    return value
                def without_nonlocal():
                    return value

            def eager_outer():
                value = 4
                def intermediate():
                    nonlocal value
                    value = 5
                    class Eager:
                        result = value
            ";

        let detail = Some(ResolutionDetail::CrossesScopeDeclaration);
        assert_snapshot!(render_reaching_definitions(source, "value", "/src/test.py", detail), @"
         1 | value = 1
         2 | def with_global():
         3 |     global value
         4 |     return value
           |            ^^^^^ -> value = 1 (line 1), value = 2 (line 5)
           | crosses_scope_declaration: true
         5 | value = 2
         6 |
         7 | def outer():
         8 |     value = 3
         9 |     def with_nonlocal():
        10 |         nonlocal value
        11 |         return value
           |                ^^^^^ -> value = 3 (line 8)
           | crosses_scope_declaration: true
        12 |     def without_nonlocal():
        13 |         return value
           |                ^^^^^ -> value = 3 (line 8)
           | crosses_scope_declaration: false
        14 |
        15 | def eager_outer():
        16 |     value = 4
        17 |     def intermediate():
        18 |         nonlocal value
        19 |         value = 5
        20 |         class Eager:
        21 |             result = value
           |                      ^^^^^ -> value = 5 (line 19)
           | crosses_scope_declaration: true
        ");
    }

    #[test]
    fn annotation_only_values_prevent_identifying_all_bindings() {
        let source = "
            widget: int

            def read():
                return widget
            ";

        let detail = Some(ResolutionDetail::IdentifiesAllBindings);
        assert_snapshot!(render_reaching_definitions(source, "widget", "/src/test.py", detail), @"
        1 | widget: int
        2 |
        3 | def read():
        4 |     return widget
          |            ^^^^^^ -> <none>
          | identifies_all_bindings: false
        ");
    }

    #[test]
    fn unreachable_reads_identify_all_bindings() {
        let source = "
            def unreachable():
                widget = 1
                return
                widget
            ";

        let detail = Some(ResolutionDetail::IdentifiesAllBindings);
        assert_snapshot!(render_reaching_definitions(source, "widget", "/src/test.py", detail), @"
        1 | def unreachable():
        2 |     widget = 1
        3 |     return
        4 |     widget
          |     ^^^^^^ -> <none>
          | identifies_all_bindings: true
        ");
    }

    #[test]
    fn comprehension_forwarding_preserves_written_scope_declarations() {
        let source = "
            [seen for item in [1] if (seen := item)]

            def local():
                return [seen for item in [1] if (seen := item)]

            def explicit_global():
                global seen
                return [seen for item in [1] if (seen := item)]
            ";

        let detail = Some(ResolutionDetail::CrossesScopeDeclaration);
        assert_snapshot!(render_reaching_definitions(source, "seen", "/src/test.py", detail), @"
        1 | [seen for item in [1] if (seen := item)]
          |  ^^^^ -> seen := item (line 1)
          | crosses_scope_declaration: false
        2 |
        3 | def local():
        4 |     return [seen for item in [1] if (seen := item)]
          |             ^^^^ -> seen := item (line 4)
          | crosses_scope_declaration: false
        5 |
        6 | def explicit_global():
        7 |     global seen
        8 |     return [seen for item in [1] if (seen := item)]
          |             ^^^^ -> seen := item (line 8)
          | crosses_scope_declaration: true
        ");
    }

    #[test]
    fn builtin_fallbacks_prevent_identifying_all_bindings() {
        let source = "
            len
            if condition:
                len = 1
            len
            len = 2
            len
            ";

        let detail = Some(ResolutionDetail::IdentifiesAllBindings);
        assert_snapshot!(render_reaching_definitions(source, "len", "/src/test.py", detail), @"
        1 | len
          | ^^^ -> <none>
          | identifies_all_bindings: false
        2 | if condition:
        3 |     len = 1
        4 | len
          | ^^^ -> len = 1 (line 3)
          | identifies_all_bindings: false
        5 | len = 2
        6 | len
          | ^^^ -> len = 2 (line 5)
          | identifies_all_bindings: true
        ");
    }

    #[test]
    fn reaching_definitions_expand_loop_headers() {
        let source = "
            value = 1
            while outer():
                value
                while inner():
                    value = 2
            ";

        let detail = Some(ResolutionDetail::IdentifiesAllBindings);
        assert_snapshot!(render_reaching_definitions(source, "value", "/src/test.py", detail), @"
        1 | value = 1
        2 | while outer():
        3 |     value
          |     ^^^^^ -> value = 1 (line 1), value = 2 (line 5)
          | identifies_all_bindings: true
        4 |     while inner():
        5 |         value = 2
        ");
    }

    #[test]
    fn loop_deletions_preserve_builtin_fallbacks() {
        let source = "
            len = 1
            while condition:
                len
                len = 2
                if condition:
                    del len
            ";

        let detail = Some(ResolutionDetail::IdentifiesAllBindings);
        assert_snapshot!(render_reaching_definitions(source, "len", "/src/test.py", detail), @"
        1 | len = 1
        2 | while condition:
        3 |     len
          |     ^^^ -> len = 1 (line 1), len = 2 (line 4)
          | identifies_all_bindings: false
        4 |     len = 2
        5 |     if condition:
        6 |         del len
        ");
    }

    #[derive(Clone, Copy)]
    enum ResolutionDetail {
        CrossesScopeDeclaration,
        IdentifiesAllBindings,
    }

    /// Annotates reads of `name`, including those in parsed string annotations.
    #[track_caller]
    fn render_reaching_definitions(
        source: &str,
        name: &str,
        path: &str,
        detail: Option<ResolutionDetail>,
    ) -> String {
        render_name_resolutions(source, path, detail, |node| {
            node.id == name && node.ctx.is_load()
        })
    }

    /// Annotates matching names, including those in parsed string annotations.
    #[track_caller]
    fn render_name_resolutions(
        source: &str,
        path: &str,
        detail: Option<ResolutionDetail>,
        include_name: impl Fn(&ast::ExprName) -> bool,
    ) -> String {
        let source = dedent(source);
        let source = source.trim();
        let db = TestDbBuilder::new()
            .with_file(path, source)
            .build()
            .expect("valid semantic model test database");
        let file = system_path_to_file(&db, path).expect("test file exists");
        let file = ProgramFile::new(&db, file, db.program_environment().program(&db));
        let module = parsed_module(&db, file.python_file(&db)).load(&db);
        let mut names = NameResolutions {
            model: SemanticModel::new(&db, file),
            include_name: &include_name,
            resolutions: Vec::new(),
        };
        names.visit_body(module.suite());
        names.resolutions.sort_by_key(|(range, _)| range.start());
        let line_index = LineIndex::from_source_text(source);

        // Formatting into a String cannot fail.
        let mut output = String::new();
        for (line_number, line) in source.lines().enumerate() {
            let space = if line.is_empty() { "" } else { " " };
            let _ = writeln!(output, "{:>2} |{space}{line}", line_number + 1);
            for (range, resolution) in &names.resolutions {
                if line_index.line_index(range.start()).get() != line_number + 1 {
                    continue;
                }

                let start = line_index.line_column(range.start(), source).column;
                let end = line_index.line_column(range.end(), source).column;
                let indent = " ".repeat(start.to_zero_indexed());
                let marker = "^".repeat(end.get() - start.get());
                let _ = write!(output, "   | {indent}{marker} -> ");
                let Some(resolution) = resolution else {
                    output.push_str("<no resolution>\n");
                    continue;
                };

                if resolution.definitions().is_empty() {
                    output.push_str("<none>");
                }
                for (index, definition) in resolution.definitions().iter().enumerate() {
                    if index > 0 {
                        output.push_str(", ");
                    }
                    let definition = definition.full_range(&db, &module).range();
                    // Keep multiline definitions on one line.
                    let first_line = source[definition].lines().next().unwrap_or_default();
                    let _ = write!(
                        output,
                        "{} (line {})",
                        first_line,
                        line_index.line_index(definition.start())
                    );
                }
                output.push('\n');
                if let Some(detail) = detail {
                    let (label, value) = match detail {
                        ResolutionDetail::CrossesScopeDeclaration => (
                            "crosses_scope_declaration",
                            resolution.crosses_scope_declaration(),
                        ),
                        ResolutionDetail::IdentifiesAllBindings => (
                            "identifies_all_bindings",
                            resolution.identifies_all_bindings(),
                        ),
                    };
                    let _ = writeln!(output, "   | {label}: {value}");
                }
            }
        }

        output
    }

    struct NameResolutions<'db, 'filter> {
        model: SemanticModel<'db>,
        include_name: &'filter dyn Fn(&ast::ExprName) -> bool,
        resolutions: Vec<(TextRange, Option<DefinitionResolution<'db>>)>,
    }

    impl<'ast> Visitor<'ast> for NameResolutions<'_, '_> {
        fn visit_expr(&mut self, expression: &'ast ast::Expr) {
            if let ast::Expr::Name(name) = expression
                && (self.include_name)(name)
            {
                self.resolutions
                    .push((name.range(), self.model.reaching_definitions(name)));
            } else if let ast::Expr::StringLiteral(string) = expression
                && let Some((parsed, model)) = self.model.enter_string_annotation(string)
            {
                let mut nested = NameResolutions {
                    model,
                    include_name: self.include_name,
                    resolutions: Vec::new(),
                };
                nested.visit_expr(parsed.expr());
                self.resolutions.extend(nested.resolutions);
            }
            walk_expr(self, expression);
        }
    }
}
