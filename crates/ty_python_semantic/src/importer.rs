/*!
An abstraction for adding new imports to a single Python source file.

This importer is based on a similar abstraction in `ruff_linter::importer`.
Both of them use the lower-level `ruff_python_importer::Insertion` primitive.
The main differences here are:

1. This works with ty's semantic model instead of ruff's.
2. This finds top-level imports for diagnostic fixes, completions, and inlay hints.
3. It doesn't have as many facilities as `ruff_linter`'s importer.
*/

use std::cell::OnceCell;

use rustc_hash::FxHashMap;

use ruff_db::PythonFile;
use ruff_db::parsed::{ParsedModuleRef, parsed_module};

use crate::reachability::binding_reachability;
use crate::types::list_members::MemberNames;
use crate::types::{Type, TypeDisplayDetails, may_exist_at_runtime};
use crate::{Db, ProgramEnvironment, SemanticModel, stylist};
use ruff_db::source::{SourceText, source_text};
use ruff_diagnostics::Edit;
use ruff_python_ast::name::Name;
use ruff_python_ast::{self as ast, PythonVersion, str::TripleQuotes};
use ruff_python_codegen::Stylist;
use ruff_python_importer::Insertion;
use ruff_python_literal::escape::UnicodeEscape;
use ruff_text_size::{Ranged, TextRange, TextSize};
use ty_module_resolver::{ImportingFile, KnownModule, ModuleName, file_to_module};
use ty_python_core::ast_node_ref::AstNodeRef;
use ty_python_core::definition::{Definition, DefinitionKind, DefinitionState};
use ty_python_core::scope::FileScopeId;
use ty_python_core::{ProgramFile, semantic_index, use_def_map};

pub struct Importer<'a> {
    /// The ty Salsa database.
    db: &'a dyn Db,
    /// The file corresponding to the module that
    /// we want to insert an import statement into.
    file: ProgramFile<'a>,
    /// The parsed module ref.
    parsed: &'a ParsedModuleRef,
    /// The source code for `file`.
    source: SourceText,
    /// The cached source style for formatting inserted code.
    stylist: &'a Stylist<'static>,
    /// The list of visited, top-level runtime imports in the Python AST.
    imports: &'a [AstNodeRef<ast::Stmt>],
}

impl<'a> Importer<'a> {
    /// Create a new importer.
    ///
    /// The `file` given should correspond to the module that we want
    /// to insert an import statement into.
    ///
    /// Source style and top-level imports are cached per file, so callers
    /// can construct an importer without rescanning the source or AST.
    pub fn new(db: &'a dyn Db, file: ProgramFile<'a>, parsed: &'a ParsedModuleRef) -> Self {
        let imports = top_level_imports(db, file.python_file(db));

        Self {
            db,
            file,
            parsed,
            source: source_text(db, file.file(db)),
            stylist: stylist(db, file.python_file(db)),
            imports,
        }
    }

    /// Spell an inferred type as an annotation and plan its imports at the insertion site.
    pub(crate) fn type_annotation(
        &self,
        details: &TypeDisplayDetails<'a>,
        scope: FileScopeId,
        at: TextSize,
    ) -> Option<(String, Vec<Edit>)> {
        let db = self.db;
        let env = ProgramEnvironment::from_file(self.file);
        let index = semantic_index(db, self.file);
        let mut imports: Vec<Edit> = Vec::new();
        let annotation = details.annotation_text(|ty, name| {
            if ty.is_none(db) {
                return Some(name.into());
            }
            let (module_name, symbol) = if ty.is_never() {
                let name = if env.python_version(db) < PythonVersion::PY311 {
                    "NoReturn"
                } else {
                    "Never"
                };
                ("typing", name)
            } else {
                let definition = ty.definition(db, &env)?.definition()?;
                let module = file_to_module(db, definition.program_file(db).resolver_file(db))?;
                if module.is_known_stub_only(db) {
                    return None;
                }
                let symbol = annotation_import_name(db, definition).as_deref()?;
                let local = index.visible_ancestor_scopes(scope).find_map(|(scope, _)| {
                    let places = index.place_table(scope);
                    let id = places.symbol_id(symbol)?;
                    let place = places.symbol(id);
                    (place.is_bound() || place.is_declared()).then_some((scope, id))
                });
                if definition.file(db) == self.file.file(db) {
                    let (scope, id) = local?;
                    if !scope.is_global()
                        || index.place_table(scope).symbol(id).is_reassigned()
                        || definition.full_range(db, self.parsed).end() > at
                    {
                        return None;
                    }
                    return Some(symbol.into());
                } else if module.is_known(db, KnownModule::Builtins) && local.is_none() {
                    return Some(name.into());
                }
                (module.name(db).as_str(), symbol)
            };
            let request = if name.contains('.') {
                ImportRequest::import(module_name, symbol).force()
            } else {
                ImportRequest::import_from(module_name, symbol)
            };
            let action = self.import_for_diagnostic(request, scope, at)?;
            let symbol_text = action.symbol_text().to_owned();

            if let Some(edit) = action.import
                && !imports.contains(&edit)
            {
                // Independent requests can both rewrite the same existing import.
                if imports
                    .iter()
                    .any(|other| other.range().intersect(edit.range()).is_some())
                {
                    return None;
                }
                imports.push(edit);
            }
            Some(symbol_text.into())
        })?;
        // On older Python versions these type expressions require postponed evaluation.
        let version = env.python_version(db);
        let annotation = if !index.has_future_annotations()
            && (version < PythonVersion::PY310 && annotation.contains(" | ")
                || version < PythonVersion::PY39 && annotation.contains('['))
        {
            UnicodeEscape::new_repr(&annotation)
                .str_repr(TripleQuotes::No)
                .to_string()?
        } else {
            annotation
        };
        Some((annotation, imports))
    }

