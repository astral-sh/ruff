use crate::{SuppressFix, is_unused_ignore_comment_lint, suppress_all};
use rayon::prelude::*;
use ruff_db::PythonFile;
use ruff_db::cancellation::{Canceled, CancellationToken};
use ruff_db::diagnostic::DisplayDiagnosticConfig;
use ruff_db::diagnostic::render::{FullRenderer, Renderer};
use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_db::source::SourceText;
use ruff_db::system::{SystemPath, SystemPathBuf, WritableSystem};
use ruff_db::{
    diagnostic::{Annotation, Diagnostic, DiagnosticId, Severity, Span},
    files::File,
    source::source_text,
};
use ruff_diagnostics::{Applicability, Edit, Fix, IsolationLevel, SourceMap};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};
use rustc_hash::{FxHashMap, FxHashSet};
use salsa::Setter as _;
use std::collections::BTreeMap;
use std::sync::Mutex;
use thiserror::Error;

use crate::Db;

/// Progress across all iterations of the fix loop.
pub trait FixProgress: Sync {
    /// Start counting files once the number with applicable edits is known.
    fn start_fixing(&self, files: usize);

    /// Called by a worker once a file needs no further iterations, including on failure.
    fn file_finished(&self);

    /// The fix loop is ready to write the staged edits to disk.
    fn start_writing(&self);
}

pub enum FixAllResult {
    /// No edits were attempted, so the original diagnostics are still current.
    Unchanged(Vec<Diagnostic>),
    /// The fix loop finished. Recheck the project to get the remaining diagnostics.
    Fixed {
        /// The number of diagnostics fixed across all files. Can be zero if all edits were reverted.
        count: usize,
        /// Errors from applying or writing fixes that a project check can't reproduce.
        errors: Vec<Diagnostic>,
    },
}

/// Adds suppressions to all lint diagnostics and writes the changed files back to disk.
///
/// ## Panics
/// If the `db`'s system isn't [writable](WritableSystem).
pub fn suppress_all_diagnostics(
    db: &mut dyn Db,
    diagnostics: Vec<Diagnostic>,
    cancellation_token: &CancellationToken,
    progress: Option<&dyn FixProgress>,
) -> Result<FixAllResult, Canceled> {
    fix_all(
        db,
        diagnostics,
        FixMode::Suppress,
        cancellation_token,
        progress,
        Db::check_file,
    )
}

/// Applies fixes with the requested applicability and writes the changed files back to disk.
///
/// ## Panics
/// If the `db`'s system isn't [writable](WritableSystem).
pub fn fix_all_diagnostics(
    db: &mut dyn Db,
    diagnostics: Vec<Diagnostic>,
    applicability: Applicability,
    cancellation_token: &CancellationToken,
    progress: Option<&dyn FixProgress>,
) -> Result<FixAllResult, Canceled> {
    fix_all(
        db,
        diagnostics,
        FixMode::ApplyFixes(applicability),
        cancellation_token,
        progress,
        Db::check_file,
    )
}

const MAX_ITERATIONS: usize = 10;

/// Applies all fixes for the given fix mode.
///
/// A fix in one file can depend on uncommitted edits to another. For example,
/// an edit to `a.py` can make an ignore in `b.py` redundant, so a later iteration
/// removes it. If the fixes in `a.py` fail to converge or the write to `a.py`
/// fails, only the edits to `a.py` are reverted. The final project check reports
/// the error in `b.py` but does not restore the ignore.
///
/// `check_file` is a separate parameter so that tests can easily mock out a file's diagnostics.
fn fix_all<F>(
    db: &mut dyn Db,
    diagnostics: Vec<Diagnostic>,
    fix_mode: FixMode,
    cancellation_token: &CancellationToken,
    progress: Option<&dyn FixProgress>,
    check_file: F,
) -> Result<FixAllResult, Canceled>
where
    F: Fn(&dyn Db, File) -> Vec<Diagnostic> + Sync,
{
    let system = WritableSystem::dyn_clone(
        db.system()
            .as_writable()
            .expect("System should be writable"),
    );

    // Group the fixable diagnostics by file.
    let mut by_file: BTreeMap<File, Vec<_>> = BTreeMap::new();
    for diagnostic in &diagnostics {
        if let Some(file) = fix_mode.fixable_file(diagnostic) {
            by_file.entry(file).or_default().push(diagnostic);
        }
    }

    // Identify all files with fixes and queue them for fixing.
    let mut queue = prepare_fixes(db, by_file, fix_mode, cancellation_token)?;

    // Avoid rechecking the project if there are no applicable fixes.
    if queue.is_empty() {
        return Ok(FixAllResult::Unchanged(diagnostics));
    }

    if let Some(progress) = progress {
        progress.start_fixing(queue.len());
    }

    let mut source_texts = SourceTexts::default();
    let mut completed = Vec::with_capacity(queue.len());
    let mut errors = Vec::new();

    // Try applying the fixes. Iterate at most `MAX_ITERATIONS` times.
    for iteration in 1..=MAX_ITERATIONS {
        let start = ruff_db::Instant::now();
        let file_count = queue.len();
        let mut unstaged_fixes = Vec::with_capacity(file_count);

        for (file, fixes) in queue.drain(..) {
            if cancellation_token.is_cancelled() {
                source_texts.revert_all(db);
                return Err(Canceled);
            }

            let staged_source = source_texts.staged(db, file.file);

            let FixedCode {
                source,
                source_map,
                applied_fixes,
            } = apply_fixes(&staged_source, fixes);

            let fixed_source = staged_source.with_text(source, &source_map);
            source_texts.set_unstaged(db, file.file, fixed_source);

            unstaged_fixes.push((file, applied_fixes));
        }

        // Check if applying the fixes introduced any syntax errors, compute the remaining diagnostics and any new fixes.
        // This is done outside the above loop so that it can run in parallel.
        let check_results = recheck_files(
            &*db,
            unstaged_fixes,
            fix_mode,
            iteration,
            cancellation_token,
            progress,
            &check_file,
        );

        if cancellation_token.is_cancelled() {
            source_texts.revert_all(db);
            return Err(Canceled);
        }

        for (file, result) in check_results {
            if cancellation_token.is_cancelled() {
                source_texts.revert_all(db);
                return Err(Canceled);
            }

            match result {
                CheckResult::Checked => source_texts.stage(file.file),
                CheckResult::Requeue(fixes) => {
                    source_texts.stage(file.file);

                    // Requeue the file for another round of fixes.
                    queue.push((file, fixes));
                    continue;
                }
                CheckResult::DidNotConverge(diagnostic) => {
                    // Writing these edits in watch mode could trigger the same fixes indefinitely.
                    source_texts.revert(db, file.file);
                    errors.push(diagnostic);
                    continue;
                }
                CheckResult::SyntaxError(diagnostic) => {
                    // Reset the file's state to the last staged changes (or the original source text if this is the first iteration)
                    source_texts.reset_unstaged(db, file.file);
                    errors.push(diagnostic);
                }
            }

            completed.push(file);
        }

        tracing::debug!(
            target: "ty::fix",
            "Fix iteration {iteration} took {:.3}s for {file_count} files",
            start.elapsed().as_secs_f64(),
        );

        if queue.is_empty() {
            break;
        }
    }

    // Commit the changes by writing them to disk.
    if let Some(progress) = progress {
        progress.start_writing();
    }

    let mut fix_count = 0;

    for file in completed {
        if cancellation_token.is_cancelled() {
            source_texts.revert_all(db);
            return Err(Canceled);
        }

        if let Some(fixed) = source_texts.uncommitted(file.file) {
            if let Err(error) = write_changes(db, &*system, file.file, &file.path, fixed) {
                // Writing failed, revert the source text override back to the file's original source.
                source_texts.revert(db, file.file);

                let mut diag = Diagnostic::new(
                    DiagnosticId::Io,
                    Severity::Error,
                    format_args!("Failed to write fixes to file: {error}"),
                );

                diag.annotate(Annotation::primary(Span::from(file.file)));
                errors.push(diag);
                continue;
            }

            source_texts.commit(file.file);
            fix_count += file.applied_fixes;
        }
    }

    Ok(FixAllResult::Fixed {
        errors,
        count: fix_count,
    })
}

