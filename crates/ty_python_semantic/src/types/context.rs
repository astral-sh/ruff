use std::{
    cell::{Cell, OnceCell},
    fmt,
    hint::cold_path,
    marker::PhantomData,
};

use drop_bomb::DebugDropBomb;
use ruff_db::PythonFile;
use ruff_db::diagnostic::DiagnosticTag;
use ruff_db::parsed::ParsedModuleRef;
use ruff_db::{
    diagnostic::{Annotation, Diagnostic, DiagnosticId, IntoDiagnosticMessage, Severity, Span},
    files::File,
};
use ruff_python_ast::{NodeIndex, PythonVersion};
use ruff_text_size::{Ranged, TextRange};
use salsa::plumbing::{AsId, FromId, Id};

use super::{Type, TypeCheckDiagnostics, infer_definition_types};

use crate::diagnostic::DiagnosticGuard;
use crate::importer::Importer;
use crate::lint::LintSource;
use crate::reachability::is_range_reachable;
use crate::types::diagnostic::INVALID_TYPE_FORM;
use crate::types::function::{FunctionDecorators, KnownFunction};
use crate::types::infer::InferenceFlags;
use crate::{
    Db, Program,
    lint::{LintId, LintMetadata},
    suppression::suppressions,
};
use ty_module_resolver::{ImportingFile, ResolverEnvironment};
use ty_python_core::definition::Definition;
use ty_python_core::scope::ScopeId;
use ty_python_core::{ProgramFile, semantic_index};

/// The lazily resolved program used by a semantic operation.
#[derive(Clone)]
pub struct ProgramEnvironment<'db> {
    environment: Cell<ProgramSource>,
    lifetime: PhantomData<&'db ()>,
}

impl<'db> ProgramEnvironment<'db> {
    /// Creates an environment that lazily obtains its program from `file`.
    pub fn from_file(file: ProgramFile<'db>) -> Self {
        Self {
            environment: Cell::new(ProgramSource::File(file.as_id())),
            lifetime: PhantomData,
        }
    }

    /// Creates an environment that lazily obtains its program from `definition`.
    pub(crate) fn from_definition(definition: Definition<'db>) -> Self {
        Self {
            environment: Cell::new(ProgramSource::Definition(definition.as_id())),
            lifetime: PhantomData,
        }
    }

    /// Creates an environment that lazily obtains its program from `scope`.
    pub(crate) fn from_scope(scope: ScopeId<'db>) -> Self {
        Self {
            environment: Cell::new(ProgramSource::Scope(scope.as_id())),
            lifetime: PhantomData,
        }
    }

    /// Creates an environment with an already-established program.
    pub fn from_program(program: Program<'db>) -> Self {
        Self {
            environment: Cell::new(ProgramSource::Program(program.as_id())),
            lifetime: PhantomData,
        }
    }

