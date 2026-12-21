use std::fmt;
use std::ops::{Deref, DerefMut};

use ruff_source_file::{Line, UniversalNewlines};
use ruff_text_size::{TextRange, TextSize};

use crate::schema::{Cell, SourceValue};
use crate::{CellMetadata, SYNTHETIC_CELL_SEPARATOR};

impl fmt::Display for SourceValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceValue::String(string) => f.write_str(string),
            SourceValue::StringArray(string_array) => {
                for string in string_array {
                    f.write_str(string)?;
                }
                Ok(())
            }
        }
    }
}

impl Cell {
    /// Return the [`SourceValue`] of the cell.
    pub fn source(&self) -> &SourceValue {
        match self {
            Cell::Code(cell) => &cell.source,
            Cell::Markdown(cell) => &cell.source,
            Cell::Raw(cell) => &cell.source,
        }
    }

    pub fn is_code_cell(&self) -> bool {
        matches!(self, Cell::Code(_))
    }

    pub fn metadata(&self) -> &CellMetadata {
        match self {
            Cell::Code(cell) => &cell.metadata,
            Cell::Markdown(cell) => &cell.metadata,
            Cell::Raw(cell) => &cell.metadata,
        }
    }

    /// Update the [`SourceValue`] of the cell.
    pub(crate) fn set_source(&mut self, source: SourceValue) {
        match self {
            Cell::Code(cell) => cell.source = source,
            Cell::Markdown(cell) => cell.source = source,
            Cell::Raw(cell) => cell.source = source,
        }
    }

    /// Return `true` if it's a valid code cell.
    ///
    /// A valid code cell is a cell where:
    /// 1. The cell type is [`Cell::Code`]
    /// 2. All leading cell magics, if any, are supported
    /// 3. If the language id is set, it should be `python`
    pub(crate) fn is_valid_python_code_cell(&self) -> bool {
        let source = match self {
            Cell::Code(cell)
                if cell
                    .metadata
                    .vscode
                    .as_ref()
                    .is_none_or(|vscode| vscode.language_id == "python") =>
            {
                &cell.source
            }
            _ => return false,
        };
        // Ignore cells containing cell magic as they act on the entire cell
        // as compared to line magic which acts on a single line.
        !match source {
            SourceValue::String(string) => Self::is_magic_cell(string.universal_newlines()),
            // Jupyter joins chunks without separators. In `["%%capture ", "out\n", "%%bash\n"]`,
            // treating `out` as a separate line would stop the scan before `%%bash`.
            // We can skip concatenation if every chunk except the last ends in `\n`.
            SourceValue::StringArray(chunks)
                if chunks.array_windows().any(|[s, _]| !s.ends_with('\n')) =>
            {
                Self::is_magic_cell(chunks.concat().universal_newlines())
            }
            SourceValue::StringArray(chunks) => {
                Self::is_magic_cell(chunks.iter().flat_map(|chunk| chunk.universal_newlines()))
            }
        }
    }

