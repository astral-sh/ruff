//! Lint reporting shared by inference and whole-file checks.

use std::cell::RefCell;
use std::fmt;

use ruff_db::PythonFile;
use ruff_db::diagnostic::{Diagnostic, Severity};
use ruff_db::files::File;
use ruff_text_size::TextRange;
use ty_python_core::ProgramFile;

use crate::Db;
use crate::lint::{LintId, LintMetadata, LintSource};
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

    pub(crate) fn severity_and_source(&self, id: LintId) -> Option<(Severity, LintSource)> {
        self.db.rule_selection(self.file).get(id)
    }

    pub(crate) fn is_lint_disabled(&self, lint: &'static LintMetadata) -> bool {
        self.severity_and_source(LintId::of(lint)).is_none()
    }

    pub(crate) fn used_suppressions(&self) -> UsedSuppressions<'_> {
        UsedSuppressions(&self.diagnostics)
    }

    /// Return whether a suppression matches and mark it as used.
    pub(crate) fn is_suppressed(&self, id: LintId, range: TextRange) -> bool {
        // Keep this query lazy for inference regions that never report a diagnostic.
        let suppressions = suppressions(self.db, self.python_file());
        let Some(suppression) = suppressions.find_suppression(range, id) else {
            return false;
        };

        self.used_suppressions().mark_used(suppression.id());
        true
    }

    pub(crate) fn has_diagnostics(&self) -> bool {
        !self.diagnostics.borrow().is_empty()
    }

    pub(crate) fn push_diagnostic(&self, diagnostic: Diagnostic) {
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