    /// Returns the program used by this operation.
    #[inline]
    pub fn program(&self, db: &'db dyn Db) -> Program<'db> {
        let program = match self.environment.get() {
            ProgramSource::Program(id) => return Program::from_id(id),
            ProgramSource::File(file) => {
                cold_path();
                // The source handle and database share `'db`; re-wrapping the stored ingredient
                // ID immediately before the read restores the original database lifetime.
                ProgramFile::from_id(file).program(db)
            }
            ProgramSource::Definition(definition) => {
                cold_path();
                // The source handle and database share `'db`; re-wrapping the stored ingredient
                // ID immediately before the read restores the original database lifetime.
                Definition::from_id(definition).program(db)
            }
            ProgramSource::Scope(scope) => {
                cold_path();
                // The source handle and database share `'db`; re-wrapping the stored ingredient
                // ID immediately before the read restores the original database lifetime.
                ScopeId::from_id(scope).program(db)
            }
        };

        self.environment
            .set(ProgramSource::Program(program.as_id()));
        program
    }

    /// Returns the Python version used by this operation.
    #[inline]
    pub(crate) fn python_version(&self, db: &'db dyn Db) -> PythonVersion {
        self.program(db).python_version(db)
    }

    /// Returns the resolver environment used by this operation.
    #[inline]
    pub(crate) fn resolver_environment(&self, db: &'db dyn Db) -> ResolverEnvironment<'db> {
        self.program(db).resolver_environment(db)
    }
}

#[derive(Clone, Copy)]
enum ProgramSource {
    Program(Id),
    // Salsa interned handles are thin `Id` wrappers, so converting between `ProgramFile` and `Id`
    // is an inlined representation change with no database lookup. Keeping the lifetime-bearing
    // `ProgramFile` out of the `Cell` preserves covariance in `'db`; replacing this variant after
    // the first read avoids repeated Salsa ingredient reads in hot, recursive type operations.
    File(Id),
    Definition(Id),
    Scope(Id),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum DiagnosticMode {
    Normal,
    Suppressed,
    /// Explain an invalid type expression without reporting errors in its defining file.
    TypeExpressionExplanation,
}

/// An import in the current file, including imports used only for typing.
///
/// Store the callee's identity because an alias can hide the name of an import function.
/// Node indices refer to the same parsed module as the inference result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum InferredImport {
    Statement(NodeIndex),
    Call {
        node: NodeIndex,
        function: KnownFunction,
    },
}

/// Context for inferring the types of a single file.
///
/// One context exists for at least for every inferred region but it's
/// possible that inferring a sub-region, like an unpack assignment, creates
/// a sub-context.
///
/// Tracks the reported diagnostics and semantic validity of the inferred region.
///
/// ## Consuming
/// It's important that the context is explicitly consumed before dropping by calling
/// [`InferContext::finish`] and the returned metadata must be stored
/// on the current inference result.
pub(crate) struct InferContext<'db, 'ast> {
    db: &'db dyn Db,
    program_environment: &'ast ProgramEnvironment<'db>,
    scope: ScopeId<'db>,
    file: File,
    program_file: ProgramFile<'db>,
    module: &'ast ParsedModuleRef,
    diagnostics: std::cell::RefCell<TypeCheckDiagnostics>,
    imports: Vec<InferredImport>,
    has_invalid_type_form: Cell<bool>,
    has_failed_call: Cell<bool>,
    diagnostic_mode: DiagnosticMode,
    check_file: OnceCell<bool>,
    no_type_check_ancestor: OnceCell<bool>,
    /// This field tracks various flags that control how type inference should behave in the current context.
    pub(crate) inference_flags: InferenceFlags,
    bomb: DebugDropBomb,
}

impl<'db, 'ast> InferContext<'db, 'ast> {
    pub(crate) fn new(
        db: &'db dyn Db,
        program_environment: &'ast ProgramEnvironment<'db>,
        scope: ScopeId<'db>,
        file: File,
        program_file: ProgramFile<'db>,
        module: &'ast ParsedModuleRef,
    ) -> Self {
        debug_assert_eq!(scope.program_file(db), program_file);
        debug_assert_eq!(program_file.file(db), file);
        debug_assert_eq!(program_environment.program(db), scope.program(db));

        Self {
            db,
            program_environment,
            scope,
            module,
            file,
            program_file,
            diagnostics: std::cell::RefCell::new(TypeCheckDiagnostics::default()),
            imports: Vec::new(),
            has_invalid_type_form: Cell::new(false),
            has_failed_call: Cell::new(false),
            diagnostic_mode: DiagnosticMode::Normal,
            check_file: OnceCell::new(),
            no_type_check_ancestor: OnceCell::new(),
            inference_flags: InferenceFlags::empty(),
            bomb: DebugDropBomb::new(
                "`InferContext` needs to be explicitly consumed by calling `::finish` to prevent accidental loss of diagnostics.",
            ),
        }
    }

    /// The file for which the types are inferred.
    pub(crate) fn file(&self) -> File {
        self.file
    }

    fn python_file(&self) -> PythonFile<'db> {
        self.program_file.python_file(self.db())
    }

    pub(crate) fn program_file(&self) -> ProgramFile<'db> {
        self.program_file
    }

    #[inline]
    pub(crate) fn program_environment(&self) -> &'ast ProgramEnvironment<'db> {
        self.program_environment
    }