    /// The file's indentation unit, shared with inserted imports and diagnostic fixes.
    pub(crate) fn indentation(&self) -> &str {
        self.stylist.indentation().as_str()
    }

    /// Builds a set of members in scope at the given AST node and position.
    ///
    /// Callers should use this routine to build "in scope members" to be used
    /// with repeated calls to `Importer::import`. This does some work up-front
    /// to avoid doing it for every call to `Importer::import`.
    ///
    /// In general, `at` should be equivalent to `node.start()` (from the
    /// [`ruff_text_size::Ranged`] trait). However, in some cases, identifying
    /// a good AST node for where the cursor is can be difficult, where as
    /// knowing the precise position of the cursor is easy. The AST node in
    /// that circumstance may be a very poor approximation that may still
    /// result in good auto-import results.
    ///
    /// Completions can filter out every candidate before requesting an import.
    /// The first call to [`Self::import`] indexes reusable imports for later calls.
    pub fn members_in_scope_at(
        &self,
        node: ast::AnyNodeRef<'_>,
        at: TextSize,
    ) -> MembersInScope<'a> {
        MembersInScope::new(self.db, self.file, self.parsed, node, at, MemberNames::All)
    }

    /// Resolve only the names that can conflict with an import of `member` from `module`.
    /// Unlike completions, an inlay hint already knows which names it needs.
    pub fn members_for_import(
        &self,
        node: ast::AnyNodeRef<'_>,
        module: &str,
        member: &str,
    ) -> MembersInScope<'a> {
        MembersInScope::new(
            self.db,
            self.file,
            self.parsed,
            node,
            node.start(),
            MemberNames::Only(&[module, member]),
        )
    }

    /// Builds a best-effort import action for this module, usually for an IDE completion.
    ///
    /// This method always returns an action, even when it cannot avoid every name conflict.
    /// For diagnostic fixes inside this crate, `Self::import_for_diagnostic` additionally checks
    /// bindings without querying inferred types and may decline the import.
    ///
    /// The given request is assumed to be valid. That is, the module
    /// is assumed to be importable and the member is assumed to be a
    /// valid thing to import from the given module.
    ///
    /// When possible (particularly when there is no existing import
    /// statement to satisfy the given request), the import style on
    /// the request is respected. When there is an existing import,
    /// then the existing style is always respected instead.
    ///
    /// `members` should be a map of symbols in scope at the position
    /// where the imported symbol should be available. This is used
    /// to craft import statements in a way that doesn't conflict with
    /// symbols in scope. If it's not feasible to provide this map, then
    /// providing an empty map is generally fine. But it does mean that
    /// the resulting import may shadow (or be shadowed by) some other
    /// symbol.
    ///
    /// The "import action" returned includes an edit for inserting
    /// the actual import (if necessary) along with the symbol text
    /// that should be used to refer to the imported symbol. While
    /// the symbol text may be expected to just be equivalent to the
    /// request's `member`, it can be different. For example, there
    /// might be an alias, or the corresponding module might already be
    /// imported in a qualified way.
    pub fn import(&self, request: ImportRequest<'_>, members: &MembersInScope<'a>) -> ImportAction {
        let importing_file = self.file.as_importing_file(self.db);
        let request = request.avoid_conflicts(self.db, importing_file, members);
        let mut symbol_text: Box<str> = request.member.unwrap_or(request.module).into();
        let response = match &members.import_index {
            Some(index) => index
                .get_or_init(|| ImportIndex::new(self, members.at))
                .find(&request),
            None => self.find(importing_file, &request, members.at),
        };
        let Some(response) = response else {
            let insertion = members
                .insertion
                .get_or_init(|| self.new_import_insertion(members.at));
            let import = insertion.clone().into_edit(&request.to_string());
            if let Some(member) = request.member
                && matches!(request.style, ImportStyle::Import)
            {
                symbol_text = format!("{}.{}", request.module, member).into();
            }
            return ImportAction {
                import: Some(import),
                symbol_text,
            };
        };

        // When we just have a request to import a module (and not
        // any members from that module), then the only way we can be
        // here is if we found a pre-existing import that definitively
        // satisfies the request. So we're done.
        let Some(member) = request.member else {
            return ImportAction {
                import: None,
                symbol_text,
            };
        };
        match response {
            ImportResponse::Unqualified { alias } => {
                let member = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
                // As long as it's not a wildcard import, we use whatever name
                // the member is imported as when inserting the symbol.
                if member != "*" {
                    symbol_text = member.into();
                }
                ImportAction {
                    import: None,
                    symbol_text,
                }
            }
            ImportResponse::Qualified { alias } => {
                let module = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
                ImportAction {
                    import: None,
                    symbol_text: format!("{module}.{symbol_text}").into(),
                }
            }
            ImportResponse::Partial { stmt } => {
                let import = if let Some(insertion) =
                    Insertion::existing_import(stmt, self.parsed.tokens(self.db))
                {
                    insertion.into_edit(member)
                } else {
                    Insertion::end_of_statement(stmt, &self.source, self.stylist)
                        .into_edit(&format!("from {} import {member}", request.module))
                };
                ImportAction {
                    import: Some(import),
                    symbol_text,
                }
            }
        }
    }

    /// Builds an import action for a diagnostic fix, returning `None` if its name cannot be used
    /// confidently at the proposed use site.
    ///
    /// [`Self::import`] uses a caller-supplied [`MembersInScope`] to choose an import style and
    /// always returns an action. This is useful for completions: a candidate can still be offered
    /// when resolving every possible conflict would be too restrictive. However, constructing
    /// that map with [`Self::members_in_scope_at`] queries inferred types. Doing so while emitting
    /// an inference diagnostic can re-enter the inference that is producing the diagnostic.
    ///
    /// This method instead checks bindings in the semantic index, without inferring their types.
    /// It accepts a new name only if visible scopes have no binding or declaration for it, and
    /// reuses an existing name only if it is a top-level runtime import that has not been
    /// reassigned or deleted. These checks are deliberately conservative: a later reassignment
    /// can prevent reuse even when the import would still be available at `at`.
    ///
    /// Both APIs assume that the requested module is importable and that it provides the requested
    /// member. The caller must check Python-version and dependency requirements; neither API
    /// establishes them. The examples below assume Python 3.11 or newer.
    ///
    /// # When the simpler API is sufficient
    ///
    /// An `undefined-reveal` diagnostic already establishes that `reveal_type` is unbound here:
    ///
    /// ```python
    /// def show(value: int) -> None:
    ///     reveal_type(value)
    /// ```
    ///
    /// That fix can call [`Self::import`] with
    /// `ImportRequest::import_from("typing", "reveal_type").force()` and an empty
    /// [`MembersInScope`]. Forcing a `from` import avoids introducing a module name that could be
    /// shadowed. Applying the returned import edit produces:
    ///
    /// ```python
    /// from typing import reveal_type
    ///
    /// def show(value: int) -> None:
    ///     reveal_type(value)
    /// ```
    ///
    /// A fix that introduces a new call cannot generally assume that its chosen function name is
    /// unbound. For example, `assert_never` could already name a function parameter. An empty
    /// [`MembersInScope`] would conceal that conflict from [`Self::import`].
    ///
    /// # When an existing import is shadowed
    ///
    /// For an unforced request for `typing.assert_never`, [`Self::import`] can reuse an existing
    /// `import typing as t` and return `t.assert_never`, even with a populated [`MembersInScope`].
    /// Its conflict avoidance chooses between the requested module and member names; it does not
    /// validate that an alias found in an existing import still refers to that import at the use
    /// site. A caller adding an exhaustiveness check could therefore produce this incorrect call:
    ///
    /// ```python
    /// import typing as t
    ///
    /// def handle(value: int | str, t: int) -> None:
    ///     if isinstance(value, int):
    ///         print(value)
    ///     elif isinstance(value, str):
    ///         print(value)
    ///     else:
    ///         t.assert_never(value)  # `t` is the integer parameter, not the module.
    /// ```
    ///
    /// This method rejects that alias and tries a `from` import instead. It returns an import edit
    /// and `assert_never` as the symbol text, allowing the caller to construct this fix:
    ///
    /// ```python
    /// from typing import assert_never
    /// import typing as t
    ///
    /// def handle(value: int | str, t: int) -> None:
    ///     if isinstance(value, int):
    ///         print(value)
    ///     elif isinstance(value, str):
    ///         print(value)
    ///     else:
    ///         assert_never(value)
    /// ```
    ///
    /// The caller must use [`ImportAction::symbol_text`] for the new reference and include any
    /// [`ImportAction::import`] edit. An unshadowed alias can be reused without an import edit;
    /// an occupied function name can instead require a qualified reference and a module import.
    ///
    /// # When neither import style is usable
    ///
    /// Both possible names can already have unrelated bindings:
    ///
    /// ```python
    /// def handle(value: int | str, typing: int, assert_never: int) -> None:
    ///     if isinstance(value, int):
    ///         print(value)
    ///     elif isinstance(value, str):
    ///         print(value)
    /// ```
    ///
    /// With these members in scope, [`Self::import`] still returns a best-effort action: add
    /// `import typing` at module level and use `typing.assert_never`. That module-level import
    /// would remain shadowed by the function parameter. This method returns `None`, so the caller
    /// can omit the import-dependent fix or offer a different fix. It does not invent a fresh alias.
    ///
    /// # Use site and shared implementation
    ///
    /// `scope` is the scope where the new reference will be evaluated. `at` is an offset in the
    /// original source at or before the planned reference: existing imports must precede it, and
    /// notebook import edits must respect its cell boundaries. The requested import style is
    /// tried first, followed by forced `from` and module imports. Even a forced request can be
    /// retried with the other style.
    ///
    /// All import lookup, formatting, and edit construction is shared with [`Self::import`]. This
    /// method calls it for each candidate style and then validates the returned name. The extra
    /// work here is deciding whether a diagnostic can use that action, not constructing a second
    /// kind of import edit.
    pub(crate) fn import_for_diagnostic(
        &self,
        request: ImportRequest<'_>,
        scope: FileScopeId,
        at: TextSize,
    ) -> Option<ImportAction> {
        let index = semantic_index(self.db, self.file);
        let importing_file = self.file.as_importing_file(self.db);
        for request in [
            request,
            ImportRequest {
                style: ImportStyle::ImportFrom,
                force_style: true,
                ..request
            },
            ImportRequest {
                style: ImportStyle::Import,
                force_style: true,
                ..request
            },
        ] {
            let action = self.import(request, &MembersInScope::empty(at));
            let root = action.symbol_text().split('.').next()?;
            let mut existing_import = false;
            let available = index.visible_ancestor_scopes(scope).all(|(scope, _)| {
                let places = index.place_table(scope);
                let Some(symbol_id) = places.symbol_id(root) else {
                    return true;
                };
                let symbol = places.symbol(symbol_id);
                if !symbol.is_bound() && !symbol.is_declared() {
                    return true;
                }
                if symbol.is_reassigned() {
                    return false;
                }
                // Ignore the implicit initial unbound state, but retain deletions so a deleted
                // import cannot be reused.
                let mut bindings = index
                    .use_def_map(self.db, scope)
                    .end_of_scope_symbol_bindings(symbol_id)
                    .map(|binding| binding.binding)
                    .filter(|binding| !matches!(binding, DefinitionState::Undefined));
                let Some(binding) = bindings.next().and_then(DefinitionState::definition) else {
                    return false;
                };
                if bindings.next().is_some() {
                    return false;
                }
                let start = match binding.kind(self.db) {
                    DefinitionKind::Import(kind) => kind.import(self.parsed).start(),
                    DefinitionKind::ImportFrom(kind) => kind.import(self.parsed).start(),
                    _ => return false,
                };
                if start >= at {
                    return false;
                }
                let response = self
                    .imports()
                    .find(|import| import.stmt.start() == start)
                    .and_then(|import| import.satisfies(self.db, importing_file, &request));
                existing_import = match response {
                    Some(ImportResponse::Qualified { .. }) => true,
                    Some(ImportResponse::Unqualified { alias }) => {
                        Some(alias.name.as_str()) == request.member
                    }
                    _ => false,
                };
                existing_import
            });
            if available && (existing_import || action.import().is_some()) {
                return Some(action);
            }
        }
        None
    }

    fn new_import_insertion(&self, at: TextSize) -> Insertion<'static> {
        if let Some(future) = self.find_last_future_import(at) {
            Insertion::end_of_statement(future.stmt, &self.source, self.stylist)
        } else {
            let range = self
                .source
                .as_notebook()
                .and_then(|notebook| notebook.cell_offsets().containing_range(at));
            Insertion::start_of_file(self.parsed.suite(), &self.source, self.stylist, range)
        }
    }

    /// Diagnostics and inlay hints generally request a single import at a position.
    /// Scan just for that request to avoid indexing unrelated names.
    fn find(
        &self,
        importing_file: ImportingFile<'_>,
        request: &ImportRequest<'_>,
        available_at: TextSize,
    ) -> Option<ImportResponse<'a>> {
        let candidates = self.available_imports(available_at).filter_map(|import| {
            let response = import.satisfies(self.db, importing_file, request)?;
            if matches!(response, ImportResponse::Partial { .. })
                && !self.can_edit(import, available_at)
            {
                return None;
            }
            Some(response)
        });
        ImportResponse::best(candidates)
    }

    /// Conservatively ignore later imports, even inside a function that might
    /// only be called after the import executes. At worst, this means we
    /// suggest a redundant import.
    fn available_imports(&self, at: TextSize) -> impl Iterator<Item = AstImport<'a>> {
        self.imports()
            .take_while(move |import| import.stmt.start() < at)
    }

    /// An import in an earlier notebook cell can be reused, but the LSP cannot edit it.
    fn can_edit(&self, import: AstImport<'_>, at: TextSize) -> bool {
        self.source.as_notebook().is_none_or(|notebook| {
            !notebook
                .cell_offsets()
                .has_cell_boundary(TextRange::new(import.stmt.start(), at))
        })
    }

    /// Find the last `from __future__` import statement in the AST.
    fn find_last_future_import(&self, at: TextSize) -> Option<AstImport<'a>> {
        self.imports()
            .take_while(|import| import.stmt.start() <= at)
            // Skip over imports from other cells.
            .skip_while(|import| !self.can_edit(*import, at))
            .take_while(|import| {
                import
                    .stmt
                    .as_import_from_stmt()
                    .is_some_and(|import_from| {
                        !import_from.is_lazy
                            && import_from.is_future_import(self.file.python_version(self.db))
                    })
            })
            .last()
    }

    fn imports(&self) -> impl Iterator<Item = AstImport<'a>> {
        self.imports.iter().filter_map(|import| {
            let stmt = import.node(self.parsed);
            let kind = match stmt {
                ast::Stmt::Import(node) => AstImportKind::Import(node),
                ast::Stmt::ImportFrom(node) => AstImportKind::ImportFrom(node),
                _ => return None,
            };
            Some(AstImport { stmt, kind })
        })
    }
}

