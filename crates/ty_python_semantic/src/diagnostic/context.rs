//! Lint reporting shared by inference and whole-file checks.

use std::cell::RefCell;
use std::fmt;

use ruff_db::PythonFile;
use ruff_db::diagnostic::{
    Annotation, Diagnostic, DiagnosticId, DiagnosticTag, IntoDiagnosticMessage, Severity, Span,
};
use ruff_db::files::File;
use ruff_text_size::TextRange;
use ty_python_core::ProgramFile;

use crate::Db;
use crate::lint::{LintId, LintMetadata, LintSource, lint_documentation_url};
use crate::suppression::{FileSuppressionId, suppressions};
use crate::types::TypeCheckDiagnostics;

/// The diagnostics and used suppressions for an inference region or a whole file.
///
/// Each inference region owns a separate context. Whole-file checks start with
/// the merged results of those regions so they can see which ignores were used.
pub(crate) struct LintContext<'db> {
    pub(crate) db: &'db dyn Db,
    pub(crate) program_file: ProgramFile<'db>,
    /// The file of the primary span (to which file does this diagnostic belong).
    pub(crate) file: File,

    /// We use a [`RefCell`] so that reporting a diagnostic only requires `&self`.
    /// If `InferContext::report_lint` took `&mut self`, the diagnostic guard
    /// would keep the context mutably borrowed until it was dropped. We
    /// couldn't then call `context.secondary(...)` to annotate the diagnostic.
    ///
    /// Keep borrows of the collection local to each method. For example, if
    /// `diag1` held a borrow, dropping `diag2` would panic when `push_diagnostic`
    /// tried to borrow the collection mutably.
    ///
    /// ```ignore
    /// let diag1 = context.report_lint(...).unwrap().into_diagnostic(...);
    /// let diag2 = context.report_lint(...).unwrap().into_diagnostic(...);
    /// drop(diag2);
    /// drop(diag1);
    /// ```
    ///
    /// Each guard owns its diagnostic and only borrows the collection to
    /// push it on drop.
    diagnostics: RefCell<TypeCheckDiagnostics>,
}

impl fmt::Debug for LintContext<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LintContext")
            .field("db", &"<dyn Db>")
            .field("file", &self.file)
            .field("program_file", &self.program_file)
            .field("diagnostics", &self.diagnostics)
            .finish()
    }
}

impl<'db> LintContext<'db> {
    pub(crate) fn new(
        db: &'db dyn Db,
        file: File,
        program_file: ProgramFile<'db>,
        diagnostics: TypeCheckDiagnostics,
    ) -> Self {
        debug_assert_eq!(program_file.file(db), file);

        Self {
            db,
            program_file,
            file,
            diagnostics: RefCell::new(diagnostics),
        }
    }