    pub(crate) fn importing_file(&self) -> ImportingFile<'db> {
        ImportingFile::File(
            self.file,
            self.program_environment.resolver_environment(self.db),
        )
    }

    /// The module for which the types are inferred.
    pub(crate) fn module(&self) -> &'ast ParsedModuleRef {
        self.module
    }

    /// Constructs an importer using the file's cached imports and source style.
    pub(crate) fn importer(&self) -> Importer<'_> {
        Importer::new(self.db, self.program_file, self.module)
    }

    pub(crate) fn scope(&self) -> ScopeId<'db> {
        self.scope
    }

    /// Create a span with the range of the given expression
    /// in the file being currently type checked.
    ///
    /// If you're creating a diagnostic with snippets in files
    /// other than this one, you should create the span directly
    /// and not use this convenience API.
    pub(crate) fn span<T: Ranged>(&self, ranged: T) -> Span {
        Span::from(self.file()).with_range(ranged.range())
    }

    /// Create a secondary annotation attached to the range of the given value in
    /// the file currently being type checked.
    ///
    /// The annotation returned has no message attached to it.
    pub(crate) fn secondary<T: Ranged>(&self, ranged: T) -> Annotation {
        Annotation::secondary(self.span(ranged))
    }

    #[inline]
    pub(crate) fn db(&self) -> &'db dyn Db {
        self.db
    }

    pub(super) fn record_import(&mut self, import: InferredImport) {
        self.imports.push(import);
    }

    pub(crate) fn extend(&mut self, other: &InferContextResult) {
        self.imports.extend_from_slice(&other.imports);
        *self.has_invalid_type_form.get_mut() |= other.has_invalid_type_form;
        *self.has_failed_call.get_mut() |= other.has_failed_call;
        let diagnostics = self.diagnostics.get_mut();
        if self.diagnostic_mode == DiagnosticMode::TypeExpressionExplanation {
            let invalid_type_form = DiagnosticId::Lint(INVALID_TYPE_FORM.name());
            diagnostics.extend_diagnostics(
                (&other.diagnostics)
                    .into_iter()
                    .filter(|diagnostic| diagnostic.id() == invalid_type_form)
                    .cloned(),
            );
        } else {
            diagnostics.extend(&other.diagnostics);
        }
    }

    pub(super) fn should_check_file(&self) -> bool {
        *self
            .check_file
            .get_or_init(|| self.db().should_check_file(self.file))
    }

    /// Whether diagnostics inferred separately for a referenced alias should be collected.
    pub(super) fn should_collect_diagnostics(&self) -> bool {
        self.diagnostic_mode == DiagnosticMode::Normal
            && self.should_check_file()
            && !self.is_in_no_type_check()
    }

    pub(super) fn has_diagnostics(&self) -> bool {
        !self.diagnostics.borrow().is_empty()
    }

    /// Records a reachable failed call even when its diagnostic is suppressed. A recovery type
    /// does not establish that speculative inference succeeded.
    pub(super) fn mark_failed_call(&self, call: impl Ranged) {
        if self.is_range_reachable(call.range()) {
            self.has_failed_call.set(true);
        }
    }

    pub(super) fn has_failed_call(&self) -> bool {
        self.has_failed_call.get()
    }

    pub(super) fn clear_failed_call(&self) {
        self.has_failed_call.set(false);
    }

    /// Records an invalid type form even when its diagnostic is suppressed or inferred separately.
    pub(super) fn mark_invalid_type_form(&self) {
        self.has_invalid_type_form.set(true);
    }

    /// Prevents diagnostic construction for this inference context.
    pub(super) fn suppress_diagnostics(&mut self) {
        debug_assert_ne!(self.diagnostic_mode, DiagnosticMode::Suppressed);
        self.diagnostic_mode = DiagnosticMode::Suppressed;
    }

    /// Collect type-expression errors for use as explanations at a reference site.
    ///
    /// These errors describe why a value cannot be used as a type, independently of whether
    /// diagnostics are enabled or suppressed in the file defining that value.
    pub(super) fn collect_type_expression_diagnostics(&mut self) {
        debug_assert_eq!(self.diagnostic_mode, DiagnosticMode::Normal);
        self.diagnostic_mode = DiagnosticMode::TypeExpressionExplanation;
    }

    pub(super) fn is_type_expression_explanation(&self) -> bool {
        self.diagnostic_mode == DiagnosticMode::TypeExpressionExplanation
    }

    pub(super) fn is_lint_enabled(&self, lint: &'static LintMetadata) -> bool {
        LintDiagnosticGuardBuilder::severity_and_source(self, LintId::of(lint)).is_some()
    }

    /// Optionally return a builder for a lint diagnostic guard.
    ///
    /// If the current context believes a diagnostic should be reported for
    /// the given lint, then a builder is returned that enables building a
    /// lint diagnostic guard. The guard can then be used, via its `DerefMut`
    /// implementation, to directly mutate a `Diagnostic`.
    ///
    /// The severity of the diagnostic returned is automatically determined
    /// by the given lint and configuration. The message given to
    /// `LintDiagnosticGuardBuilder::to_diagnostic` is used to construct the
    /// initial diagnostic and should be considered the "headline message" of
    /// the diagnostic. (i.e., If nothing else about the diagnostic is seen,
    /// aside from its identifier, the message is probably the thing you'd pick
    /// to show.)
    ///
    /// The diagnostic constructed also includes a primary annotation with a
    /// `Span` derived from the range given attached to the `File` in this
    /// typing context. (That means the range given _must_ be valid for the
    /// `File` currently being type checked.) This primary annotation does
    /// not have a message attached to it, but callers can attach one via
    /// `LintDiagnosticGuard::set_primary_annotation_message`.
    ///
    /// After using the builder to make a guard, once the guard is dropped, the
    /// diagnostic is added to the context, unless there is something in the
    /// diagnostic that excludes it. (Currently, no such conditions exist.)
    ///
    /// If callers need to create a non-lint diagnostic, you'll want to use the
    /// lower level `InferContext::report_diagnostic` routine.
    pub(super) fn report_lint<'ctx, T: Ranged>(
        &'ctx self,
        lint: &'static LintMetadata,
        ranged: T,
    ) -> Option<LintDiagnosticGuardBuilder<'ctx, 'db>> {
        let lint = LintId::of(lint);
        if lint == LintId::of(&INVALID_TYPE_FORM) {
            self.mark_invalid_type_form();
        }
        LintDiagnosticGuardBuilder::new(self, lint, ranged.range())
    }

    /// Optionally return a builder for a diagnostic guard.
    ///
    /// This only returns a builder if the current context allows a diagnostic
    /// with the given information to be added. In general, the requirements
    /// here are quite a bit less than for `InferContext::report_lint`, since
    /// this routine doesn't take rule selection into account (among other
    /// things).
    ///
    /// After using the builder to make a guard, once the guard is dropped, the
    /// diagnostic is added to the context, unless there is something in the
    /// diagnostic that excludes it. (Currently, no such conditions exist.)
    ///
    /// Callers should generally prefer adding a lint diagnostic via
    /// `InferContext::report_lint` whenever possible.
    pub(super) fn report_diagnostic<'ctx>(
        &'ctx self,
        id: DiagnosticId,
        severity: Severity,
    ) -> Option<DiagnosticGuardBuilder<'ctx, 'db>> {
        DiagnosticGuardBuilder::new(self, id, severity)
    }

    fn is_in_no_type_check(&self) -> bool {
        if self
            .inference_flags
            .contains(InferenceFlags::IN_NO_TYPE_CHECK)
        {
            return true;
        }

        *self
            .no_type_check_ancestor
            .get_or_init(|| self.has_no_type_check_ancestor())
    }

    fn has_no_type_check_ancestor(&self) -> bool {
        // Accessing the semantic index here is fine because
        // the index belongs to the same file as for which we emit the diagnostic.
        let index = semantic_index(self.db(), self.program_file);

        let scope_id = self.scope.file_scope_id(self.db());

        // Inspect all ancestor function scopes by walking bottom up and check
        // if any is decorated with `@no_type_check`. We use the undecorated type
        // rather than the binding type because other decorators (e.g. unknown ones)
        // may transform the function type into a non-`FunctionLiteral`.
        // `undecorated_type()` can be `None` during cycle recovery.
        index
            .ancestor_scopes(scope_id)
            .filter_map(|(_, scope)| scope.node().as_function())
            .filter_map(|node| {
                infer_definition_types(self.db(), index.expect_single_definition(self.db(), node))
                    .undecorated_type()
                    .and_then(Type::as_function_literal)
            })
            .any(|function_ty| {
                function_ty.has_known_decorator(self.db(), FunctionDecorators::NO_TYPE_CHECK)
            })
    }

    /// Check whether a diagnostic emitted at `range` is in reachable code.
    ///
    /// This checks both whether the scope itself is reachable and whether the
    /// specific statement or expression containing this range is reachable.
    pub(super) fn is_range_reachable(&self, range: TextRange) -> bool {
        let db = self.db;
        let index = semantic_index(self.db(), self.program_file);
        let scope_id = self.scope.file_scope_id(self.db());
        is_range_reachable(db, index, scope_id, range)
    }

    /// Are we currently inferring types in a stub file?
    pub(crate) fn in_stub(&self) -> bool {
        self.file.is_stub(self.db())
    }

    pub(crate) fn defuse(&mut self) {
        self.bomb.defuse();
    }

    #[must_use]
    pub(crate) fn finish(self) -> InferContextResult {
        let mut result = self.finish_uncompacted();
        result.diagnostics.shrink_to_fit();
        result
    }

    /// Consume this context without compacting its diagnostics.
    #[must_use]
    pub(crate) fn finish_uncompacted(mut self) -> InferContextResult {
        self.bomb.defuse();
        InferContextResult {
            diagnostics: self.diagnostics.into_inner(),
            imports: self.imports.into_boxed_slice(),
            has_invalid_type_form: self.has_invalid_type_form.get(),
            has_failed_call: self.has_failed_call.get(),
        }
    }
}