fn create_fix_introduced_syntax_error_diagnostic(
    db: &dyn Db,
    file: File,
    parsed: &ParsedModuleRef,
) -> Diagnostic {
    let mut diag = Diagnostic::new(
        DiagnosticId::InternalError,
        Severity::Fatal,
        format_args!("Applying fixes introduced a syntax error. Reverting changes."),
    );

    let mut file_annotation = Annotation::primary(Span::from(file));
    file_annotation.hide_snippet(true);
    diag.annotate(file_annotation);

    let parse_diagnostics: Vec<_> = parsed
        .errors()
        .iter()
        .map(|error| Diagnostic::invalid_syntax(Span::from(file), &error.error, error.location))
        .collect();

    diag.add_bug_sub_diagnostics("%5BFix%20error%5D");

    let file_db: &dyn ruff_db::Db = db;

    diag.info(format_args!(
        "Introduced syntax errors:\n\n{}",
        FullRenderer::new(&file_db, &DisplayDiagnosticConfig::new("ty"))
            .display(&parse_diagnostics)
    ));

    diag
}

fn create_too_many_iterations_diagnostics(file: File, mut fixable_ids: Vec<&str>) -> Diagnostic {
    fixable_ids.sort_unstable();
    let codes = fixable_ids.join(", ");

    let mut diag = Diagnostic::new(
        DiagnosticId::InternalError,
        Severity::Fatal,
        format_args!("Fixes failed to converge after {MAX_ITERATIONS} iterations."),
    );

    let mut file_annotation = Annotation::primary(Span::from(file));
    file_annotation.hide_snippet(true);
    diag.annotate(file_annotation);

    diag.add_bug_sub_diagnostics("%5BInfinite%20loop%5D");
    diag.info(format_args!("Fixable diagnostics: {codes}"));

    diag
}

#[derive(Copy, Clone, Debug)]
enum FixMode {
    /// Adds suppression comments for every suppressable diagnostic.
    Suppress,
    /// Applies the diagnostic's fixes that have at least the given applicability.
    ApplyFixes(Applicability),
}

impl FixMode {
    fn is_fixable(self, diagnostic: &Diagnostic) -> bool {
        self.fixable_file(diagnostic).is_some()
    }

    fn fixable_file(self, diagnostic: &Diagnostic) -> Option<File> {
        // The baseline demotes matching lint diagnostics to hints. Rechecking a file after an edit
        // can return those hints again, so skip them here to keep `--fix` and `--add-ignore` from
        // editing code for diagnostics the baseline already suppresses.
        if diagnostic.severity() == Severity::Hint && diagnostic.id().is_lint() {
            return None;
        }

        let primary_span = diagnostic.primary_span()?;
        let fixable = match self {
            FixMode::Suppress => {
                // Don't suppress unused ignore comments.
                primary_span.range().is_some()
                    && diagnostic
                        .id()
                        .as_lint()
                        .is_some_and(|name| !is_unused_ignore_comment_lint(name))
            }
            FixMode::ApplyFixes(applicability) => diagnostic.has_applicable_fix(applicability),
        };

        fixable.then(|| primary_span.expect_ty_file())
    }

    fn fixes<'a>(
        self,
        db: &dyn Db,
        file: PythonFile<'_>,
        fixable_diagnostics: impl Iterator<Item = &'a Diagnostic>,
    ) -> Vec<ApplicableFix> {
        match self {
            FixMode::Suppress => {
                let suppressable_diagnostics: Vec<_> = fixable_diagnostics
                    .filter_map(|diagnostic| {
                        let lint_id = diagnostic.id().as_lint()?;

                        // We can't suppress diagnostics without a corresponding file or range.
                        let span = diagnostic.primary_span()?;
                        let range = span.range()?;

                        Some((lint_id, range))
                    })
                    .collect();

                suppress_all(db, file, &suppressable_diagnostics)
                    .into_iter()
                    .map(
                        |SuppressFix {
                             fix,
                             suppressed_diagnostics,
                         }| ApplicableFix {
                            fix,
                            fixed_diagnostics: suppressed_diagnostics,
                        },
                    )
                    .collect()
            }
            FixMode::ApplyFixes(_) => fixable_diagnostics
                .filter_map(|diagnostic| {
                    diagnostic.fix().cloned().map(|fix| ApplicableFix {
                        fix,
                        fixed_diagnostics: 1,
                    })
                })
                .collect(),
        }
    }
}

struct ApplicableFix {
    fix: Fix,

    /// The number of diagnostics this fix resolves.
    ///
    /// This is always 1 for `--fix`, but there are instances where `--add-ignore` can suppress
    /// multiple diagnostics with a single suppression (fix).
    ///
    /// In the following example, the two `invalid-argument-type` diagnostics can be suppressed (fixed)
    /// by inserting a single suppression comment at the end of the call expression:
    ///
    /// ```py
    /// enumerate(0, "1")
    /// #         ^ expected iterable
    /// #            ^^^ expected int
    /// ```
    ///
    /// Gets fixed to:
    ///
    /// ```py
    /// enumerate(0, "1")  # ty: ignore[invalid-argument-type]
    /// ```
    ///
    /// In which case `fixed_diagnostics` is 2.
    fixed_diagnostics: usize,
}

fn write_changes(
    db: &dyn Db,
    system: &dyn WritableSystem,
    file: File,
    path: &SystemPath,
    new_text: &SourceText,
) -> Result<(), WriteChangesError> {
    let metadata = system.path_metadata(path)?;

    if metadata.revision() != file.revision(db) {
        return Err(WriteChangesError::FileWasModified);
    }

    system.write_file_bytes(path, &new_text.to_bytes())?;

    Ok(())
}

