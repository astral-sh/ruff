use std::borrow::Cow;

use ruff_notebook::NotebookIndex;

use crate::diagnostic::{
    Diagnostic, DiagnosticSource, DisplayDiagnosticConfig, Severity, UnifiedFile,
    stylesheet::{DiagnosticStylesheet, fmt_styled, fmt_with_hyperlink},
};

use super::{FileResolver, Renderer};

pub struct ConciseRenderer<'a> {
    resolver: &'a dyn FileResolver,
    config: &'a DisplayDiagnosticConfig,
}

/// Rendering data cached for the most recent file in a batch of concise diagnostics.
///
/// Diagnostics usually arrive in file order, so a single entry covers the common case.
/// The renderer compares [`UnifiedFile`] values because two snapshots with the same
/// path can map the same byte offset to different lines.
struct CurrentFile<'a> {
    file: &'a UnifiedFile,
    path: Cow<'a, str>,
    /// Loaded on the first span with a range. Whole-file spans need only the path.
    source: Option<(DiagnosticSource, Option<NotebookIndex>)>,
}

impl<'a> ConciseRenderer<'a> {
    pub fn new(resolver: &'a dyn FileResolver, config: &'a DisplayDiagnosticConfig) -> Self {
        Self { resolver, config }
    }
}

impl Renderer for ConciseRenderer<'_> {
    fn render(&self, f: &mut std::fmt::Formatter, diagnostics: &[Diagnostic]) -> std::fmt::Result {
        let stylesheet = if self.config.color {
            DiagnosticStylesheet::styled().hyperlinks(self.config.hyperlinks)
        } else {
            DiagnosticStylesheet::plain()
        };

        let sep = fmt_styled(":", stylesheet.separator);
        let mut current: Option<CurrentFile<'_>> = None;
        for diag in diagnostics {
            if self.config.is_canceled() {
                return Ok(());
            }

            if let Some(span) = diag.primary_span_ref() {
                let file = span.file();
                let current = match &mut current {
                    Some(current) if current.file == file => current,
                    _ => current.insert(CurrentFile {
                        file,
                        path: file.relative_path(self.resolver).to_string_lossy(),
                        source: None,
                    }),
                };
                write!(f, "{}", fmt_styled(&current.path, stylesheet.emphasis))?;
                if let Some(range) = span.range() {
                    let (diagnostic_source, notebook_index) =
                        current.source.get_or_insert_with(|| {
                            (
                                file.diagnostic_source(self.resolver),
                                self.resolver.notebook_index(file),
                            )
                        });
                    let start = diagnostic_source
                        .as_source_code()
                        .line_column(range.start());

                    if let Some(notebook_index) = notebook_index {
                        write!(
                            f,
                            "{sep}cell {cell}{sep}{line}{sep}{col}",
                            cell = notebook_index.cell(start.line).unwrap_or_default(),
                            line = notebook_index.cell_row(start.line).unwrap_or_default(),
                            col = start.column,
                        )?;
                    } else {
                        write!(
                            f,
                            "{sep}{line}{sep}{col}",
                            line = start.line,
                            col = start.column,
                        )?;
                    }
                }
                write!(f, "{sep} ")?;
            }

            let use_name = self.config.preview && !self.config.prefer_rule_codes;
            if self.config.hide_severity {
                if !use_name && let Some(code) = diag.secondary_code() {
                    write!(
                        f,
                        "{code} ",
                        code = fmt_styled(
                            fmt_with_hyperlink(&code, diag.documentation_url(), &stylesheet),
                            stylesheet.secondary_code
                        )
                    )?;
                } else {
                    write!(
                        f,
                        "{id}: ",
                        id = fmt_styled(
                            fmt_with_hyperlink(
                                &diag.inner.id,
                                diag.documentation_url(),
                                &stylesheet
                            ),
                            stylesheet.secondary_code
                        )
                    )?;
                }
            } else {
                let (severity, severity_style) = match diag.severity() {
                    Severity::Hint => ("hint", stylesheet.info),
                    Severity::Info => ("info", stylesheet.info),
                    Severity::Warning => ("warning", stylesheet.warning),
                    Severity::Error => ("error", stylesheet.error),
                    Severity::Fatal => ("fatal", stylesheet.error),
                };
                let id = if use_name {
                    diag.id().as_str()
                } else {
                    diag.secondary_code_or_id()
                };
                write!(
                    f,
                    "{severity}[{id}] ",
                    severity = fmt_styled(severity, severity_style),
                    id = fmt_styled(
                        fmt_with_hyperlink(id, diag.documentation_url(), &stylesheet),
                        stylesheet.emphasis
                    )
                )?;
            }
            if self.config.show_fix_status {
                // Do not display an indicator for inapplicable fixes
                if diag.has_applicable_fix(self.config.fix_applicability) {
                    write!(f, "[{fix}] ", fix = fmt_styled("*", stylesheet.separator))?;
                }
            }

            writeln!(f, "{message}", message = diag.concise_message())?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use ruff_diagnostics::Applicability;
    use ruff_source_file::SourceFileBuilder;
    use ruff_text_size::{TextRange, TextSize};

    use super::{ConciseRenderer, Renderer};
    use crate::diagnostic::render::DummyFileResolver;
    use crate::diagnostic::render::tests::{
        DiagnosticFormat, TestEnvironment, create_diagnostics, create_notebook_diagnostics,
        create_syntax_error_diagnostics,
    };
    use crate::diagnostic::{
        Annotation, Diagnostic, DiagnosticId, DisplayDiagnosticConfig, Severity, Span,
    };

    #[test]
    fn output() {
        let (env, diagnostics) = create_diagnostics(DiagnosticFormat::Concise);
        insta::assert_snapshot!(env.render_diagnostics(&diagnostics), @"
        fib.py:1:8: error[F401] `os` imported but unused
        fib.py:6:5: error[F841] Local variable `x` is assigned to but never used
        undef.py:1:4: error[F821] Undefined name `a`
        fib.py:12:16: error[F821] Undefined name `fibonaccii`
        ");
    }

    #[test]
    fn show_fixes() {
        let (mut env, diagnostics) = create_diagnostics(DiagnosticFormat::Concise);
        env.hide_severity(true);
        env.show_fix_status(true);
        env.fix_applicability(Applicability::DisplayOnly);
        insta::assert_snapshot!(env.render_diagnostics(&diagnostics), @"
        fib.py:1:8: F401 [*] `os` imported but unused
        fib.py:6:5: F841 [*] Local variable `x` is assigned to but never used
        undef.py:1:4: F821 Undefined name `a`
        fib.py:12:16: F821 Undefined name `fibonaccii`
        ");
    }

    #[test]
    fn show_fixes_preview() {
        let (mut env, diagnostics) = create_diagnostics(DiagnosticFormat::Concise);
        env.hide_severity(true);
        env.show_fix_status(true);
        env.fix_applicability(Applicability::DisplayOnly);
        env.preview(true);
        insta::assert_snapshot!(env.render_diagnostics(&diagnostics), @"
        fib.py:1:8: unused-import: [*] `os` imported but unused
        fib.py:6:5: unused-variable: [*] Local variable `x` is assigned to but never used
        undef.py:1:4: undefined-name: Undefined name `a`
        fib.py:12:16: undefined-name: Undefined name `fibonaccii`
        ");
    }

    #[test]
    fn show_fixes_syntax_errors() {
        let (mut env, diagnostics) = create_syntax_error_diagnostics(DiagnosticFormat::Concise);
        env.hide_severity(true);
        env.show_fix_status(true);
        env.fix_applicability(Applicability::DisplayOnly);
        insta::assert_snapshot!(env.render_diagnostics(&diagnostics), @"
        syntax_errors.py:1:15: invalid-syntax: Expected one or more symbol names after import
        syntax_errors.py:3:12: invalid-syntax: Expected ')', found newline
        ");
    }

    #[test]
    fn syntax_errors() {
        let (env, diagnostics) = create_syntax_error_diagnostics(DiagnosticFormat::Concise);
        insta::assert_snapshot!(env.render_diagnostics(&diagnostics), @"
        syntax_errors.py:1:15: error[invalid-syntax] Expected one or more symbol names after import
        syntax_errors.py:3:12: error[invalid-syntax] Expected ')', found newline
        ");
    }

    #[test]
    fn notebook_output() {
        let (env, diagnostics) = create_notebook_diagnostics(DiagnosticFormat::Concise);
        insta::assert_snapshot!(env.render_diagnostics(&diagnostics), @"
        notebook.ipynb:cell 1:2:8: error[F401] `os` imported but unused
        notebook.ipynb:cell 2:2:8: error[F401] `math` imported but unused
        notebook.ipynb:cell 3:4:5: error[F841] Local variable `x` is assigned to but never used
        ");
    }

    #[test]
    fn interleaved_notebook_and_python_locations() {
        let (mut env, mut diagnostics) = create_notebook_diagnostics(DiagnosticFormat::Concise);
        env.add("other.py", "x\n");
        let mut whole_file = env.err().build();
        whole_file.annotate(Annotation::primary(env.path("other.py")));
        diagnostics.insert(1, whole_file);
        diagnostics.insert(2, env.err().primary("other.py", "1", "1", "").build());

        let individual: String = diagnostics.iter().map(|diag| env.render(diag)).collect();
        assert_eq!(env.render_diagnostics(&diagnostics), individual);
    }

    #[test]
    fn same_file_name_with_different_contents() {
        let diagnostics = ["xy", "\ny"].map(|text| {
            let file = SourceFileBuilder::new("input.py", text).finish();
            let mut diag = Diagnostic::new(DiagnosticId::InvalidSyntax, Severity::Error, "invalid");
            let span = Span::from(file).with_range(TextRange::empty(TextSize::from(1)));
            diag.annotate(Annotation::primary(span));
            diag
        });
        let config = DisplayDiagnosticConfig::new("ruff");
        let renderer = ConciseRenderer::new(&DummyFileResolver, &config);
        assert_eq!(
            renderer.display(&diagnostics).to_string(),
            "input.py:1:2: error[invalid-syntax] invalid\ninput.py:2:1: error[invalid-syntax] invalid\n"
        );
    }

    #[test]
    fn missing_file() {
        let mut env = TestEnvironment::new();
        env.format(DiagnosticFormat::Concise);

        let diag = env.err().build();

        insta::assert_snapshot!(
            env.render(&diag),
            @"error[test-diagnostic] main diagnostic message",
        );
    }
}
