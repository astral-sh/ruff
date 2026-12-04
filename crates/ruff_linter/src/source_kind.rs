use std::fmt::Formatter;
use std::io;
use std::io::Write;
use std::path::Path;

use anyhow::Result;
use similar::{ChangeTag, TextDiff};
use thiserror::Error;

use ruff_db::{files::File, source::SourceText};
use ruff_diagnostics::SourceMap;
use ruff_notebook::{Cell, Notebook, NotebookError};
use ruff_python_ast::{PySourceType, SourceType};

use colored::Colorize;

use crate::fs;
use crate::text_helpers::ShowNonprinting;

#[derive(Clone, Debug, PartialEq)]
pub enum SourceKind {
    /// The source contains Python source code, and whether it's a stub.
    Python { code: String, is_stub: bool },
    /// The source contains a Jupyter notebook.
    IpyNotebook(Box<Notebook>),
    /// The source contains Markdown text.
    Markdown(String),
}

/// Borrowed source for a lint pass. Diagnostics on a database input refer
/// to its file. Diagnostics on standalone buffers own a snapshot of the text.
#[derive(Clone, Copy)]
pub enum LintInput<'a> {
    File(File, &'a SourceText),
    Standalone(&'a SourceKind),
}

impl<'a> From<&'a SourceKind> for LintInput<'a> {
    fn from(source: &'a SourceKind) -> Self {
        Self::Standalone(source)
    }
}

impl<'a> LintInput<'a> {
    pub(crate) fn file(self) -> Option<File> {
        match self {
            Self::File(file, _) => Some(file),
            Self::Standalone(_) => None,
        }
    }

    pub fn source_code(self) -> &'a str {
        match self {
            Self::File(_, source) => source.as_str(),
            Self::Standalone(source) => source.source_code(),
        }
    }

    pub(crate) fn notebook(self) -> Option<&'a Notebook> {
        match self {
            Self::File(_, source) => source.as_notebook(),
            Self::Standalone(source) => source.as_ipy_notebook(),
        }
    }

    pub(crate) fn updated(
        self,
        new_source: String,
        source_map: &SourceMap,
        source_type: PySourceType,
    ) -> SourceKind {
        if let Some(notebook) = self.notebook() {
            let mut cloned = notebook.clone();
            cloned.update(source_map, new_source);
            return SourceKind::ipy_notebook(cloned);
        }
        let is_stub = match self {
            Self::Standalone(SourceKind::Markdown(_)) => return SourceKind::Markdown(new_source),
            Self::Standalone(kind) => kind.py_source_type().is_stub(),
            Self::File(..) => source_type.is_stub(),
        };
        SourceKind::Python {
            code: new_source,
            is_stub,
        }
    }
}

impl SourceKind {
    pub fn ipy_notebook(notebook: Notebook) -> Self {
        SourceKind::IpyNotebook(Box::new(notebook))
    }

    pub fn as_ipy_notebook(&self) -> Option<&Notebook> {
        match self {
            SourceKind::IpyNotebook(notebook) => Some(notebook),
            SourceKind::Python { .. } => None,
            SourceKind::Markdown(_) => None,
        }
    }

    pub fn as_python(&self) -> Option<&str> {
        match self {
            SourceKind::Python { code, .. } => Some(code),
            SourceKind::Markdown(_) => None,
            SourceKind::IpyNotebook(_) => None,
        }
    }

    pub fn as_markdown(&self) -> Option<&str> {
        match self {
            SourceKind::Markdown(code) => Some(code),
            SourceKind::Python { .. } => None,
            SourceKind::IpyNotebook(_) => None,
        }
    }

    pub fn expect_python(self) -> String {
        match self {
            SourceKind::Python { code, is_stub: _ } => code,
            _ => panic!("expected python code"),
        }
    }

    pub fn expect_ipy_notebook(self) -> Notebook {
        match self {
            SourceKind::IpyNotebook(notebook) => *notebook,
            _ => panic!("expected ipy notebook"),
        }
    }

    pub fn expect_markdown(self) -> String {
        match self {
            SourceKind::Markdown(code) => code,
            _ => panic!("expected markdown text"),
        }
    }