impl fmt::Debug for InferContext<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("InferContext")
            .field("db", &"<dyn Db>")
            .field("scope", &self.scope)
            .field("file", &self.file)
            .field("program_file", &self.program_file)
            .field("diagnostics", &self.diagnostics)
            .field("has_invalid_type_form", &self.has_invalid_type_form)
            .field("has_failed_call", &self.has_failed_call)
            .field("diagnostic_mode", &self.diagnostic_mode)
            .field("inference_flags", &self.inference_flags)
            .finish()
    }
}

/// Diagnostics and semantic metadata that must survive inference-result caching and merging.
///
/// General inference results keep this in their optional extra storage. Invalid type forms
/// must retain that storage even when diagnostic reporting is disabled or suppressed.
#[derive(Debug, Default, Eq, PartialEq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) struct InferContextResult {
    pub(super) imports: Box<[InferredImport]>,
    pub(super) diagnostics: TypeCheckDiagnostics,
    /// Whether inference encountered an invalid type form, regardless of diagnostic emission.
    pub(super) has_invalid_type_form: bool,
    /// Whether an expression used a recovery type after call binding failed.
    pub(super) has_failed_call: bool,
}

impl InferContextResult {
    pub(super) fn is_empty(&self) -> bool {
        !self.has_invalid_type_form && self.is_empty_ignoring_invalid_type_form()
    }