#[salsa::tracked(returns(ref), no_eq, heap_size=ruff_memory_usage::heap_size)]
fn top_level_imports(db: &dyn Db, file: PythonFile<'_>) -> Box<[AstNodeRef<ast::Stmt>]> {
    let parsed = parsed_module(db, file).load(db);
    // Imports inside an `if` or `try` suite may never execute.
    parsed
        .suite()
        .iter()
        .filter(|stmt| matches!(stmt, ast::Stmt::Import(_) | ast::Stmt::ImportFrom(_)))
        .map(|stmt| AstNodeRef::new(&parsed, stmt))
        .collect()
}

/// The module-level name of a type that is bound on every path at runtime.
#[salsa::tracked(heap_size=ruff_memory_usage::heap_size)]
fn annotation_import_name<'db>(db: &'db dyn Db, definition: Definition<'db>) -> Option<String> {
    if !definition.file_scope(db).is_global() || !may_exist_at_runtime(db, definition) {
        return None;
    }
    let scope = use_def_map(db, definition.scope(db));
    let symbol = definition.place(db).as_symbol()?;
    if scope.end_of_scope_symbol_bindings(symbol).any(|binding| {
        binding.binding.definition() == Some(definition)
            && binding_reachability(db, scope, &binding).is_always_true()
    }) {
        definition.name(db)
    } else {
        None
    }
}