    pub fn py_source_type(&self) -> PySourceType {
        match self {
            Self::IpyNotebook(_) => PySourceType::Ipynb,
            Self::Python { is_stub: true, .. } => PySourceType::Stub,
            Self::Python { is_stub: false, .. } => PySourceType::Python,
            Self::Markdown(_) => PySourceType::Python,
        }
    }

    #[must_use]
    pub(crate) fn updated(&self, new_source: String, source_map: &SourceMap) -> Self {
        LintInput::from(self).updated(new_source, source_map, self.py_source_type())
    }

    /// Returns the Python source code for this source kind.
    pub fn source_code(&self) -> &str {
        match self {
            SourceKind::Python { code, .. } | SourceKind::Markdown(code) => code,
            SourceKind::IpyNotebook(notebook) => notebook.source_code(),
        }
    }

    /// Read the [`SourceKind`] from the given path. Returns `None` if the source is a TOML file.
    pub fn from_path(path: &Path, source_type: SourceType) -> Result<Option<Self>, SourceError> {
        match source_type {
            SourceType::Python(PySourceType::Ipynb) => {
                let notebook = Notebook::from_path(path)?;
                Ok(notebook
                    .is_python_notebook()
                    .then_some(Self::IpyNotebook(Box::new(notebook))))
            }
            SourceType::Python(py_source_type) => {
                let contents = std::fs::read_to_string(path)?;
                Ok(Some(Self::Python {
                    code: contents,
                    is_stub: py_source_type.is_stub(),
                }))
            }
            SourceType::Markdown => {
                let contents = std::fs::read_to_string(path)?;
                Ok(Some(Self::Markdown(contents)))
            }
            SourceType::Toml(_) => Ok(None),
        }
    }

    /// Read the [`SourceKind`] from the given source code. Returns `None` if the source is
    /// a TOML file.
    pub fn from_source_code(
        source_code: String,
        source_type: SourceType,
    ) -> Result<Option<Self>, SourceError> {
        match source_type {
            SourceType::Python(PySourceType::Ipynb) => {
                let notebook = Notebook::from_source_code(&source_code)?;
                Ok(notebook
                    .is_python_notebook()
                    .then_some(Self::IpyNotebook(Box::new(notebook))))
            }
            SourceType::Python(py_source_type) => Ok(Some(Self::Python {
                code: source_code,
                is_stub: py_source_type.is_stub(),
            })),
            SourceType::Toml(_) => Ok(None),
            SourceType::Markdown => Ok(Some(Self::Markdown(source_code))),
        }
    }

    /// Write the transformed source file to the given writer.
    ///
    /// For Jupyter notebooks, this will write out the notebook as JSON.
    pub fn write(&self, writer: &mut dyn Write) -> Result<(), SourceError> {
        match self {
            SourceKind::Python { code, .. } | SourceKind::Markdown(code) => {
                writer.write_all(code.as_bytes())?;
                Ok(())
            }
            SourceKind::IpyNotebook(notebook) => {
                notebook.write(writer)?;
                Ok(())
            }
        }
    }

    /// Returns a diff between the original and modified source code.
    ///
    /// Returns `None` if `self` and `other` are not of the same kind.
    pub fn diff<'a>(
        &'a self,
        other: &'a Self,
        path: Option<&'a Path>,
    ) -> Option<SourceKindDiff<'a>> {
        match (self, other) {
            (SourceKind::Python { code: src, .. }, SourceKind::Python { code: dst, .. }) => {
                Some(SourceKindDiff {
                    kind: DiffKind::Text(src, dst),
                    path,
                })
            }
            (SourceKind::IpyNotebook(src), SourceKind::IpyNotebook(dst)) => Some(SourceKindDiff {
                kind: DiffKind::IpyNotebook(src, dst),
                path,
            }),
            (SourceKind::Markdown(src), SourceKind::Markdown(dst)) => Some(SourceKindDiff {
                kind: DiffKind::Text(src, dst),
                path,
            }),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SourceKindDiff<'a> {
    kind: DiffKind<'a>,
    path: Option<&'a Path>,
}