    pub(super) fn has_only_invalid_type_form(&self) -> bool {
        self.has_invalid_type_form && self.is_empty_ignoring_invalid_type_form()
    }

    fn is_empty_ignoring_invalid_type_form(&self) -> bool {
        self.imports.is_empty() && self.diagnostics.is_empty() && !self.has_failed_call
    }
}

/// An abstraction for mutating a diagnostic through the lense of a lint.
///
/// Callers can build this guard by starting with `InferContext::report_lint`.
///
/// There are two primary functions of this guard, which mutably derefs to
/// a `Diagnostic`:
///
/// * On `Drop`, the underlying diagnostic is added to the typing context.
/// * Some convenience methods for mutating the underlying `Diagnostic`
///   in lint context. For example, `LintDiagnosticGuard::set_primary_annotation_message`
///   will attach a message to the primary span on the diagnostic.
pub(super) struct LintDiagnosticGuard<'db, 'ctx> {
    /// The typing context.
    ctx: &'ctx InferContext<'db, 'ctx>,
    /// The diagnostic that we want to report.
    ///
    /// This is always `Some` until the `Drop` impl.
    diag: Option<Diagnostic>,

    source: LintSource,
    message_override: Option<String>,
}

impl LintDiagnosticGuard<'_, '_> {
    /// Set the message on the primary annotation for this diagnostic.
    ///
    /// If a message already exists on the primary annotation, then this
    /// overwrites the existing message.
    ///
    /// This message is associated with the primary annotation created
    /// for every `Diagnostic` that uses the `LintDiagnosticGuard` API.
    /// Specifically, the annotation is derived from the `TextRange` given to
    /// the `InferContext::report_lint` API.
    ///
    /// Callers can add additional primary or secondary annotations via the
    /// `DerefMut` trait implementation to a `Diagnostic`.
    pub(super) fn set_primary_annotation_message(&mut self, message: impl IntoDiagnosticMessage) {
        // N.B. It is normally bad juju to define `self` methods
        // on types that implement `Deref`. Instead, it's idiomatic
        // to do `fn foo(this: &mut LintDiagnosticGuard)`, which in
        // turn forces callers to use
        // `LintDiagnosticGuard(&mut guard, message)`. But this is
        // supremely annoying for what is expected to be a common
        // case.
        //
        // Moreover, most of the downside that comes from these sorts
        // of methods is a semver hazard. Because the deref target type
        // could also define a method by the same name, and that leads
        // to confusion. But we own all the code involved here and
        // there is no semver boundary. So... ¯\_(ツ)_/¯ ---AG

        // OK because we know the diagnostic was constructed with a single
        // primary annotation that will always come before any other annotation
        // in the diagnostic. (This relies on the `Diagnostic` API not exposing
        // any methods for removing annotations or re-ordering them, which is
        // true as of 2025-04-11.)
        let ann = self.primary_annotation_mut().unwrap();
        ann.set_message(message);
    }