/// A map of symbols in scope at a particular location in a module.
///
/// Users of an `Importer` must create this map via
/// [`Importer::members_in_scope_at`] in order to use the [`Importer::import`]
/// API. This map provides quick access to symbols in scope to help ensure that
/// the imports inserted are correct and do not conflict with existing symbols.
///
/// Note that this isn't perfect. At time of writing (2025-09-16), the importer
/// makes the trade-off that it's better to insert an incorrect import than to
/// silently do nothing. Perhaps in the future we can find a way to prompt end
/// users for a decision. This behavior is modeled after rust-analyzer, which
/// does the same thing for auto-import on unimported completions.
#[derive(Debug)]
pub struct MembersInScope<'ast> {
    at: TextSize,
    map: FxHashMap<Name, MemberInScope<'ast>>,
    /// An index of existing imports shared across candidates in one completion or quick-fix request.
    /// Single-import callers scan directly and leave this unset.
    import_index: Option<OnceCell<ImportIndex<'ast>>>,
    /// Only needed when a request requires a new import statement.
    insertion: OnceCell<Insertion<'static>>,
}

impl<'ast> MembersInScope<'ast> {
    /// An empty scope for importing a name that is already known to be unbound.
    /// This avoids querying inferred types while constructing a diagnostic fix.
    pub(crate) fn empty(at: TextSize) -> Self {
        Self {
            at,
            map: FxHashMap::default(),
            import_index: None,
            insertion: OnceCell::new(),
        }
    }