    pub(crate) fn python_file(&self) -> PythonFile<'db> {
        self.program_file.python_file(self.db)
    }

    /// Look up `lint` once for the entire file, returning `None` if it's disabled.
    ///
    /// Pass the returned lint to `report_enabled_lint` for each violation.
    #[inline]
    pub(crate) fn enabled_lint(&self, lint: &'static LintMetadata) -> Option<LintEnabled> {
        let id = LintId::of(lint);
        let (severity, source) = self.db.rule_selection(self.file).get(id)?;

        Some(LintEnabled {
            id,
            severity,
            source: Some(source),
        })
    }

    pub(crate) fn used_suppressions(&self) -> UsedSuppressions<'_> {
        UsedSuppressions(&self.diagnostics)
    }

    /// Return whether a suppression matches and mark it as used.
    fn is_suppressed(&self, id: LintId, range: TextRange) -> bool {
        // Keep this query lazy for inference regions that never report a diagnostic.
        let suppressions = suppressions(self.db, self.python_file());
        let Some(suppression) = suppressions.find_suppression(range, id) else {
            return false;
        };

        self.used_suppressions().mark_used(suppression.id());
        true
    }

    /// Return a diagnostic builder for `lint` unless it is suppressed at `range`.
    /// A matching suppression is marked as used.
    pub(crate) fn report_enabled_lint(
        &self,
        lint: LintEnabled,
        range: TextRange,
    ) -> Option<LintDiagnosticGuardBuilder<'_, 'db>> {
        if self.is_suppressed(lint.id, range) {
            return None;
        }

        Some(self.report_lint_unchecked(lint, range))
    }

    /// Start a diagnostic without checking suppressions or reachability.
    pub(crate) fn report_lint_unchecked(
        &self,
        lint: LintEnabled,
        range: TextRange,
    ) -> LintDiagnosticGuardBuilder<'_, 'db> {
        LintDiagnosticGuardBuilder {
            ctx: self,
            id: lint.id,
            severity: lint.severity,
            source: lint.source,
            primary_range: range,
            message_override: None,
        }
    }

    pub(crate) fn has_diagnostics(&self) -> bool {
        !self.diagnostics.borrow().is_empty()
    }

    pub(super) fn push_diagnostic(&self, mut diagnostic: Diagnostic) {
        if let DiagnosticId::Lint(lint_name) = diagnostic.id()
            && diagnostic.documentation_url().is_none()
        {
            diagnostic.set_documentation_url(Some(lint_documentation_url(lint_name)));
        }

        self.diagnostics.borrow_mut().push(diagnostic);
    }

    pub(crate) fn extend(&mut self, other: &TypeCheckDiagnostics) {
        self.diagnostics.get_mut().extend(other);
    }

    pub(crate) fn extend_diagnostics(&mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) {
        self.diagnostics.get_mut().extend_diagnostics(diagnostics);
    }

    pub(crate) fn finish(self) -> TypeCheckDiagnostics {
        self.diagnostics.into_inner()
    }
}

/// The suppressions recorded by this context. Each operation borrows the
/// underlying diagnostics only for the duration of the call.
pub(crate) struct UsedSuppressions<'ctx>(&'ctx RefCell<TypeCheckDiagnostics>);

impl UsedSuppressions<'_> {
    pub(crate) fn mark_used(&self, id: FileSuppressionId) {
        self.0.borrow_mut().mark_used(id);
    }

    pub(crate) fn contains(&self, id: FileSuppressionId) -> bool {
        self.0.borrow().is_used(id)
    }

    pub(crate) fn len(&self) -> usize {
        self.0.borrow().used_len()
    }
}

/// A rule selected once for a file or inference region.
#[derive(Clone, Copy)]
pub(crate) struct LintEnabled {
    id: LintId,
    severity: Severity,
    source: Option<LintSource>,
}

impl LintEnabled {
    /// Enable a lint as an error regardless of the configured rule selection.
    pub(crate) fn error(lint: &'static LintMetadata) -> Self {
        Self {
            id: LintId::of(lint),
            severity: Severity::Error,
            source: None,
        }
    }

    pub(crate) fn id(&self) -> LintId {
        self.id
    }
}

/// An abstraction for mutating a diagnostic through the lense of a lint.
///
/// Callers can build this guard by starting with `InferContext::report_lint`.
///
/// There are two primary functions of this guard, which mutably derefs to
/// a `Diagnostic`:
///
/// * On `Drop`, the underlying diagnostic is added to the lint context.
/// * Some convenience methods for mutating the underlying `Diagnostic`
///   in lint context. For example, `LintDiagnosticGuard::set_primary_annotation_message`
///   will attach a message to the primary span on the diagnostic.
pub(crate) struct LintDiagnosticGuard<'ctx, 'db> {
    /// The lint context.
    ctx: &'ctx LintContext<'db>,
    /// The diagnostic that we want to report.
    ///
    /// This is always `Some` until the `Drop` impl.
    diag: Option<Diagnostic>,