    /// Returns `true` if a cell should be ignored due to the use of cell magics.
    fn is_magic_cell<'a>(lines: impl Iterator<Item = Line<'a>>) -> bool {
        // IPython uses Python's `str.splitlines()`, which recognizes these additional
        // line breaks. For example, a form feed can separate `%%capture` from `%%bash`.
        const EXTRA_LINE_BREAKS: [char; 8] = [
            '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\u{85}', '\u{2028}', '\u{2029}',
        ];
        let mut lines = lines
            .flat_map(|line| line.as_str().split(EXTRA_LINE_BREAKS))
            .skip_while(|line| line.trim().is_empty())
            .peekable();

        // Detect automatic line magics (automagic), which aren't supported by the parser. If a line
        // magic uses automagic, Jupyter doesn't allow following it with non-magic lines anyway, so
        // we aren't missing out on any valid Python code.
        //
        // For example, this is valid:
        // ```jupyter
        // cat /path/to/file
        // cat /path/to/file
        // ```
        //
        // But this is invalid:
        // ```jupyter
        // cat /path/to/file
        // x = 1
        // ```
        //
        // See: https://ipython.readthedocs.io/en/stable/interactive/magics.html
        if let Some(line) = lines.peek() {
            let mut tokens = line.split_whitespace();

            // The first token must be an automagic, like `load_exit`.
            if tokens.next().is_some_and(|token| {
                matches!(
                    token,
                    "alias"
                        | "alias_magic"
                        | "autoawait"
                        | "autocall"
                        | "automagic"
                        | "bookmark"
                        | "cd"
                        | "code_wrap"
                        | "colors"
                        | "conda"
                        | "config"
                        | "debug"
                        | "dhist"
                        | "dirs"
                        | "doctest_mode"
                        | "edit"
                        | "env"
                        | "gui"
                        | "history"
                        | "killbgscripts"
                        | "load"
                        | "load_ext"
                        | "loadpy"
                        | "logoff"
                        | "logon"
                        | "logstart"
                        | "logstate"
                        | "logstop"
                        | "lsmagic"
                        | "macro"
                        | "magic"
                        | "mamba"
                        | "matplotlib"
                        | "micromamba"
                        | "notebook"
                        | "page"
                        | "pastebin"
                        | "pdb"
                        | "pdef"
                        | "pdoc"
                        | "pfile"
                        | "pinfo"
                        | "pinfo2"
                        | "pip"
                        | "popd"
                        | "pprint"
                        | "precision"
                        | "prun"
                        | "psearch"
                        | "psource"
                        | "pushd"
                        | "pwd"
                        | "pycat"
                        | "pylab"
                        | "quickref"
                        | "recall"
                        | "rehashx"
                        | "reload_ext"
                        | "rerun"
                        | "reset"
                        | "reset_selective"
                        | "run"
                        | "save"
                        | "sc"
                        | "set_env"
                        | "sx"
                        | "system"
                        | "tb"
                        | "time"
                        | "timeit"
                        | "unalias"
                        | "unload_ext"
                        | "who"
                        | "who_ls"
                        | "whos"
                        | "xdel"
                        | "xmode"
                )
            }) {
                // An assignment like `colors =6` is Python. Some binary operators
                // can follow an automagic (e.g., `cd -` is valid).
                return !tokens.next().is_some_and(|token| {
                    [
                        "=", "+=", "-=", "*=", "/=", "//=", "%=", "**=", "&=", "|=", "^=", "@=",
                        "<<=", ">>=",
                    ]
                    .iter()
                    .any(|op| token.starts_with(op))
                });
            }
        }

        // A cell magic like `%%time` can wrap another magic like `%%bash`. Once the
        // Python body starts, a line beginning with `%%` can be part of a multiline string.
        let mut cell_magics = lines
            .filter_map(|line| line.split_whitespace().next())
            .map_while(|first| first.strip_prefix("%%"));

        cell_magics.any(|command| {
            // These cell magics are special in that the lines following them are valid
            // Python code and the variables defined in that scope are available to the
            // rest of the notebook.
            //
            // For example:
            //
            // Cell 1:
            // ```python
            // x = 1
            // ```
            //
            // Cell 2:
            // ```python
            // %%time
            // y = x
            // ```
            //
            // Cell 3:
            // ```python
            // print(y)  # Here, `y` is available.
            // ```
            //
            // This is to avoid false positives when these variables are referenced
            // elsewhere in the notebook.
            //
            // Refer https://github.com/astral-sh/ruff/issues/13718 for `ipytest`.
            !matches!(
                command,
                "capture"
                    | "debug"
                    | "ipytest"
                    | "prun"
                    | "pypy"
                    | "python"
                    | "python3"
                    | "time"
                    | "timeit"
            )
        })
    }
}

/// Cell offsets are used to keep track of the start and end offsets of each
/// cell in the concatenated source code. These offsets are in sorted order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellOffsets(Vec<TextSize>);

impl CellOffsets {
    /// Create a new [`CellOffsets`] with the given capacity.
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self(Vec::with_capacity(capacity))
    }

    /// Push a new offset to the end of the [`CellOffsets`].
    ///
    /// # Panics
    ///
    /// Panics if the offset is less than the last offset pushed.
    pub(crate) fn push(&mut self, offset: TextSize) {
        if let Some(last_offset) = self.0.last() {
            assert!(
                *last_offset <= offset,
                "Offsets must be pushed in sorted order"
            );
        }
        self.0.push(offset);
    }

    /// Returns the range of the cell containing the given offset, if any.
    pub fn containing_range(&self, offset: TextSize) -> Option<TextRange> {
        self.array_windows::<2>().find_map(|[start, end]| {
            if *start <= offset && offset < *end {
                Some(TextRange::new(*start, *end))
            } else {
                None
            }
        })
    }

    /// Returns `true` if the given range contains a cell boundary.
    ///
    /// A range starting at the cell boundary isn't considered to contain the cell boundary
    /// as it starts right after it. A range starting before a cell boundary
    /// and ending exactly at the boundary is considered to contain the cell boundary.
    ///
    /// # Examples
    /// Cell 1:
    ///
    /// ```py
    /// import c
    /// ```
    ///
    /// Cell 2:
    ///
    /// ```py
    /// import os
    /// ```
    ///
    /// The range `import c`..`import os`, contains a cell boundary because it starts before cell 2 and ends in cell 2 (`end=cell2_boundary`).
    /// The `import os` contains no cell boundary because it starts at the start of cell 2 (at the cell boundary) but doesn't cross into another cell.
    pub fn has_cell_boundary(&self, range: TextRange) -> bool {
        let after_range_start = self.partition_point(|offset| *offset <= range.start());
        let Some(boundary) = self.get(after_range_start).copied() else {
            return false;
        };

        range.contains_inclusive(boundary)
    }

    /// Returns an iterator over [`TextRange`]s covered by each cell.
    pub fn ranges(&self) -> impl Iterator<Item = TextRange> {
        self.array_windows::<2>()
            .map(|[start, end]| TextRange::new(*start, *end))
    }

    /// Returns an iterator over the concatenated source ranges covered by each cell's actual
    /// contents, excluding Ruff's synthetic trailing newline separator.
    pub fn content_ranges(&self) -> impl Iterator<Item = TextRange> {
        self.ranges().map(|range| {
            let end = range
                .end()
                .checked_sub(TextSize::of(SYNTHETIC_CELL_SEPARATOR))
                .expect("cell ranges should include the synthetic separator newline");
            TextRange::new(range.start(), end)
        })
    }
}

impl Deref for CellOffsets {
    type Target = [TextSize];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for CellOffsets {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