    fn new(
        db: &'ast dyn Db,
        file: ProgramFile<'ast>,
        parsed: &'ast ParsedModuleRef,
        node: ast::AnyNodeRef<'_>,
        at: TextSize,
        names: MemberNames<'_>,
    ) -> MembersInScope<'ast> {
        let model = SemanticModel::new(db, file);
        let map = model
            .members_in_scope_at(node, names)
            .into_iter()
            .map(|(name, memberdef)| {
                let def = memberdef.first_reachable_definition;
                let kind = match *def.kind(db) {
                    DefinitionKind::Import(ref kind) => {
                        MemberImportKind::Imported(AstImportKind::Import(kind.import(parsed)))
                    }
                    DefinitionKind::ImportFrom(ref kind) => {
                        MemberImportKind::Imported(AstImportKind::ImportFrom(kind.import(parsed)))
                    }
                    DefinitionKind::StarImport(ref kind) => {
                        MemberImportKind::Imported(AstImportKind::ImportFrom(kind.import(parsed)))
                    }
                    _ => MemberImportKind::Other,
                };
                (
                    name,
                    MemberInScope {
                        ty: memberdef.ty,
                        kind,
                    },
                )
            })
            .collect();
        MembersInScope {
            at,
            map,
            import_index: matches!(names, MemberNames::All).then(OnceCell::new),
            insertion: OnceCell::new(),
        }
    }

    pub fn find_member(&self, symbol_name: &str) -> Option<&MemberInScope<'ast>> {
        self.map.get(symbol_name)
    }

    pub fn satisfies(
        &self,
        db: &dyn Db,
        importing_file: ImportingFile<'_>,
        request: &ImportRequest<'_>,
    ) -> bool {
        let symbol_text = request.member.unwrap_or(request.module);
        let Some(member) = self.find_member(symbol_text) else {
            return false;
        };
        let MemberImportKind::Imported(ref ast_import) = member.kind else {
            return false;
        };
        ast_import.start() < self.at && member.satisfies_anywhere(db, importing_file, request)
    }
}

