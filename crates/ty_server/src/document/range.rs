use super::{NotebookDocument, PositionEncoding};
use crate::Db;
use crate::system::file_to_uri;

use lsp_types::Uri;
use ruff_db::files::{File, FileRange, system_path_to_file, vendored_path_to_file};
use ruff_db::source::{SourceText, line_index, source_text};
use ruff_db::system::SystemPathBuf;
use ruff_source_file::LineIndex;
use ruff_source_file::{OneIndexed, SourceLocation};
use ruff_text_size::{Ranged, TextRange, TextSize};
use ty_project::ProjectDatabase;

/// A range in an LSP text document (cell or a regular document).
#[derive(Clone, Debug, Default)]
pub(crate) struct LspRange {
    range: lsp_types::Range,

    /// The URI of this range's text document
    uri: Option<lsp_types::Uri>,
}

impl LspRange {
    /// Returns the range within this document.
    ///
    /// Only use `range` when you already have a URI context and this range is guaranteed
    /// to be within the same document/cell:
    /// - Selection ranges within a `LocationLink` (where `target_uri` provides context)
    /// - Additional ranges in the same cell (e.g., `selection_range` when you already have `target_range`)
    ///
    /// Do NOT use this for standalone ranges - use [`Self::to_location`] instead to ensure
    /// the URI and range are consistent.
    pub(crate) fn local_range(&self) -> lsp_types::Range {
        self.range
    }

    /// Converts this range into an LSP location.
    ///
    /// Returns `None` if the URI for this file couldn't be resolved.
    pub(crate) fn to_location(&self) -> Option<lsp_types::Location> {
        Some(lsp_types::Location {
            uri: self.uri.clone()?,
            range: self.range,
        })
    }

    pub(crate) fn into_location(self) -> Option<lsp_types::Location> {
        Some(lsp_types::Location {
            uri: self.uri?,
            range: self.range,
        })
    }
}

/// A position in an LSP text document (cell or a regular document).
#[derive(Clone, Debug, Default)]
pub(crate) struct LspPosition {
    position: lsp_types::Position,

    /// The URI of this range's text document
    uri: Option<lsp_types::Uri>,
}

impl LspPosition {
    /// Returns the position within this document.
    ///
    /// Only use [`Self::local_position`] when you already have a URI context and this position is guaranteed
    /// to be within the same document/cell
    ///
    /// Do NOT use this for standalone positions - use [`Self::to_location`] instead to ensure
    /// the URI and position are consistent.
    pub(crate) fn local_position(&self) -> lsp_types::Position {
        self.position
    }

    /// Returns the uri of the text document this position belongs to.
    #[expect(unused)]
    fn uri(&self) -> Option<&lsp_types::Uri> {
        self.uri.as_ref()
    }
}

pub(crate) trait RangeExt {
    /// Convert an LSP Range to a [`TextRange`].
    ///
    /// Returns `None` if `file` is a notebook and the
    /// cell identified by `uri` can't be looked up or if the notebook
    /// isn't open in the editor.
    fn to_text_range(
        &self,
        db: &dyn Db,
        file: File,
        uri: &lsp_types::Uri,
        encoding: PositionEncoding,
    ) -> Option<TextRange>;
}

impl RangeExt for lsp_types::Range {
    fn to_text_range(
        &self,
        db: &dyn Db,
        file: File,
        uri: &lsp_types::Uri,
        encoding: PositionEncoding,
    ) -> Option<TextRange> {
        let start = self.start.to_text_size(db, file, uri, encoding)?;
        let end = self.end.to_text_size(db, file, uri, encoding)?;

        Some(TextRange::new(start, end))
    }
}

/// Returns the range of the notebook cell identified by `cell_uri` in the notebook's
/// concatenated Python source, including the newline that separates it from the next cell.
///
/// Returns `None` if `file` isn't an open notebook, if the cell can't be found, or if the cell
/// isn't part of the notebook's Python source (for example, because it uses a cell magic).
pub(crate) fn cell_range(db: &dyn Db, file: File, cell_uri: &lsp_types::Uri) -> Option<TextRange> {
    let cell_index = db.notebook_document(file)?.cell_index_by_uri(cell_uri)?;
    source_text(db, file).as_notebook()?.cell_range(cell_index)
}