    /// Adds a tag on the primary annotation for this diagnostic.
    ///
    /// This tag is associated with the primary annotation created
    /// for every `Diagnostic` that uses the `LintDiagnosticGuard` API.
    /// Specifically, the annotation is derived from the `TextRange` given to
    /// the `InferContext::report_lint` API.
    ///
    /// Callers can add additional primary or secondary annotations via the
    /// `DerefMut` trait implementation to a `Diagnostic`.
    pub(super) fn add_primary_tag(&mut self, tag: DiagnosticTag) {
        let ann = self.primary_annotation_mut().unwrap();
        ann.push_tag(tag);
    }
}

impl std::ops::Deref for LintDiagnosticGuard<'_, '_> {
    type Target = Diagnostic;

    fn deref(&self) -> &Diagnostic {
        // OK because `self.diag` is only `None` within `Drop`.
        self.diag.as_ref().unwrap()
    }
}

/// Return a mutable borrow of the diagnostic in this guard.
///
/// Callers may mutate the diagnostic to add new sub-diagnostics
/// or annotations.
///
/// The diagnostic is added to the typing context, if appropriate,
/// when this guard is dropped.
impl std::ops::DerefMut for LintDiagnosticGuard<'_, '_> {
    fn deref_mut(&mut self) -> &mut Diagnostic {
        // OK because `self.diag` is only `None` within `Drop`.
        self.diag.as_mut().unwrap()
    }
}

/// Finishes use of this guard.
///
/// This will add the lint as a diagnostic to the typing context if
/// appropriate. The diagnostic may be skipped, for example, if there is a
/// relevant suppression.
impl Drop for LintDiagnosticGuard<'_, '_> {
    fn drop(&mut self) {
        // OK because the only way `self.diag` is `None`
        // is via this impl, which can only run at most
        // once.
        let mut diag = self.diag.take().unwrap();

        if let Some(message_override) = self.message_override.take() {
            let primary_annotation_has_message = diag
                .primary_annotation()
                .and_then(Annotation::get_message)
                .is_some_and(|message| !message.is_empty());
            let original_message = diag.headline_message().to_string();
            if primary_annotation_has_message {
                diag.prepend_info(original_message);
            } else if let Some(annotation) = diag.primary_annotation_mut() {
                annotation.set_message(original_message);
            }

            diag.set_headline_message(message_override);
            diag.clear_concise_message();
        }

        if !self.ctx.is_type_expression_explanation() && self.ctx.db().verbose() {
            let rule = diag.id();

            diag.info(match self.source {
                LintSource::Default => {
                    format!("rule `{rule}` is enabled by default")
                }
                LintSource::Cli => {
                    format!("rule `{rule}` was selected on the command line")
                }
                LintSource::File => {
                    format!("rule `{rule}` was selected in the configuration file")
                }
                LintSource::ScriptMetadata => {
                    format!("rule `{rule}` was selected in script metadata")
                }
                LintSource::Editor => {
                    format!("rule `{rule}` was selected in the editor settings")
                }
                LintSource::UvMetadata => {
                    format!("rule `{rule}` was selected by uv metadata")
                }
            });
        }

        self.ctx.diagnostics.borrow_mut().push(diag);
    }
}