#[derive(Debug)]
pub struct MemberInScope<'ast> {
    pub ty: Type<'ast>,
    kind: MemberImportKind<'ast>,
}

impl MemberInScope<'_> {
    /// Returns true if this symbol satisfies the given import request. This
    /// attempts to take the definition site of the symbol into account.
    fn satisfies_anywhere(
        &self,
        db: &dyn Db,
        importing_file: ImportingFile<'_>,
        request: &ImportRequest<'_>,
    ) -> bool {
        let MemberImportKind::Imported(ref ast_import) = self.kind else {
            return false;
        };
        match ast_import {
            AstImportKind::Import(stmt) => request.matching_alias(stmt).is_some(),
            // Even a partial match counts here. Avoid searching a potentially long list
            // of aliases for every already-imported completion.
            AstImportKind::ImportFrom(stmt) => {
                request.matching_member(db, importing_file, stmt).is_some()
            }
        }
    }
}

/// A type describing how a symbol was defined.
#[derive(Debug)]
enum MemberImportKind<'ast> {
    /// A symbol was introduced through an import statement.
    Imported(AstImportKind<'ast>),
    /// A symbol was introduced through something other
    /// than an import statement.
    Other,
}

/// The edits needed to insert the import statement.
///
/// While this is usually just an edit to add an import statement (or
/// modify an existing one), it can also sometimes just be a change
/// to the text that should be inserted for a particular symbol. For
/// example, if one were to ask for `search` from the `re` module, and
/// `re` was already imported, then we'd return no edits for import
/// statements and the text `re.search` to use for the symbol.
#[derive(Debug)]
pub struct ImportAction {
    import: Option<Edit>,
    symbol_text: Box<str>,
}

impl ImportAction {
    /// Returns an edit to insert an import statement.
    pub fn import(&self) -> Option<&Edit> {
        self.import.as_ref()
    }

    /// Returns the symbol text that should be used.
    ///
    /// Usually this is identical to the symbol text given to the corresponding
    /// [`ImportRequest`], but this may sometimes be fully qualified based on
    /// existing imports or import preferences.
    pub fn symbol_text(&self) -> &str {
        &self.symbol_text
    }
}

/// A borrowed AST of a Python import statement.
#[derive(Debug, Clone, Copy)]
struct AstImport<'ast> {
    /// The original AST statement containing the import.
    stmt: &'ast ast::Stmt,
    /// The specific type of import.
    ///
    /// Storing this means we can do exhaustive case analysis
    /// on the type of the import without needing to constantly
    /// unwrap it from a more general `Stmt`. Still, we keep the
    /// `Stmt` around because some APIs want that.
    kind: AstImportKind<'ast>,
}

impl<'ast> AstImport<'ast> {
    /// Returns whether this import satisfies the given request.
    ///
    /// If it does, then this returns *how* the import satisfies
    /// the request.
    fn satisfies(
        self,
        db: &'_ dyn Db,
        importing_file: ImportingFile<'_>,
        request: &ImportRequest<'_>,
    ) -> Option<ImportResponse<'ast>> {
        match self.kind {
            AstImportKind::Import(stmt) => {
                let alias = request.matching_alias(stmt)?;
                Some(ImportResponse::Qualified { alias })
            }
            AstImportKind::ImportFrom(stmt) => {
                let member = request.matching_member(db, importing_file, stmt)?;
                let response = stmt
                    .names
                    .iter()
                    .find(|alias| alias.name.as_str() == "*" || alias.name.as_str() == member)
                    .map(|alias| ImportResponse::Unqualified { alias })
                    .unwrap_or(ImportResponse::Partial { stmt: self.stmt });
                Some(response)
            }
        }
    }
}

/// The specific kind of import.
#[derive(Debug, Clone, Copy)]
enum AstImportKind<'ast> {
    Import(&'ast ast::StmtImport),
    ImportFrom(&'ast ast::StmtImportFrom),
}

impl AstImportKind<'_> {
    fn start(&self) -> TextSize {
        match self {
            AstImportKind::Import(ast) => ast.start(),
            AstImportKind::ImportFrom(ast) => ast.start(),
        }
    }
}

/// A request to import a module into the global scope of a Python module.
#[derive(Debug, Clone, Copy)]
pub struct ImportRequest<'a> {
    /// The module from which the symbol should be imported (e.g.,
    /// `foo`, in `from foo import bar`).
    module: &'a str,
    /// The member to import (e.g., `bar`, in `from foo import bar`).
    ///
    /// When `member` is absent, then this request reflects an import
    /// of the module itself. i.e., `import module`.
    member: Option<&'a str>,
    /// The preferred style to use when importing the symbol (e.g.,
    /// `import foo` or `from foo import bar`).
    ///
    /// This style isn't respected if the `module` already has
    /// an import statement. In that case, the existing style is
    /// respected.
    style: ImportStyle,
    /// Whether the import style ought to be forced for correctness
    /// reasons. For example, to avoid shadowing or introducing a
    /// conflicting name.
    force_style: bool,
}