    source: Option<LintSource>,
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
    /// the lint when the diagnostic is built.
    ///
    /// Callers can add additional primary or secondary annotations via the
    /// `DerefMut` trait implementation to a `Diagnostic`.
    pub(crate) fn set_primary_annotation_message(&mut self, message: impl IntoDiagnosticMessage) {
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
    /// the lint when the diagnostic is built.
    ///
    /// Callers can add additional primary or secondary annotations via the
    /// `DerefMut` trait implementation to a `Diagnostic`.
    pub(crate) fn add_primary_tag(&mut self, tag: DiagnosticTag) {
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
/// The diagnostic is added to the lint context
/// when this guard is dropped.
impl std::ops::DerefMut for LintDiagnosticGuard<'_, '_> {
    fn deref_mut(&mut self) -> &mut Diagnostic {
        // OK because `self.diag` is only `None` within `Drop`.
        self.diag.as_mut().unwrap()
    }
}

/// Finishes use of this guard.
///
/// This will add the lint as a diagnostic to the lint context.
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

        if let Some(source) = self.source
            && self.ctx.db.verbose()
        {
            let rule = diag.id();

            diag.info(match source {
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

        self.ctx.push_diagnostic(diag);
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
///
/// Dropping the builder alone does not report anything. Dropping the guard
/// returned by [`Self::into_diagnostic`] adds the diagnostic to the context.
pub(crate) struct LintDiagnosticGuardBuilder<'ctx, 'db> {
    ctx: &'ctx LintContext<'db>,
    id: LintId,
    severity: Severity,
    source: Option<LintSource>,
    primary_range: TextRange,
    message_override: Option<(String, String)>,
}

impl<'ctx, 'db> LintDiagnosticGuardBuilder<'ctx, 'db> {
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
    pub(crate) fn into_diagnostic(
        self,
        message: impl IntoDiagnosticMessage,
    ) -> LintDiagnosticGuard<'ctx, 'db> {
        // This is why `LintDiagnosticGuard::set_primary_annotation_message` exists.
        // We add the primary annotation here (because it's required). Without a message
        // override, its optional message can be added later via `set_primary_annotation_message`.
        let primary_span = Span::from(self.ctx.file).with_range(self.primary_range);
        let mut diag = Diagnostic::new(DiagnosticId::Lint(self.id.name()), self.severity, message);
        diag.annotate(Annotation::primary(primary_span));
        let message_override = self.message_override.map(|(message, info)| {
            diag.info(info);
            message
        });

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
    pub(crate) fn with_message_override(mut self, message: String, info: &str) -> Self {
        self.message_override = Some((message, info.to_string()));
        self
    }
}

#[cfg(test)]
mod tests {
    use ruff_db::files::system_path_to_file;
    use ruff_text_size::TextLen;

    use super::*;
    use crate::db::tests::TestDbBuilder;
    use crate::diagnostic::DiagnosticGuard;
    use crate::types::UNDEFINED_REVEAL;

    #[test]
    fn diagnostic_guards_can_overlap() -> anyhow::Result<()> {
        let path = "src/main.py";
        let source = "reveal_type(1)";
        let db = TestDbBuilder::new().with_file(path, source).build()?;

        let file = system_path_to_file(&db, path)?;
        let program_file = db.program_file(file);
        let context = LintContext::new(&db, file, program_file, TypeCheckDiagnostics::default());
        let range = TextRange::up_to(source.text_len());

        let mut reveal = DiagnosticGuard::new(
            &context,
            Diagnostic::new(DiagnosticId::RevealedType, Severity::Info, "revealed type"),
        );
        reveal.annotate(Annotation::primary(Span::from(file).with_range(range)));

        let enabled = context.enabled_lint(&UNDEFINED_REVEAL).unwrap();
        let lint = context
            .report_enabled_lint(enabled, range)
            .unwrap()
            .into_diagnostic("undefined reveal");

        assert!(!context.has_diagnostics());

        drop(lint);
        assert!(context.has_diagnostics());

        drop(reveal);

        let diagnostics = context.finish().into_diagnostics();
        assert_eq!(diagnostics.len(), 2);
        assert_eq!(diagnostics[0].headline_message(), "undefined reveal");
        assert_eq!(diagnostics[1].headline_message(), "revealed type");

        Ok(())
    }
}