pub(crate) trait PositionExt {
    /// Convert an LSP Position to internal `TextSize`.
    ///
    /// For notebook support, this uses the URI to determine which cell the position
    /// refers to, and maps the cell-relative position to the absolute position in the
    /// concatenated notebook file.
    ///
    /// Returns `None` if `file` is a notebook and the
    /// cell identified by `uri` can't be looked up or if the notebook
    /// isn't open in the editor.
    fn to_text_size(
        &self,
        db: &dyn Db,
        file: File,
        uri: &lsp_types::Uri,
        encoding: PositionEncoding,
    ) -> Option<TextSize>;
}

impl PositionExt for lsp_types::Position {
    fn to_text_size(
        &self,
        db: &dyn Db,
        file: File,
        uri: &lsp_types::Uri,
        encoding: PositionEncoding,
    ) -> Option<TextSize> {
        let source = source_text(db, file);
        let index = line_index(db, file);

        if let Some(notebook) = source.as_notebook() {
            let notebook_document = db.notebook_document(file)?;
            let cell_index = notebook_document.cell_index_by_uri(uri)?;

            let cell_range = notebook.cell_content_range(cell_index)?;
            let cell_relative_line = OneIndexed::from_zero_indexed(u32_index_to_usize(self.line));

            let cell_start_location =
                index.source_location(cell_range.start(), source.as_str(), encoding.into());
            assert_eq!(cell_start_location.character_offset, OneIndexed::MIN);

            // Absolute position into the concatenated notebook source text.
            let absolute_position = SourceLocation {
                line: cell_start_location
                    .line
                    .saturating_add(cell_relative_line.to_zero_indexed()),
                character_offset: OneIndexed::from_zero_indexed(u32_index_to_usize(self.character)),
            };
            let offset = index.offset(absolute_position, &source, encoding.into());

            // A position beyond the end of the cell (past the end of its last line, or on a line
            // after it) would otherwise resolve to the cell separator or into the next cell.
            // Clients can send such positions, e.g., a completion request using the position from
            // before the user deleted the last character in the cell. Clamp it to the end of the
            // cell, like an out-of-range position in a regular file is clamped to the end of the
            // file.
            return Some(offset.min(cell_range.end()));
        }

        Some(lsp_position_to_text_size(*self, &source, &index, encoding))
    }
}

pub(crate) trait TextSizeExt {
    /// Converts `self` into a position in an LSP text document (can be a cell or regular document).
    ///
    /// Returns `None` if the position can't be converted:
    ///
    /// * If `file` is a notebook but the notebook isn't open in the editor,
    ///   preventing us from looking up the corresponding cell.
    /// * If `position` is out of bounds.
    fn to_lsp_position(
        &self,
        db: &dyn Db,
        file: File,
        encoding: PositionEncoding,
    ) -> Option<LspPosition>
    where
        Self: Sized;
}

impl TextSizeExt for TextSize {
    fn to_lsp_position(
        &self,
        db: &dyn Db,
        file: File,
        encoding: PositionEncoding,
    ) -> Option<LspPosition> {
        let source = source_text(db, file);
        let index = line_index(db, file);

        if let Some(notebook) = source.as_notebook() {
            let notebook_document = db.notebook_document(file)?;
            let start = index.source_location(*self, source.as_str(), encoding.into());
            let cell = notebook.index().cell(start.line)?;

            let cell_relative_start = notebook.index().translate_source_location(&start);

            return Some(LspPosition {
                uri: Some(notebook_document.cell_uri_by_index(cell)?.clone()),
                position: source_location_to_position(&cell_relative_start),
            });
        }

        let uri = file_to_uri(db, file);
        let position = text_size_to_lsp_position(*self, &source, &index, encoding);

        Some(LspPosition { position, uri })
    }
}

pub(crate) trait ToRangeExt {
    /// Converts self into a range into an LSP text document (can be a cell or regular document).
    ///
    /// Returns `None` if the range can't be converted:
    ///
    /// * If `file` is a notebook but the notebook isn't open in the editor,
    ///   preventing us from looking up the corresponding cell.
    /// * If range is out of bounds.
    fn to_lsp_range(&self, db: &dyn Db, file: File, encoding: PositionEncoding)
    -> Option<LspRange>;
}