impl<'a> ImportRequest<'a> {
    fn allows(&self, style: ImportStyle) -> bool {
        !self.force_style || self.style == style
    }

    /// A request for a module itself (e.g. `import collections.abc`) always
    /// needs a qualified import, even if `from collections import abc` exists.
    fn member_for_from_import(&self) -> Option<&'a str> {
        self.member.filter(|_| self.allows(ImportStyle::ImportFrom))
    }

    fn matching_alias<'ast>(&self, stmt: &'ast ast::StmtImport) -> Option<&'ast ast::Alias> {
        if !self.allows(ImportStyle::Import) {
            return None;
        }
        stmt.names
            .iter()
            .find(|alias| alias.name.as_str() == self.module)
    }

    fn matching_member(
        &self,
        db: &dyn Db,
        importing_file: ImportingFile<'_>,
        stmt: &ast::StmtImportFrom,
    ) -> Option<&'a str> {
        let member = self.member_for_from_import()?;
        let module = ModuleName::from_import_statement(db, importing_file, stmt).ok()?;
        (module.as_str() == self.module).then_some(member)
    }

    /// Create a new [`ImportRequest`] from a `module` and `member`.
    ///
    /// If `module` has no existing imports, the symbol should be
    /// imported using the `import` statement.
    pub fn import(module: &'a str, member: &'a str) -> Self {
        Self {
            module,
            member: Some(member),
            style: ImportStyle::Import,
            force_style: false,
        }
    }

    /// Create a new [`ImportRequest`] from a module and member.
    ///
    /// If `module` has no existing imports, the symbol should be
    /// imported using the `import from` statement.
    pub fn import_from(module: &'a str, member: &'a str) -> Self {
        Self {
            module,
            member: Some(member),
            style: ImportStyle::ImportFrom,
            force_style: false,
        }
    }

    /// Create a new [`ImportRequest`] for bringing the given module
    /// into scope.
    ///
    /// This is for just importing the module itself, always via an
    /// `import` statement.
    pub fn module(module: &'a str) -> Self {
        Self {
            module,
            member: None,
            style: ImportStyle::Import,
            force_style: false,
        }
    }

    /// Causes this request to become a command. This will force the
    /// requested import style, even if another style would be more
    /// appropriate generally.
    #[must_use]
    pub fn force(self) -> Self {
        Self {
            force_style: true,
            ..self
        }
    }

    /// Attempts to change the import request style so that the chances
    /// of an import conflict are minimized (although not always reduced
    /// to zero).
    fn avoid_conflicts(
        self,
        db: &dyn Db,
        importing_file: ImportingFile<'_>,
        members: &MembersInScope,
    ) -> Self {
        let Some(member) = self.member else {
            return Self {
                style: ImportStyle::Import,
                ..self
            };
        };
        match (members.map.get(self.module), members.map.get(member)) {
            // Neither symbol exists, so we can just proceed as
            // normal.
            (None, None) => self,
            // The symbol we want to import already exists but
            // the module symbol does not, so we can import the
            // symbol in a qualified way safely.
            (None, Some(member)) => {
                // ... unless the symbol we want is already
                // imported, then leave it as-is.
                if member.satisfies_anywhere(db, importing_file, &self) {
                    return self;
                }
                Self {
                    style: ImportStyle::Import,
                    force_style: true,
                    ..self
                }
            }
            // The symbol we want to import doesn't exist but
            // the module does. So we can import the symbol we
            // want *unqualified* safely.
            //
            // ... unless the module symbol we found here is
            // actually a module symbol.
            (
                Some(&MemberInScope {
                    ty: Type::ModuleLiteral(_),
                    ..
                }),
                None,
            ) => self,
            (Some(_), None) => Self {
                style: ImportStyle::ImportFrom,
                force_style: true,
                ..self
            },
            // Both the module and the member symbols are in
            // scope. We *assume* that the module symbol is in
            // scope because it is imported. Since the member
            // symbol is definitively in scope, we attempt a
            // qualified import.
            //
            // This could lead to a situation where we add an
            // `import` that is shadowed by some other symbol.
            // This is unfortunate, but it's not clear what we
            // should do instead. rust-analyzer will still add
            // the conflicting import. I think that's the wiser
            // choice, instead of silently doing nothing or
            // silently omitting the symbol from completions.
            // (I suppose the best choice would be to ask the
            // user for an alias for the import or something.)
            (Some(_), Some(_)) => Self {
                style: ImportStyle::Import,
                force_style: false,
                ..self
            },
        }
    }
}

impl std::fmt::Display for ImportRequest<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.style {
            ImportStyle::Import => write!(f, "import {}", self.module),
            ImportStyle::ImportFrom => match self.member {
                None => write!(f, "import {}", self.module),
                Some(member) => write!(f, "from {} import {member}", self.module),
            },
        }
    }
}

#[derive(Debug)]
struct ImportIndex<'ast> {
    modules: FxHashMap<Name, ModuleImports<'ast>>,
}