#[derive(Debug, Error)]
enum WriteChangesError {
    #[error("failed to write changes to disk: {0}")]
    Io(#[from] std::io::Error),

    #[error("the file has been modified")]
    FileWasModified,
}

/// Apply a series of fixes to `File` and returns the updated source code along with the source map.
///
/// Returns an error if not all fixes were applied because some fixes are overlapping.
fn apply_fixes(source: &str, mut fixes: Vec<ApplicableFix>) -> FixedCode {
    let mut output = String::with_capacity(source.len());
    let mut last_pos: Option<TextSize> = None;
    let mut isolated: FxHashSet<u32> = FxHashSet::default();
    let mut applied_edits: FxHashSet<&Edit> = FxHashSet::default();

    let mut source_map = SourceMap::default();

    fixes.sort_unstable_by_key(|fix| fix.fix.min_start());
    let mut applied_fixes = 0usize;

    for fix in &fixes {
        let ApplicableFix {
            fix,
            fixed_diagnostics,
        } = fix;
        let mut edits = fix
            .edits()
            .iter()
            .filter(|edit| !applied_edits.contains(edit))
            .peekable();

        // If the fix contains at least one new edit, enforce isolation and positional requirements.
        if let Some(first) = edits.peek() {
            // If this fix requires isolation, and we've already applied another fix in the
            // same isolation group, skip it.
            if let IsolationLevel::Group(id) = fix.isolation() {
                if !isolated.insert(id) {
                    continue;
                }
            }

            // If this fix overlaps with a fix we've already applied, skip it.
            if last_pos.is_some_and(|last_pos| last_pos >= first.start()) {
                continue;
            }
        }

        for edit in edits {
            // Add all contents from `last_pos` to `fix.location`.
            let slice = &source[TextRange::new(last_pos.unwrap_or_default(), edit.start())];
            output.push_str(slice);

            // Add the start source marker for the patch.
            source_map.push_start_marker(edit, output.text_len());

            // Add the patch itself.
            output.push_str(edit.content().unwrap_or_default());

            // Add the end source marker for the added patch.
            source_map.push_end_marker(edit, output.text_len());

            // Track that the edit was applied.
            last_pos = Some(edit.end());
        }

        applied_edits.extend(fix.edits());
        applied_fixes += fixed_diagnostics;
    }

    // Add the remaining content.
    let slice = &source[last_pos.unwrap_or_default().to_usize()..];
    output.push_str(slice);

    FixedCode {
        source: output,
        source_map,
        applied_fixes,
    }
}

struct FixedCode {
    /// Source map that allows mapping positions in the fixed code back to positions in the original
    /// source code (useful for mapping fixed lines back to their original notebook cells).
    source_map: SourceMap,

    /// The fixed source code
    source: String,

    /// The number of fixes that were applied.
    applied_fixes: usize,
}

/// Tracks the source text overrides per file.
#[derive(Default)]
struct SourceTexts {
    /// Stores the original source text for each file that has outstanding writes.
    originals: FxHashMap<File, SourceText>,
    unstaged_changes: FxHashMap<File, SourceText>,
    staged_changes: FxHashMap<File, SourceText>,
}

impl SourceTexts {
    /// Returns the staged source text of `file`, ignoring any unstaged changes.
    fn staged(&self, db: &dyn Db, file: File) -> SourceText {
        if let Some(staged) = self.staged_changes.get(&file) {
            staged.clone()
        } else {
            source_text(db, file)
        }
    }

    /// Returns any uncommitted changes (staged or unstaged).
    ///
    /// Returns `None` if there are no uncommitted changes.
    fn uncommitted(&self, file: File) -> Option<&SourceText> {
        self.unstaged_changes
            .get(&file)
            .or_else(|| self.staged_changes.get(&file))
    }

    /// Promotes any unstaged changes of `file` to staged.
    ///
    /// This is a no-op if there are no unstaged changes.
    fn stage(&mut self, file: File) {
        let Some(changes) = self.unstaged_changes.remove(&file) else {
            return;
        };

        self.staged_changes.insert(file, changes);
    }

    /// Sets unstaged changes for `file`.
    fn set_unstaged(&mut self, db: &mut dyn Db, file: File, new_text: SourceText) {
        self.originals
            .entry(file)
            .or_insert_with(|| source_text(db, file));

        file.set_source_text_override(db).to(Some(new_text.clone()));
        self.unstaged_changes.insert(file, new_text);
    }

    /// Reverts any unstaged changes and reverts the source text of `file` to
    /// the last staged changed or its original content.
    fn reset_unstaged(&mut self, db: &mut dyn Db, file: File) {
        if self.unstaged_changes.remove(&file).is_none() {
            return;
        }

        // Try to reset to the last staged changes
        let source = if let Some(staged) = self.staged_changes.get(&file) {
            staged
        } else if let Some(original) = self.originals.get(&file) {
            original
        } else {
            // File was never overridden, nothing to do
            return;
        };

        file.set_source_text_override(db).to(Some(source.clone()));
    }

    /// Revert all files with a tracked override back to their original source text.
    fn revert_all(self, db: &mut dyn Db) {
        #[expect(
            clippy::iter_over_hash_type,
            reason = "source text overrides for distinct files are independent"
        )]
        for (file, original) in self.originals {
            file.set_source_text_override(db).to(Some(original));
        }
    }

    /// Discard all edits to `file` and restore its original source text.
    fn revert(&mut self, db: &mut dyn Db, file: File) {
        let Some(original) = self.originals.remove(&file) else {
            return;
        };

        self.staged_changes.remove(&file);
        self.unstaged_changes.remove(&file);
        file.set_source_text_override(db).to(Some(original));
    }

    /// Commits any staged changes.
    fn commit(&mut self, file: File) {
        self.staged_changes.remove(&file);

        if !self.unstaged_changes.contains_key(&file) {
            self.originals.remove(&file);
        }
    }
}

/// A file that's queued for fixing
struct QueuedFile {
    file: File,
    path: SystemPathBuf,
    applied_fixes: usize,
}

impl QueuedFile {
    fn new(file: File, path: &SystemPath) -> Self {
        Self {
            file,
            path: path.to_path_buf(),
            applied_fixes: 0,
        }
    }
}

fn prepare_fixes(
    db: &dyn Db,
    by_file: BTreeMap<File, Vec<&Diagnostic>>,
    fix_mode: FixMode,
    cancellation_token: &CancellationToken,
) -> Result<Vec<(QueuedFile, Vec<ApplicableFix>)>, Canceled> {
    let mut files = Vec::with_capacity(by_file.len());
    for (file, fixable) in by_file {
        let path = file.path(db);
        let Some(path) = path.as_system_path() else {
            tracing::debug!("Skipping read-only file `{path}`");
            continue;
        };

        files.push((QueuedFile::new(file, path), fixable, None));
    }

    if files.is_empty() {
        return Ok(Vec::new());
    }

    // The project check clears closed files' ASTs. Reparse them and plan the edits in
    // parallel, keeping the queue and syntax warnings in file order.
    files
        .par_iter_mut()
        .for_each_with(db.dyn_clone(), |db, (file, fixable, fixes)| {
            if cancellation_token.is_cancelled() {
                return;
            }

            let db = db.as_ref();
            let python_file = db.program_file(file.file).python_file(db);
            let parsed = parsed_module(db, python_file);

            if !parsed.load(db).has_syntax_errors() {
                *fixes = Some(fix_mode.fixes(db, python_file, fixable.iter().copied()));
            }
        });

    if cancellation_token.is_cancelled() {
        return Err(Canceled);
    }

    let mut queue = Vec::with_capacity(files.len());
    for (file, _, fixes) in files {
        let Some(fixes) = fixes else {
            // Match the path formatting used by `UnifiedFile::relative_path`.
            let display_path = file
                .path
                .strip_prefix(db.system().current_directory())
                .unwrap_or(&file.path);
            tracing::warn!("Skipping file `{display_path}` with syntax errors");
            continue;
        };

        if !fixes.is_empty() {
            queue.push((file, fixes));
        }
    }

    Ok(queue)
}