fn u32_index_to_usize(index: u32) -> usize {
    usize::try_from(index).expect("u32 fits in usize")
}

fn text_size_to_lsp_position(
    offset: TextSize,
    text: &str,
    index: &LineIndex,
    encoding: PositionEncoding,
) -> lsp_types::Position {
    let source_location = index.source_location(offset, text, encoding.into());
    source_location_to_position(&source_location)
}

/// Helper function to convert an LSP Position to internal `TextSize`.
/// This is used internally by the `PositionExt` trait and other helpers.
fn lsp_position_to_text_size(
    position: lsp_types::Position,
    text: &str,
    index: &LineIndex,
    encoding: PositionEncoding,
) -> TextSize {
    index.offset(
        SourceLocation {
            line: OneIndexed::from_zero_indexed(u32_index_to_usize(position.line)),
            character_offset: OneIndexed::from_zero_indexed(u32_index_to_usize(position.character)),
        },
        text,
        encoding.into(),
    )
}

/// Helper function to convert an LSP Range to internal `TextRange`.
/// This is used internally by the `RangeExt` trait and in special cases
/// where `db` and `file` are not available (e.g., when applying document changes).
pub(crate) fn lsp_range_to_text_range(
    range: lsp_types::Range,
    text: &str,
    index: &LineIndex,
    encoding: PositionEncoding,
) -> TextRange {
    TextRange::new(
        lsp_position_to_text_size(range.start, text, index, encoding),
        lsp_position_to_text_size(range.end, text, index, encoding),
    )
}

/// Converts byte ranges in one file to LSP line and character ranges, reusing the
/// file's source text and line index across conversions.
pub(crate) struct RangeConverter<'db> {
    db: &'db dyn Db,
    file: File,
    encoding: PositionEncoding,
    source: SourceText,
    index: LineIndex,
    notebook_document: Option<&'db NotebookDocument>,
}

impl<'db> RangeConverter<'db> {
    pub(crate) fn new(db: &'db dyn Db, file: File, encoding: PositionEncoding) -> Self {
        let source = source_text(db, file);
        let notebook_document = source
            .as_notebook()
            .and_then(|_| db.notebook_document(file));
        Self {
            db,
            file,
            encoding,
            source,
            index: line_index(db, file),
            notebook_document,
        }
    }

    /// Returns positions relative to the containing document or notebook cell.
    /// Use [`Self::to_lsp_range`] if you also need the document's URI.
    pub(crate) fn to_local_range(&self, range: TextRange) -> Option<lsp_types::Range> {
        self.convert(range).map(|(range, _)| range)
    }

    /// Converts a range and resolves the URI of its document or notebook cell.
    pub(crate) fn to_lsp_range(&self, range: TextRange) -> Option<LspRange> {
        let (range, cell) = self.convert(range)?;
        let uri = if let Some(cell) = cell {
            Some(self.notebook_document?.cell_uri_by_index(cell)?.clone())
        } else {
            file_to_uri(self.db, self.file)
        };
        Some(LspRange { range, uri })
    }

    /// Returns document-relative positions and, for a notebook, the cell containing the start.
    fn convert(&self, range: TextRange) -> Option<(lsp_types::Range, Option<OneIndexed>)> {
        // Reusing the source and index skips the Salsa queries that let edits interrupt conversion.
        self.db.unwind_if_revision_cancelled();

        let start = self
            .index
            .source_location(range.start(), &self.source, self.encoding.into());
        let end = self
            .index
            .source_location(range.end(), &self.source, self.encoding.into());

        let (start, end, cell) = if let Some(notebook) = self.source.as_notebook() {
            // A cell is an LSP document only while its notebook is open.
            self.notebook_document?;
            let index = notebook.index();
            let cell = index.cell(start.line)?;
            (
                index.translate_source_location(&start),
                index.translate_source_location(&end),
                Some(cell),
            )
        } else {
            (start, end, None)
        };

        let range = lsp_types::Range::new(
            source_location_to_position(&start),
            source_location_to_position(&end),
        );
        Some((range, cell))
    }