impl<'ast> ImportIndex<'ast> {
    /// Indexes the imports available at `at`, resolving each statement once and
    /// keeping the first match of each kind in source order.
    fn new(importer: &Importer<'ast>, at: TextSize) -> Self {
        let importing_file = importer.file.as_importing_file(importer.db);
        let mut modules = FxHashMap::<Name, ModuleImports>::default();
        for import in importer.available_imports(at) {
            match import.kind {
                AstImportKind::Import(stmt) => {
                    for alias in &stmt.names {
                        let module = modules.entry(alias.name.id.clone()).or_default();
                        module.qualified.get_or_insert(alias);
                    }
                }
                AstImportKind::ImportFrom(stmt) => {
                    let Ok(name) =
                        ModuleName::from_import_statement(importer.db, importing_file, stmt)
                    else {
                        continue;
                    };
                    let module = modules.entry(Name::new(name.as_str())).or_default();
                    if importer.can_edit(import, at) {
                        module.partial.get_or_insert(import.stmt);
                    }
                    for alias in &stmt.names {
                        // The first direct match wins. A wildcard therefore covers
                        // every name that hasn't already been imported explicitly.
                        if module.unqualified.contains_key("*") {
                            break;
                        }
                        module
                            .unqualified
                            .entry(alias.name.as_str())
                            .or_insert(alias);
                    }
                }
            }
        }
        Self { modules }
    }

    fn find(&self, request: &ImportRequest<'_>) -> Option<ImportResponse<'ast>> {
        let module = self.modules.get(request.module)?;
        let qualified = module
            .qualified
            .filter(|_| request.allows(ImportStyle::Import))
            .map(|alias| ImportResponse::Qualified { alias });
        let Some(member) = request.member_for_from_import() else {
            return qualified;
        };
        let unqualified = module
            .unqualified
            .get(member)
            .or_else(|| module.unqualified.get("*"))
            .map(|&alias| ImportResponse::Unqualified { alias });
        let partial = module.partial.map(|stmt| ImportResponse::Partial { stmt });
        ImportResponse::best([unqualified, partial, qualified].into_iter().flatten())
    }
}

#[derive(Debug, Default)]
struct ModuleImports<'ast> {
    qualified: Option<&'ast ast::Alias>,
    partial: Option<&'ast ast::Stmt>,
    unqualified: FxHashMap<&'ast str, &'ast ast::Alias>,
}

/// How an existing import satisfies an [`ImportRequest`].
#[derive(Debug)]
enum ImportResponse<'ast> {
    /// The import satisfies the request as-is. The symbol is already
    /// imported directly and may be used unqualified.
    ///
    /// This always corresponds to a `from <...> import <...>`
    /// statement. Note that `<...>` may be a wildcard import!
    Unqualified {
        /// The specific alias in the `from <...> import <...>`
        /// statement that satisfied the request's `member`.
        alias: &'ast ast::Alias,
    },
    /// The necessary module is imported, but the symbol itself is not
    /// in scope. The symbol can be used via `module.symbol`.
    ///
    /// This always corresponds to a `import <...>` statement.
    Qualified {
        /// The specific alias in the import statement that
        /// satisfied the request's `module`.
        alias: &'ast ast::Alias,
    },
    /// The necessary module is imported via `from module import ...`,
    /// but the desired symbol is not listed in `...`.
    ///
    /// This always corresponds to a `from <...> import <...>`
    /// statement.
    ///
    /// A wildcard import satisfies the request directly, so lookup never
    /// returns it as a partial match.
    Partial {
        /// The statement to extend with the requested member.
        stmt: &'ast ast::Stmt,
    },
}

impl ImportResponse<'_> {
    /// Keep the earliest match at each priority. A direct import always wins.
    fn best(candidates: impl Iterator<Item = Self>) -> Option<Self> {
        let mut choice: Option<Self> = None;
        for response in candidates {
            if matches!(response, ImportResponse::Unqualified { .. }) {
                return Some(response);
            }
            if choice
                .as_ref()
                .is_none_or(|current| response.priority() < current.priority())
            {
                choice = Some(response);
            }
        }
        choice
    }

    /// Returns an integer reflecting the "priority" of this
    /// import kind relative to other import statements.
    ///
    /// Lower values indicate higher priority.
    fn priority(&self) -> usize {
        match *self {
            ImportResponse::Unqualified { .. } => 0,
            ImportResponse::Partial { .. } => 1,
            // N.B. When given the choice between adding a
            // name to an existing `from ... import ...`
            // statement and using an existing `import ...`
            // in a qualified manner, we currently choose
            // the former. Originally we preferred qualification,
            // but there is some evidence that this violates
            // expectations.
            //
            // Ref: https://github.com/astral-sh/ty/issues/1274#issuecomment-3352233790
            ImportResponse::Qualified { .. } => 2,
        }
    }
}

/// The style of a Python import statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportStyle {
    /// Import the symbol using the `import` statement (e.g. `import
    /// foo; foo.bar`).
    Import,
    /// Import the symbol using the `from` statement (e.g. `from foo
    /// import bar; bar`).
    ImportFrom,
}