enum CheckResult {
    /// The edits are valid and there are no remaining fixes.
    Checked,
    /// The edits are valid. Apply the remaining fixes in the next iteration.
    Requeue(Vec<ApplicableFix>),
    /// The edits are valid, but there are still fixes after the last iteration.
    DidNotConverge(Diagnostic),
    /// The unstaged edits introduced a syntax error and must be reverted.
    SyntaxError(Diagnostic),
}

fn recheck_files<F>(
    db: &dyn Db,
    changes: Vec<(QueuedFile, usize)>,
    fix_mode: FixMode,
    iteration: usize,
    cancellation_token: &CancellationToken,
    progress: Option<&dyn FixProgress>,
    check_file: &F,
) -> Vec<(QueuedFile, CheckResult)>
where
    F: Fn(&dyn Db, File) -> Vec<Diagnostic> + Sync,
{
    let results = Mutex::new(Vec::with_capacity(changes.len()));

    {
        let outcomes = &results;
        let db = db.dyn_clone();

        rayon::scope(move |scope| {
            for (mut file, applied_fixes) in changes {
                let db = db.dyn_clone();

                scope.spawn(move |_| {
                    if cancellation_token.is_cancelled() {
                        return;
                    }

                    let db = &*db;

                    let python_file = db.program_file(file.file).python_file(db);
                    let parsed = parsed_module(db, python_file);
                    let parsed = parsed.load(db);

                    let result = if parsed.has_syntax_errors() {
                        let diagnostic =
                            create_fix_introduced_syntax_error_diagnostic(db, file.file, &parsed);

                        CheckResult::SyntaxError(diagnostic)
                    } else {
                        let diagnostics = check_file(db, file.file);
                        let fixable = diagnostics.iter().filter(|d| fix_mode.is_fixable(d));
                        let fixes = fix_mode.fixes(db, python_file, fixable.clone());

                        file.applied_fixes += applied_fixes;

                        if fixes.is_empty() {
                            CheckResult::Checked
                        } else if iteration == MAX_ITERATIONS {
                            CheckResult::DidNotConverge(create_too_many_iterations_diagnostics(
                                file.file,
                                fixable.map(|diagnostic| diagnostic.id().as_str()).collect(),
                            ))
                        } else {
                            CheckResult::Requeue(fixes)
                        }
                    };

                    if let Some(progress) = progress
                        && !matches!(result, CheckResult::Requeue(_))
                    {
                        progress.file_finished();
                    }

                    outcomes.lock().unwrap().push((file, result));
                });
            }
        });
    }

    results.into_inner().unwrap()
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;
    use ruff_db::Db as _;
    use ruff_db::cancellation::CancellationTokenSource;
    use ruff_db::diagnostic::render::{FullRenderer, Renderer};
    use ruff_db::diagnostic::{
        Annotation, Diagnostic, DiagnosticId, DisplayDiagnosticConfig, Severity, Span,
    };
    use ruff_db::files::{File, system_path_to_file};
    use ruff_db::parsed::parsed_module;
    use ruff_db::source::source_text;
    use ruff_db::system::SystemPath;
    use ruff_diagnostics::{Applicability, Edit, Fix};
    use ruff_text_size::{TextLen as _, TextRange, TextSize};
    use std::collections::BTreeMap;
    use std::fmt::Write as _;
    use std::sync::Mutex;

    use super::{FixAllResult, FixProgress, suppress_all_diagnostics};
    use crate::Db;
    use crate::db::tests::TestDbBuilder;
    use crate::fixes::{FixMode, fix_all};
    use crate::is_unused_ignore_comment_lint;

    #[test]
    fn simple_suppression() {
        assert_snapshot!(
            suppress_all_in(r#"
                a = b + 10"#
        ),
         @"
        Added 1 suppressions

        ## Fixed source

        ```py
        a = b + 10  # ty: ignore[unresolved-reference]
        ```
        ");
    }

    #[test]
    fn multiple_suppressions_same_code() {
        assert_snapshot!(
            suppress_all_in(r#"
                a = b + 10 + c"#
        ),
         @"
        Added 2 suppressions

        ## Fixed source

        ```py
        a = b + 10 + c  # ty: ignore[unresolved-reference]
        ```
        ");
    }

    #[test]
    fn multiple_suppressions_different_codes() {
        assert_snapshot!(
            suppress_all_in(r#"
                import sys
                a = b + 10 + sys.veeersion"#
        ),
         @"
        Added 2 suppressions

        ## Fixed source

        ```py
        import sys
        a = b + 10 + sys.veeersion  # ty: ignore[missing-attribute, unresolved-reference]
        ```
        ");
    }

    #[test]
    fn dont_fix_unused_ignore() {
        assert_snapshot!(
            suppress_all_in(r#"
                import sys
                a = 5 + 10  # ty: ignore[unresolved-reference]"#
        ),
         @"
        Added 0 suppressions

        ## Fixed source

        ```py
        import sys
        a = 5 + 10  # ty: ignore[unresolved-reference]
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` directive
         --> test.py:2:13
          |
        1 | import sys
        2 | a = 5 + 10  # ty: ignore[unresolved-reference]
          |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        help: Remove the unused suppression comment
          |
        1 | import sys
          - a = 5 + 10  # ty: ignore[unresolved-reference]
        2 + a = 5 + 10
          |
        ");
    }

    #[test]
    fn dont_fix_files_containing_syntax_errors() {
        assert_snapshot!(
            suppress_all_in(r#"
                import sys
                a = x +
                "#
        ),
         @"
        Added 0 suppressions

        ## Fixed source

        ```py
        import sys
        a = x +
        ```

        ## Diagnostics after applying fixes

        error[unresolved-reference]: Name `x` used when not defined
         --> test.py:2:5
          |
        1 | import sys
        2 | a = x +
          |     ^

        error[invalid-syntax]: Expected an expression
         --> test.py:2:8
          |
        1 | import sys
        2 | a = x +
          |        ^
        ");
    }

    #[test]
    fn arguments() {
        assert_snapshot!(
            suppress_all_in(r#"
                def test(a, b):
                    pass


                test(
                    a = 10,
                    c = "unknown"
                )
                "#
        ),
         @r#"
        Added 2 suppressions

        ## Fixed source

        ```py
        def test(a, b):
            pass


        test(
            a = 10,
            c = "unknown"  # ty: ignore[unknown-argument]
        )  # ty: ignore[missing-argument]
        ```
        "#);
    }

    // A same-code suppression inserted at the end of a narrower multiline range can land on the
    // start line of a wider multiline range, which makes the wider range's own suppression
    // redundant.
    #[test]
    fn same_code_multiline_suppressions_with_different_ranges_can_become_redundant() {
        assert_snapshot!(
            suppress_all_in(r#"
                from typing import TypeAlias

                JsonValue: TypeAlias = dict[str, "JsonValue"] | list["JsonValue"] | int | str


                def get_data() -> dict[str, JsonValue]:
                    return {"home_assistant": {"entities": [{"entity_id": "sensor.test"}]}}


                def f() -> None:
                    diag = get_data()
                    diag["home_assistant"]["entities"] = sorted(
                        diag["home_assistant"]["entities"], key=lambda ent: ent["entity_id"]
                    )
                "#
        ),
         @r#"
        Added 7 suppressions

        ## Fixed source

        ```py
        from typing import TypeAlias

        JsonValue: TypeAlias = dict[str, "JsonValue"] | list["JsonValue"] | int | str


        def get_data() -> dict[str, JsonValue]:
            return {"home_assistant": {"entities": [{"entity_id": "sensor.test"}]}}


        def f() -> None:
            diag = get_data()
            diag["home_assistant"]["entities"] = sorted(  # ty: ignore[invalid-assignment]
                diag["home_assistant"]["entities"], key=lambda ent: ent["entity_id"]  # ty: ignore[invalid-argument-type, not-subscriptable]
            )  # ty: ignore[no-matching-overload]
        ```
        "#);
    }

    #[test]
    fn add_ignore_deduplicates_existing_edit_against_planned_start_line() {
        assert_snapshot!(
            suppress_all_in(r#"
                from typing import TypeAlias

                JsonValue: TypeAlias = dict[str, "JsonValue"] | list["JsonValue"] | int | str


                def get_data() -> dict[str, JsonValue]:
                    return {"home_assistant": {"entities": [{"entity_id": "sensor.test"}]}}


                def f() -> None:
                    diag = get_data()
                    diag["home_assistant"]["entities"] = sorted(
                        diag["home_assistant"]["entities"], key=lambda ent: ent["entity_id"]
                    ); missing  # ty: ignore[unresolved-reference]
                "#),
            @r#"
        Added 7 suppressions

        ## Fixed source

        ```py
        from typing import TypeAlias

        JsonValue: TypeAlias = dict[str, "JsonValue"] | list["JsonValue"] | int | str


        def get_data() -> dict[str, JsonValue]:
            return {"home_assistant": {"entities": [{"entity_id": "sensor.test"}]}}


        def f() -> None:
            diag = get_data()
            diag["home_assistant"]["entities"] = sorted(  # ty: ignore[invalid-assignment]
                diag["home_assistant"]["entities"], key=lambda ent: ent["entity_id"]  # ty: ignore[invalid-argument-type, not-subscriptable]
            ); missing  # ty: ignore[unresolved-reference, no-matching-overload]
        ```
        "#
        );
    }

    #[test]
    fn return_type() {
        assert_snapshot!(
            suppress_all_in(r#"class A:
    def test(self, b: int) -> str:
        return "test"


class B(A):
    def test(
        self,
        b: str
    ) -> A.b:
        pass"#
        ),
         @r#"
        Added 2 suppressions

        ## Fixed source

        ```py
        class A:
            def test(self, b: int) -> str:
                return "test"


        class B(A):
            def test(
                self,
                b: str
            ) -> A.b:  # ty: ignore[incompatible-method-override, missing-attribute]
                pass
        ```
        "#);
    }

    #[test]
    fn existing_ty_ignore() {
        assert_snapshot!(
            suppress_all_in(r#"class A:
    def test(self, b: int) -> str:
        return "test"


class B(A):
    def test(  # ty:ignore[unresolved-reference]
        self,
        b: str
    ) -> A.b:
        pass"#
        ),
         @r#"
        Added 2 suppressions

        ## Fixed source

        ```py
        class A:
            def test(self, b: int) -> str:
                return "test"


        class B(A):
            def test(  # ty:ignore[unresolved-reference, incompatible-method-override]
                self,
                b: str
            ) -> A.b:  # ty: ignore[missing-attribute]
                pass
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` directive: 'unresolved-reference'
         --> test.py:7:28
          |
        6 | class B(A):
        7 |     def test(  # ty:ignore[unresolved-reference, incompatible-method-override]
          |                            ^^^^^^^^^^^^^^^^^^^^
        8 |         self,
        9 |         b: str
          |
        help: Remove the unused suppression code
          |
        6 | class B(A):
          -     def test(  # ty:ignore[unresolved-reference, incompatible-method-override]
        7 +     def test(  # ty:ignore[incompatible-method-override]
        8 |         self,
          |
        "#);
    }

    #[test]
    fn add_ignore_updates_empty_same_line_suppression() {
        assert_snapshot!(
            suppress_all_in(r#"
                value = missing  # ty: ignore[]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        value = missing  # ty: ignore[unresolved-reference]
        ```
        "
        );
    }

    #[test]
    fn add_ignore_does_not_append_to_trailing_reason() {
        assert_snapshot!(
            suppress_all_in(r#"
                value = missing  # ty: ignore[] tracked by [123]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        value = missing  # ty: ignore[] tracked by [123]  # ty: ignore[unresolved-reference]
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` without a code
         --> test.py:1:18
          |
        1 | value = missing  # ty: ignore[] tracked by [123]  # ty: ignore[unresolved-reference]
          |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        help: Remove the unused suppression comment
          |
          - value = missing  # ty: ignore[] tracked by [123]  # ty: ignore[unresolved-reference]
        1 + value = missing  # ty: ignore[unresolved-reference]
          |
        "
        );
    }

    #[test]
    fn add_ignore_prefers_editable_outer_suppression_over_inner_with_reason() {
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                # ty: ignore[]
                values = [
                    # ty: ignore[] tracked by [123]
                    missing,
                ]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        seen_code = True
        # ty: ignore[unresolved-reference]
        values = [
            # ty: ignore[] tracked by [123]
            missing,
        ]
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` without a code
         --> test.py:4:5
          |
        2 | # ty: ignore[unresolved-reference]
        3 | values = [
        4 |     # ty: ignore[] tracked by [123]
          |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        5 |     missing,
        6 | ]
          |
        help: Remove the unused suppression comment
          |
        3 | values = [
          -     # ty: ignore[] tracked by [123]
        4 |     missing,
          |
        "
        );
    }

    #[test]
    fn add_ignore_matches_existing_suppression_against_diagnostic_range() {
        // The first suppression is intentional: `not-a-rule` has no indexed suppression, and
        // repeatedly extending the final suppression can't suppress a diagnostic before it.
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                # ty: ignore[] # ty: ignore[not-a-rule] # ty: ignore[division-by-zero]
                value = 1 / 0
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        seen_code = True
        # ty: ignore[unknown-rule-in-ignore-comment] # ty: ignore[not-a-rule] # ty: ignore[division-by-zero]
        value = 1 / 0
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` directive
         --> test.py:2:71
          |
        1 | seen_code = True
        2 | # ty: ignore[unknown-rule-in-ignore-comment] # ty: ignore[not-a-rule] # ty: ignore[division-by-zero]
          |                                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        3 | value = 1 / 0
          |
        help: Remove the unused suppression comment
          |
        1 | seen_code = True
          - # ty: ignore[unknown-rule-in-ignore-comment] # ty: ignore[not-a-rule] # ty: ignore[division-by-zero]
        2 + # ty: ignore[unknown-rule-in-ignore-comment] # ty: ignore[not-a-rule]
        3 | value = 1 / 0
          |
        "
        );
    }

    #[test]
    fn add_ignore_prefers_same_line_suppression_over_outer_own_line() {
        assert_snapshot!(
            suppress_all_in(r#"
                # ty: ignore[invalid-assignment]
                values: tuple[int] = [missing]  # ty: ignore[]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        # ty: ignore[invalid-assignment]
        values: tuple[int] = [missing]  # ty: ignore[unresolved-reference]
        ```
        "
        );
    }

    #[test]
    fn add_ignore_groups_diagnostics_for_same_line_suppression() {
        assert_snapshot!(
            suppress_all_in(r#"
                def f() -> str: return ""

                result: int = f(missing)  # ty: ignore[division-by-zero]
                "#),
            @r#"
        Added 3 suppressions

        ## Fixed source

        ```py
        def f() -> str: return ""

        result: int = f(missing)  # ty: ignore[division-by-zero, invalid-assignment, too-many-positional-arguments, unresolved-reference]
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` directive: 'division-by-zero'
         --> test.py:3:40
          |
        1 | def f() -> str: return ""
        2 |
        3 | result: int = f(missing)  # ty: ignore[division-by-zero, invalid-assignment, too-many-positional-arguments, unresolved-reference]
          |                                        ^^^^^^^^^^^^^^^^
        help: Remove the unused suppression code
          |
        2 |
          - result: int = f(missing)  # ty: ignore[division-by-zero, invalid-assignment, too-many-positional-arguments, unresolved-reference]
        3 + result: int = f(missing)  # ty: ignore[invalid-assignment, too-many-positional-arguments, unresolved-reference]
          |
        "#
        );
    }

    #[test]
    fn add_ignore_groups_suppression_matched_at_start_and_end() {
        assert_snapshot!(
            suppress_all_in(r#"
                def f(a: int, b: int, c: int) -> None: ...

                f(
                    "a" +
                    # ty: ignore[]
                    "b", "c", missing
                )
                "#),
            @r#"
        Added 3 suppressions

        ## Fixed source

        ```py
        def f(a: int, b: int, c: int) -> None: ...

        f(
            "a" +
            # ty: ignore[invalid-argument-type, unresolved-reference]
            "b", "c", missing
        )
        ```
        "#
        );
    }

    #[test]
    fn add_ignore_updates_inner_own_line_suppression() {
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                values = [
                    # ty: ignore[]
                    missing,
                ]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        seen_code = True
        values = [
            # ty: ignore[unresolved-reference]
            missing,
        ]
        ```
        "
        );
    }

    #[test]
    fn add_ignore_updates_preceding_own_line_suppressions() {
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                # ty: ignore[]
                value = missing

                def f(a: int, b: int) -> list[int]: return []

                # ty: ignore[invalid-assignment]
                values: tuple[int] = f(
                    missing,
                    "bad",
                )
                "#),
            @r#"
        Added 3 suppressions

        ## Fixed source

        ```py
        seen_code = True
        # ty: ignore[unresolved-reference]
        value = missing

        def f(a: int, b: int) -> list[int]: return []

        # ty: ignore[invalid-assignment, invalid-argument-type, unresolved-reference]
        values: tuple[int] = f(
            missing,
            "bad",
        )
        ```
        "#
        );
    }

    #[test]
    fn add_ignore_does_not_make_nested_suppression_unused() {
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                # ty: ignore[]
                values = [
                    # ty: ignore[unresolved-reference]
                    missing,
                    absent,
                ]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        seen_code = True
        # ty: ignore[unresolved-reference]
        values = [
            # ty: ignore[unresolved-reference]
            missing,
            absent,
        ]
        ```
        "
        );
    }

    #[test]
    fn add_ignore_keeps_disjoint_start_suppression_used() {
        assert_snapshot!(
            suppress_all_in(r#"
                def f(a: int, b: int) -> None: pass
                def g(a: int, b: int) -> int: return 0

                f(  # ty: ignore[missing-argument]
                    g(missing))  # ty: ignore[unresolved-reference]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        def f(a: int, b: int) -> None: pass
        def g(a: int, b: int) -> int: return 0

        f(  # ty: ignore[missing-argument]
            g(missing))  # ty: ignore[unresolved-reference, missing-argument]
        ```
        "
        );
    }

    #[test]
    fn add_ignore_reconciles_nested_same_code_edits() {
        assert_snapshot!(
            suppress_all_in(r#"
                def f(a: int, b: int, c: int) -> None: pass
                def g(a: int, b: int) -> int: return 0

                seen_code = True
                # ty: ignore[unresolved-reference]
                f(
                    missing,
                    g("bad"))  # ty: ignore[invalid-argument-type]
                "#),
            @r#"
        Added 2 suppressions

        ## Fixed source

        ```py
        def f(a: int, b: int, c: int) -> None: pass
        def g(a: int, b: int) -> int: return 0

        seen_code = True
        # ty: ignore[unresolved-reference]
        f(
            missing,
            g("bad"))  # ty: ignore[invalid-argument-type, missing-argument]
        ```
        "#
        );
    }

    #[test]
    fn add_ignore_updates_nested_and_outer_suppressions() {
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                # ty: ignore[too-many-positional-arguments]
                values = [
                    # ty: ignore[invalid-argument-type]
                    missing,
                    absent,
                ]
                "#),
            @"
        Added 2 suppressions

        ## Fixed source

        ```py
        seen_code = True
        # ty: ignore[too-many-positional-arguments, unresolved-reference]
        values = [
            # ty: ignore[invalid-argument-type, unresolved-reference]
            missing,
            absent,
        ]
        ```

        ## Diagnostics after applying fixes

        warning[unused-ignore-comment]: Unused `ty: ignore` directive: 'too-many-positional-arguments'
         --> test.py:2:14
          |
        1 | seen_code = True
        2 | # ty: ignore[too-many-positional-arguments, unresolved-reference]
          |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        3 | values = [
        4 |     # ty: ignore[invalid-argument-type, unresolved-reference]
          |
        help: Remove the unused suppression code
          |
        1 | seen_code = True
          - # ty: ignore[too-many-positional-arguments, unresolved-reference]
        2 + # ty: ignore[unresolved-reference]
        3 | values = [
          |

        warning[unused-ignore-comment]: Unused `ty: ignore` directive: 'invalid-argument-type'
         --> test.py:4:18
          |
        2 | # ty: ignore[too-many-positional-arguments, unresolved-reference]
        3 | values = [
        4 |     # ty: ignore[invalid-argument-type, unresolved-reference]
          |                  ^^^^^^^^^^^^^^^^^^^^^
        5 |     missing,
        6 |     absent,
          |
        help: Remove the unused suppression code
          |
        3 | values = [
          -     # ty: ignore[invalid-argument-type, unresolved-reference]
        4 +     # ty: ignore[unresolved-reference]
        5 |     missing,
          |
        "
        );
    }

    #[test]
    fn add_ignore_reuses_outer_suppression_with_nested_blanket() {
        assert_snapshot!(
            suppress_all_in(r#"
                def f(value: int) -> int: return value

                seen_code = True
                # ty: ignore[invalid-assignment]
                values: tuple[int] = [
                    # ty: ignore
                    f("bad"),
                    absent,
                ]
                "#),
            @r#"
        Added 1 suppressions

        ## Fixed source

        ```py
        def f(value: int) -> int: return value

        seen_code = True
        # ty: ignore[invalid-assignment, unresolved-reference]
        values: tuple[int] = [
            # ty: ignore
            f("bad"),
            absent,
        ]
        ```
        "#
        );
    }

    #[test]
    fn add_ignore_keeps_nested_blanket_used_for_same_code() {
        assert_snapshot!(
            suppress_all_in(r#"
                seen_code = True
                # ty: ignore[]
                values = [
                    # ty: ignore
                    missing,
                    absent,
                ]
                "#),
            @"
        Added 1 suppressions

        ## Fixed source

        ```py
        seen_code = True
        # ty: ignore[unresolved-reference]
        values = [
            # ty: ignore
            missing,
            absent,
        ]
        ```
        "
        );
    }

    #[derive(Default)]
    struct SingleFileProgress(Mutex<Vec<&'static str>>);

    impl SingleFileProgress {
        fn assert_finished(self) {
            assert_eq!(
                self.0.into_inner().unwrap(),
                ["fixing", "finished", "writing"]
            );
        }
    }

    impl FixProgress for SingleFileProgress {
        fn start_fixing(&self, files: usize) {
            assert_eq!(files, 1);
            self.0.lock().unwrap().push("fixing");
        }

        fn file_finished(&self) {
            self.0.lock().unwrap().push("finished");
        }

        fn start_writing(&self) {
            self.0.lock().unwrap().push("writing");
        }
    }

    /// Only discard edits to files whose fixes fail to converge.
    #[test]
    fn fix_non_convergence() {
        const LINT_ID: DiagnosticId = DiagnosticId::lint("unsatisfiable-lint");

        let mut db = TestDbBuilder::new()
            .with_file("fixed.py", "c = 10")
            .with_file("cycling.py", "c = 10")
            .build()
            .unwrap();

        let fixed = system_path_to_file(&db, "fixed.py").unwrap();
        let cycling = system_path_to_file(&db, "cycling.py").unwrap();

        // Both files rename `c` to `a`. Only cycling.py keeps alternating between
        // `a` and `b`, so no iteration can restore its original contents.
        let check_file = |db: &dyn Db, file: File| {
            let text = source_text(db, file);
            if file == fixed && text.starts_with('a') {
                return Vec::new();
            }

            let new_name = if text.starts_with('a') { "b" } else { "a" };
            let variable_range = TextRange::new(TextSize::new(0), TextSize::new(1));
            let mut diag = Diagnostic::new(LINT_ID, Severity::Warning, "Rename the variable");
            diag.annotate(Annotation::primary(
                Span::from(file).with_range(variable_range),
            ));
            diag.set_fix(Fix::safe_edit(Edit::range_replacement(
                new_name.to_string(),
                variable_range,
            )));

            vec![diag]
        };

        let mut initial_diagnostics = check_file(&db, fixed);
        initial_diagnostics.extend(check_file(&db, cycling));

        let cancellation_token_source = CancellationTokenSource::new();

        let fixes = fix_all(
            &mut db,
            initial_diagnostics,
            FixMode::ApplyFixes(Applicability::Safe),
            &cancellation_token_source.token(),
            None,
            check_file,
        )
        .expect("operation never gets cancelled");

        let convergence_diagnostic = single_fix_error(fixes, 1);
        assert_snapshot!(convergence_diagnostic.headline_message(), @"Fixes failed to converge after 10 iterations.");

        assert_eq!(&*source_text(&db, cycling), "c = 10");
        let metadata = db
            .system()
            .path_metadata(SystemPath::new("cycling.py"))
            .unwrap();
        assert_eq!(metadata.revision(), cycling.revision(&db));

        let written = db
            .system()
            .read_to_string(SystemPath::new("fixed.py"))
            .unwrap();
        assert_eq!(written, "a = 10");
    }

    /// Tests that `fix_all` reverts fixes that introduce a syntax error.
    #[test]
    fn fix_syntax_error() {
        const LINT_ID: DiagnosticId = DiagnosticId::lint("with-faulty-fix");

        let mut db = TestDbBuilder::new()
            .with_file("test.py", "a = 10")
            .build()
            .unwrap();

        let file = system_path_to_file(&db, "test.py").unwrap();

        // The first rename succeeds. The second introduces a syntax error.
        let check_file = |db: &dyn Db, file: File| {
            let text = source_text(db, file);

            let message = if text.contains('a') {
                "Variable `a` should be named `b`."
            } else {
                "Variable `b` should be named `c`."
            };

            let mut diag = Diagnostic::new(LINT_ID, Severity::Warning, message);

            let variable_range = TextRange::new(TextSize::new(0), TextSize::new(1));

            diag.annotate(Annotation::primary(
                Span::from(file).with_range(variable_range),
            ));

            let edit = if text.contains('a') {
                Edit::range_replacement("b".to_string(), variable_range)
            } else {
                // Insert an extra `=`, resulting in a syntax error
                Edit::range_replacement("c =".to_string(), variable_range)
            };

            diag.set_fix(Fix::safe_edit(edit));

            vec![diag]
        };

        let initial_diagnostics = check_file(&db, file);

        let cancellation_token_source = CancellationTokenSource::new();
        let progress = SingleFileProgress::default();

        let fixes = fix_all(
            &mut db,
            initial_diagnostics,
            FixMode::ApplyFixes(Applicability::Safe),
            &cancellation_token_source.token(),
            Some(&progress),
            check_file,
        )
        .expect("operation never gets cancelled");

        progress.assert_finished();

        let syntax_error = single_fix_error(fixes, 1);
        assert_snapshot!(syntax_error.headline_message(), @"Applying fixes introduced a syntax error. Reverting changes.");

        // It should revert the source to the last known error free version.
        assert_eq!(&*source_text(&db, file), "b = 10");
    }

    #[test]
    fn fix_cancellation_reverts_changes() {
        const LINT_ID: DiagnosticId = DiagnosticId::lint("rename-a-to-b");

        let mut db = TestDbBuilder::new()
            .with_file("test.py", "a = 10")
            .build()
            .unwrap();

        let file = system_path_to_file(&db, "test.py").unwrap();

        let cancellation_token_source = CancellationTokenSource::new();

        let create_diagnostics = |file: File| {
            let mut diag = Diagnostic::new(
                LINT_ID,
                Severity::Warning,
                "Variable `a` should be named `b`.",
            );

            let variable_range = TextRange::new(TextSize::new(0), TextSize::new(1));

            diag.annotate(Annotation::primary(
                Span::from(file).with_range(variable_range),
            ));
            diag.set_fix(Fix::safe_edit(Edit::range_replacement(
                "b".to_string(),
                variable_range,
            )));

            vec![diag]
        };

        let initial_diagnostics = create_diagnostics(file);

        let check_file = |_: &dyn Db, file: File| {
            // Normally, this would happen on another thread but we do it here for simplicity.
            cancellation_token_source.cancel();

            create_diagnostics(file)
        };

        let result = fix_all(
            &mut db,
            initial_diagnostics,
            FixMode::ApplyFixes(Applicability::Safe),
            &cancellation_token_source.token(),
            None,
            check_file,
        );

        assert!(matches!(result, Err(ruff_db::cancellation::Canceled)));

        // Cancellation should revert any staged or unstaged source text overrides.
        assert_eq!(&*source_text(&db, file), "a = 10");
    }

    #[test]
    fn fix_overlapping_diagnostics_requires_multiple_iterations() {
        let mut db = TestDbBuilder::new()
            .with_file(
                "test.py",
                "from typing import List, Optional\n\
                 value: Optional[List[int]] = None\n\
                ",
            )
            .build()
            .unwrap();

        let file = system_path_to_file(&db, "test.py").unwrap();

        // Simulates two overlapping typing-modernization diagnostics for
        // `Optional[List[int]]`: one rewrites the outer `Optional[...]` to `... | None`, while
        // the other rewrites the nested `List[int]` to `list[int]` and, on the next pass,
        // removes the now-unused `List` import. Because `List[int]` is nested inside
        // `Optional[List[int]]`, only the outer rewrite can apply in the first iteration.
        let check_file = |db: &dyn Db, file: File| {
            let text = source_text(db, file);

            let range_of = |needle: &str| {
                let start = TextSize::try_from(text.find(needle).unwrap_or_else(|| {
                    panic!("Expected `{needle}` in source:\n{}", text.as_str());
                }))
                .unwrap();
                let end = start + needle.text_len();
                TextRange::new(start, end)
            };

            let use_builtin_list_diagnostic = |file: File| {
                let mut list = Diagnostic::new(
                    DiagnosticId::lint("use-builtin-list"),
                    Severity::Warning,
                    "Use `list` instead of `List`.",
                );
                let list_range = range_of("List[int]");
                list.annotate(Annotation::primary(Span::from(file).with_range(list_range)));
                (list, list_range)
            };

            // Iteration 0: Replace `Optional[List[int]]` with `List[int] | None`
            if text.contains("Optional[List[int]]") {
                let mut optional = Diagnostic::new(
                    DiagnosticId::lint("use-pep604-optional"),
                    Severity::Warning,
                    "Use PEP 604 syntax for `Optional`.",
                );
                let optional_range = range_of("Optional[List[int]]");
                optional.annotate(Annotation::primary(
                    Span::from(file).with_range(optional_range),
                ));
                optional.set_fix(Fix::safe_edit(Edit::range_replacement(
                    "List[int] | None".to_string(),
                    optional_range,
                )));

                // This fix overlaps with `Optional[List[int]]` but the `Optional` fix applies
                // first because its `range.start` sorts before `List[int]`.
                let (mut list, list_range) = use_builtin_list_diagnostic(file);
                list.set_fix(Fix::safe_edit(Edit::range_replacement(
                    "list[int]".to_string(),
                    list_range,
                )));

                vec![optional, list]
            }
            // Iteration 2, replace `List[int] | None` with `list[int] | None`
            else if text.contains("List[int] | None") {
                let (mut list, list_range) = use_builtin_list_diagnostic(file);
                list.set_fix(Fix::safe_edits(
                    Edit::range_replacement("list[int]".to_string(), list_range),
                    [Edit::range_replacement(
                        "from typing import Optional".to_string(),
                        range_of("from typing import List, Optional"),
                    )],
                ));

                vec![list]
            } else {
                Vec::new()
            }
        };

        let initial_diagnostics = check_file(&db, file);

        let cancellation_token_source = CancellationTokenSource::new();
        let progress = SingleFileProgress::default();

        let fixes = fix_all(
            &mut db,
            initial_diagnostics,
            FixMode::ApplyFixes(Applicability::Safe),
            &cancellation_token_source.token(),
            Some(&progress),
            check_file,
        )
        .expect("operation never gets cancelled");

        progress.assert_finished();

        assert!(matches!(fixes, FixAllResult::Fixed { count: 2, errors } if errors.is_empty()));
        assert_eq!(
            &*source_text(&db, file),
            "from typing import Optional\n\
             value: list[int] | None = None\n\
            "
        );
    }

    #[track_caller]
    fn single_fix_error(result: FixAllResult, expected_count: usize) -> Diagnostic {
        let FixAllResult::Fixed { count, errors } = result else {
            panic!("Expected ty to attempt the fix");
        };

        assert_eq!(count, expected_count);

        let [error]: [Diagnostic; 1] = errors.try_into().expect("Expected a single fix error");
        assert_eq!(error.id(), DiagnosticId::InternalError);

        error
    }

    #[track_caller]
    fn suppress_all_in(source: &str) -> String {
        let mut db = TestDbBuilder::new()
            .with_file(
                "test.py",
                ruff_python_trivia::textwrap::dedent(source).trim(),
            )
            .build()
            .unwrap();

        let file = system_path_to_file(&db, "test.py").unwrap();

        let parsed_before = parsed_module(&db, db.program_file(file).python_file(&db));
        let had_syntax_errors = parsed_before.load(&db).has_syntax_errors();

        let diagnostics = db.check_file(file);
        let total_diagnostics = diagnostics.len();

        let mut unsuppressible = BTreeMap::new();
        let mut suppressible_count = 0;
        for diagnostic in &diagnostics {
            if FixMode::Suppress.is_fixable(diagnostic) {
                suppressible_count += 1;
            } else {
                *unsuppressible.entry(diagnostic.id()).or_insert(0usize) += 1;
            }
        }

        let cancellation_token_source = CancellationTokenSource::new();
        let fixes = suppress_all_diagnostics(
            &mut db,
            diagnostics,
            &cancellation_token_source.token(),
            None,
        )
        .expect("operation never gets cancelled");

        let (fixed_count, remaining) = match fixes {
            FixAllResult::Unchanged(diagnostics) => (0, diagnostics),
            FixAllResult::Fixed { count, errors } => {
                assert!(errors.is_empty());
                (count, db.check_file(file))
            }
        };

        if had_syntax_errors {
            assert_eq!(fixed_count, 0);
            assert_eq!(remaining.len(), total_diagnostics);
        } else {
            assert_eq!(fixed_count, suppressible_count);

            for diagnostic in &remaining {
                assert!(!FixMode::Suppress.is_fixable(diagnostic));

                let id = diagnostic.id();
                let expected = unsuppressible.entry(id).or_default();
                assert!(*expected > 0, "Unexpected diagnostic: {id:?}");
                *expected -= 1;
            }

            // Adding a code to an empty suppression also resolves its
            // `unused-ignore-comment`, without adding another suppression.
            for (id, missing) in unsuppressible {
                if !id.as_lint().is_some_and(is_unused_ignore_comment_lint) {
                    assert_eq!(missing, 0, "Missing diagnostic: {id:?}");
                }
            }
        }

        File::sync_path(&mut db, SystemPath::new("test.py"));

        let fixed = source_text(&db, file);

        let parsed = parsed_module(&db, db.program_file(file).python_file(&db));
        let parsed = parsed.load(&db);

        // Reading the written file should give the same diagnostics as the source override.
        assert_eq!(db.check_file(file), remaining);

        let mut output = String::new();

        writeln!(
            output,
            "Added {} suppressions\n\n## Fixed source\n\n```py\n{}\n```\n",
            fixed_count,
            fixed.as_str()
        )
        .unwrap();

        if !remaining.is_empty() {
            writeln!(
                output,
                "## Diagnostics after applying fixes\n\n{diagnostics}\n",
                diagnostics =
                    FullRenderer::new(&db, &DisplayDiagnosticConfig::new("ty")).display(&remaining)
            )
            .unwrap();
        }

        assert!(
            !parsed.has_syntax_errors() || had_syntax_errors,
            "Fixed introduced syntax errors\n\n{output}"
        );

        output
    }
}