    /// Length of a line in the underlying file, in the client's position encoding.
    pub(crate) fn file_line_len(&self, line: OneIndexed) -> usize {
        self.index
            .line_len(line, &self.source, self.encoding.into())
    }
}

impl ToRangeExt for TextRange {
    fn to_lsp_range(
        &self,
        db: &dyn Db,
        file: File,
        encoding: PositionEncoding,
    ) -> Option<LspRange> {
        RangeConverter::new(db, file, encoding).to_lsp_range(*self)
    }
}

fn source_location_to_position(location: &SourceLocation) -> lsp_types::Position {
    lsp_types::Position {
        line: u32::try_from(location.line.to_zero_indexed()).expect("line usize fits in u32"),
        character: u32::try_from(location.character_offset.to_zero_indexed())
            .expect("character usize fits in u32"),
    }
}

pub(crate) trait FileRangeExt {
    /// Converts this file range to an `LspRange`, which then requires an explicit
    /// decision about how to use it (as a local range or as a location).
    fn to_lsp_range(&self, db: &dyn Db, encoding: PositionEncoding) -> Option<LspRange>;
}

impl FileRangeExt for FileRange {
    fn to_lsp_range(&self, db: &dyn Db, encoding: PositionEncoding) -> Option<LspRange> {
        self.range().to_lsp_range(db, self.file(), encoding)
    }
}

/// Attempts to resolve the location for a file and range. This includes
/// mapping system paths back into their proper vendored
/// path types (if applicable).
pub(crate) fn resolve_file_uri_range(
    db: &ProjectDatabase,
    file_uri: &Uri,
    range: lsp_types::Range,
    encoding: PositionEncoding,
) -> Option<(File, TextSize)> {
    let system_path = SystemPathBuf::from_path_buf(file_uri.to_file_path().ok()?).ok()?;

    let file = if let Some(ref vendored_root) = ty_ide::cached_vendored_root(db)
        && let Some(vendored_path) = ty_ide::map_system_to_vendored(vendored_root, &system_path)
    {
        match vendored_path_to_file(db, vendored_path) {
            Ok(file) => file,
            Err(err) => {
                tracing::warn!(
                    "Could not resolve item location \
                     for vendored file path `{vendored_path}`: {err}"
                );
                return None;
            }
        }
    } else {
        match system_path_to_file(db, &system_path) {
            Ok(file) => file,
            Err(err) => {
                tracing::warn!(
                    "Could not resolve item location \
                     for system file path `{system_path}`: {err}"
                );
                return None;
            }
        }
    };

    let offset = range.start.to_text_size(db, file, file_uri, encoding)?;
    Some((file, offset))
}

#[cfg(test)]
mod tests {
    use std::panic::AssertUnwindSafe;

    use ruff_db::files::system_path_to_file;
    use ruff_db::system::{SystemPathBuf, TestSystem};
    use ruff_text_size::{TextRange, TextSize};
    use salsa::Database as _;
    use ty_project::{ProjectDatabase, ProjectMetadata};

    use super::{PositionEncoding, RangeConverter};

    #[test]
    fn cached_range_conversion_checks_for_cancellation() -> anyhow::Result<()> {
        let system = TestSystem::default();
        let root = SystemPathBuf::from("/project");
        let path = root.join("example.py");
        system
            .memory_file_system()
            .write_file_all(&path, "x = 1\n")?;
        let metadata = ProjectMetadata::discover(&root, &system)?;
        let db = ProjectDatabase::fallible(metadata, system)?;
        let file = system_path_to_file(&db, &path)?;
        let converter = RangeConverter::new(&db, file, PositionEncoding::UTF16);
        let range = TextRange::new(TextSize::new(0), TextSize::new(1));
        assert!(converter.to_local_range(range).is_some());

        db.cancellation_token().cancel();
        let result = salsa::Cancelled::catch(AssertUnwindSafe(|| converter.to_local_range(range)));
        assert!(matches!(result, Err(salsa::Cancelled::Local)));
        Ok(())
    }
}