/// A builder for constructing a lint diagnostic guard.
///
/// This type exists to separate the phases of "check if a diagnostic should
/// be reported" and "build the actual diagnostic." It's why, for example,
/// `InferContext::report_lint` only requires a `LintMetadata` (and a range),
/// but this builder further requires a message before one can mutate the
/// diagnostic. This is because the `LintMetadata` can be used to derive
/// the diagnostic ID and its severity (based on configuration). Combined
/// with a message you get the minimum amount of data required to build a
/// `Diagnostic`.
///
/// Additionally, the range is used to construct a primary annotation (without
/// a message) using the file current being type checked. The range given to
/// `InferContext::report_lint` must be from the file currently being type
/// checked.
///
/// If callers need to report a diagnostic with an identifier type other
/// than `DiagnosticId::Lint`, then they should use the more general
/// `InferContext::report_diagnostic` API. But note that this API will not take
/// rule selection or suppressions into account.
///
/// # When is the diagnostic added?
///
/// When a builder is not returned by `InferContext::report_lint`, then
/// it is known that the diagnostic should not be reported. This can happen
/// when the diagnostic is disabled or suppressed (among other reasons).
pub(super) struct LintDiagnosticGuardBuilder<'db, 'ctx> {
    ctx: &'ctx InferContext<'db, 'ctx>,
    id: LintId,
    severity: Severity,
    source: LintSource,
    primary_range: TextRange,
    message_override: Option<(String, String)>,
}

impl<'db, 'ctx> LintDiagnosticGuardBuilder<'db, 'ctx> {
    fn severity_and_source(
        ctx: &'ctx InferContext<'db, 'ctx>,
        lint: LintId,
    ) -> Option<(Severity, LintSource)> {
        match ctx.diagnostic_mode {
            DiagnosticMode::Normal => {}
            DiagnosticMode::Suppressed => return None,
            DiagnosticMode::TypeExpressionExplanation => {
                return (lint == LintId::of(&INVALID_TYPE_FORM))
                    .then_some((Severity::Error, LintSource::Default));
            }
        }

        // The comment below was copied from the original
        // implementation of diagnostic reporting. The code
        // has been refactored, but this still kind of looked
        // relevant, so I've preserved the note. ---AG
        //
        // TODO: Don't emit the diagnostic if:
        // * The enclosing node contains any syntax errors
        // * The rule is disabled for this file. We probably want to introduce a new query that
        //   returns a rule selector for a given file that respects the package's settings,
        //   any global pragma comments in the file, and any per-file-ignores.

        if !ctx.should_check_file() {
            return None;
        }
        // Skip over diagnostics if the rule
        // is disabled.
        let (severity, source) = ctx.db().rule_selection(ctx.file).get(lint)?;
        // If we're not in type checking mode,
        // we can bail now.
        if ctx.is_in_no_type_check() {
            return None;
        }

        Some((severity, source))
    }