impl<'a> SourceKindDiff<'a> {
    pub fn from_text(original: &'a str, modified: &'a str, path: Option<&'a Path>) -> Self {
        Self {
            kind: DiffKind::Text(original, modified),
            path,
        }
    }
}

impl std::fmt::Display for SourceKindDiff<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            DiffKind::Text(original, modified) => {
                let mut diff = CodeDiff::new(original, modified);

                let relative_path = self.path.map(fs::relativize_path);

                if let Some(relative_path) = &relative_path {
                    diff.header(relative_path, relative_path);
                }

                writeln!(f, "{diff}")?;
            }
            DiffKind::IpyNotebook(original, modified) => {
                // Cell indices are 1-based.
                for ((idx, src_cell), dst_cell) in
                    (1u32..).zip(original.cells()).zip(modified.cells())
                {
                    let (Cell::Code(src_cell), Cell::Code(dst_cell)) = (src_cell, dst_cell) else {
                        continue;
                    };

                    let src_source_code = src_cell.source.to_string();
                    let dst_source_code = dst_cell.source.to_string();

                    let header = self.path.map_or_else(
                        || (format!("cell {idx}"), format!("cell {idx}")),
                        |path| {
                            (
                                format!("{}:cell {}", fs::relativize_path(path), idx),
                                format!("{}:cell {}", fs::relativize_path(path), idx),
                            )
                        },
                    );

                    let mut diff = CodeDiff::new(&src_source_code, &dst_source_code);
                    diff.header(&header.0, &header.1);

                    // Jupyter notebook cells don't necessarily have a newline
                    // at the end. For example,
                    //
                    // ```python
                    // print("hello")
                    // ```
                    //
                    // For a cell containing the above code, there'll only be one line,
                    // and it won't have a newline at the end. If it did, there'd be
                    // two lines, and the second line would be empty:
                    //
                    // ```python
                    // print("hello")
                    //
                    // ```
                    diff.missing_newline_hint(false);

                    write!(f, "{diff}")?;
                }

                writeln!(f)?;
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
enum DiffKind<'a> {
    Text(&'a str, &'a str),
    IpyNotebook(&'a Notebook, &'a Notebook),
}

struct CodeDiff<'a> {
    diff: TextDiff<'a, 'a, str>,
    header: Option<(&'a str, &'a str)>,
    missing_newline_hint: bool,
}

impl<'a> CodeDiff<'a> {
    fn new(original: &'a str, modified: &'a str) -> Self {
        let diff = TextDiff::from_lines(original, modified);
        Self {
            diff,
            header: None,
            missing_newline_hint: true,
        }
    }

    fn header(&mut self, original: &'a str, modified: &'a str) {
        self.header = Some((original, modified));
    }

    fn missing_newline_hint(&mut self, missing_newline_hint: bool) {
        self.missing_newline_hint = missing_newline_hint;
    }
}

impl std::fmt::Display for CodeDiff<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some((original, modified)) = self.header {
            writeln!(f, "--- {}", original.show_nonprinting().red())?;
            writeln!(f, "+++ {}", modified.show_nonprinting().green())?;
        }

        let mut unified = self.diff.unified_diff();
        unified.missing_newline_hint(self.missing_newline_hint);

        // Individual hunks (section of changes)
        for hunk in unified.iter_hunks() {
            writeln!(f, "{}", hunk.header())?;

            // individual lines
            for change in hunk.iter_changes() {
                let value = change.value().show_nonprinting();
                match change.tag() {
                    ChangeTag::Equal => write!(f, " {value}")?,
                    ChangeTag::Delete => write!(f, "{}{}", "-".red(), value.red())?,
                    ChangeTag::Insert => write!(f, "{}{}", "+".green(), value.green())?,
                }

                if !self.diff.newline_terminated() {
                    writeln!(f)?;
                } else if change.missing_newline() {
                    if self.missing_newline_hint {
                        writeln!(f, "{}", "\n\\ No newline at end of file".red())?;
                    } else {
                        writeln!(f)?;
                    }
                }
            }
        }

        Ok(())
    }
}

#[derive(Error, Debug)]
pub enum SourceError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Notebook(#[from] NotebookError),
}