    fn new(
        ctx: &'ctx InferContext<'db, 'ctx>,
        lint_id: LintId,
        range: TextRange,
    ) -> Option<LintDiagnosticGuardBuilder<'db, 'ctx>> {
        let (severity, source) = Self::severity_and_source(ctx, lint_id)?;

        if !ctx.is_type_expression_explanation() {
            let suppressions = suppressions(ctx.db(), ctx.python_file());
            if let Some(suppression) = suppressions.find_suppression(range, lint_id) {
                ctx.diagnostics.borrow_mut().mark_used(suppression.id());
                return None;
            }

            // Suppress diagnostics in unreachable code. This checks both whether
            // the scope itself is unreachable and whether the specific statement or
            // expression containing this diagnostic is unreachable.
            if !ctx.is_range_reachable(range) {
                return None;
            }
        }

        Some(LintDiagnosticGuardBuilder {
            ctx,
            id: lint_id,
            severity,
            source,
            primary_range: range,
            message_override: None,
        })
    }

    /// Create a new lint diagnostic guard.
    ///
    /// This initializes a new diagnostic using the given message along with
    /// the ID and severity derived from the `LintMetadata` used to create
    /// this builder. The diagnostic also includes a primary annotation
    /// without a message. To add a message to this primary annotation, use
    /// `LintDiagnosticGuard::set_primary_annotation_message`.
    ///
    /// The diagnostic can be further mutated on the guard via its `DerefMut`
    /// impl to `Diagnostic`.
    ///
    /// If a message override is present, it is applied when the diagnostic is finalized. `message`
    /// is retained on the primary annotation if the annotation has no message, or as an info
    /// sub-diagnostic otherwise. Any custom concise message is discarded.
    pub(super) fn into_diagnostic(
        self,
        message: impl std::fmt::Display,
    ) -> LintDiagnosticGuard<'db, 'ctx> {
        // This is why `LintDiagnosticGuard::set_primary_annotation_message` exists.
        // We add the primary annotation here (because it's required). Without a message
        // override, its optional message can be added later via `set_primary_annotation_message`.
        let primary_span = Span::from(self.ctx.file()).with_range(self.primary_range);
        let mut diag = Diagnostic::new(DiagnosticId::Lint(self.id.name()), self.severity, message);
        diag.annotate(Annotation::primary(primary_span));
        let message_override = self.message_override.map(|(message, info)| {
            diag.info(info);
            message
        });
        diag.set_documentation_url(Some(self.id.documentation_url()));
        LintDiagnosticGuard {
            ctx: self.ctx,
            source: self.source,
            diag: Some(diag),
            message_override,
        }
    }

    /// Replace the headline message when the diagnostic is finalized and add an info
    /// sub-diagnostic. The original message is retained on the primary annotation if it has no
    /// message, or as an info sub-diagnostic otherwise.
    pub(super) fn with_message_override(mut self, message: String, info: &str) -> Self {
        self.message_override = Some((message, info.to_string()));
        self
    }
}

/// A builder for constructing a diagnostic guard.
///
/// This type exists to separate the phases of "check if a diagnostic should
/// be reported" and "build the actual diagnostic." It's why, for example,
/// `InferContext::report_diagnostic` only requires an ID and a severity, but
/// this builder further requires a message (with those three things being the
/// minimal amount of information with which to construct a diagnostic) before
/// one can mutate the diagnostic.
pub(super) struct DiagnosticGuardBuilder<'db, 'ctx> {
    ctx: &'ctx InferContext<'db, 'ctx>,
    id: DiagnosticId,
    severity: Severity,
}

impl<'db, 'ctx> DiagnosticGuardBuilder<'db, 'ctx> {
    fn new(
        ctx: &'ctx InferContext<'db, 'ctx>,
        id: DiagnosticId,
        severity: Severity,
    ) -> Option<DiagnosticGuardBuilder<'db, 'ctx>> {
        if ctx.diagnostic_mode != DiagnosticMode::Normal {
            return None;
        }

        if !ctx.should_check_file() {
            return None;
        }
        Some(DiagnosticGuardBuilder { ctx, id, severity })
    }

    /// Create a new guard.
    ///
    /// This initializes a new diagnostic using the given message along with
    /// the ID and severity used to create this builder.
    ///
    /// The diagnostic can be further mutated on the guard via its `DerefMut`
    /// impl to `Diagnostic`.
    pub(super) fn into_diagnostic(self, message: impl std::fmt::Display) -> DiagnosticGuard<'ctx> {
        let diag = Diagnostic::new(self.id, self.severity, message);

        DiagnosticGuard::new(self.ctx.file, &self.ctx.diagnostics, diag)
    }
}
