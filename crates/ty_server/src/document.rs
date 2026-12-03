//! Types and utilities for working with text, modifying source files, and `ty <-> LSP` type conversion.

mod location;
mod notebook;
mod range;
mod text_document;

use ruff_db::QueryDb;
use std::collections::HashMap;

use lsp_types::{PositionEncodingKind, TextEdit, Uri};
use ruff_db::system::{SystemPathBuf, SystemVirtualPath, SystemVirtualPathBuf};
use ty_ide::RangedValue;

use crate::system::AnySystemPath;
pub(crate) use location::ToLink;
pub use notebook::NotebookDocument;
pub(crate) use range::{
    FileRangeExt, PositionExt, RangeConverter, RangeExt, TextSizeExt, ToRangeExt,
    cell_content_range, resolve_file_uri_range,
};
pub use text_document::TextDocument;
pub(crate) use text_document::{DocumentVersion, LanguageId};

/// Appends replacements grouped by document URI, skipping edits without an LSP location.
pub(crate) fn extend_lsp_edits<T: Into<String>>(
    db: &QueryDb,
    encoding: PositionEncoding,
    edits: impl IntoIterator<Item = RangedValue<T>>,
    changes: &mut HashMap<Uri, Vec<TextEdit>>,
) {
    for edit in edits {
        if let Some(range) = edit.range.to_lsp_range(db, encoding)
            && let Some(location) = range.into_location()
        {
            changes
                .entry(location.uri)
                .or_default()
                .push(TextEdit::new(location.range, edit.value.into()));
        } else {
            tracing::debug!(
                path = %edit.range.file().path(db),
                "Skipping edit because its LSP location could not be resolved"
            );
        }
    }
}

/// A convenient enumeration for supported text encodings. Can be converted to [`lsp_types::PositionEncodingKind`].
// Please maintain the order from least to greatest priority for the derived `Ord` impl.
#[derive(Default, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PositionEncoding {
    /// UTF 16 is the encoding supported by all LSP clients.
    #[default]
    UTF16,

    /// Second choice because UTF32 uses a fixed 4 byte encoding for each character (makes conversion relatively easy)
    UTF32,

    /// ty's preferred encoding
    UTF8,
}

impl From<PositionEncoding> for ruff_source_file::PositionEncoding {
    fn from(value: PositionEncoding) -> Self {
        match value {
            PositionEncoding::UTF8 => Self::Utf8,
            PositionEncoding::UTF16 => Self::Utf16,
            PositionEncoding::UTF32 => Self::Utf32,
        }
    }
}

/// A unique document ID, derived from a URI passed as part of an LSP request.
/// This document ID can point to either be a standalone Python file, a full notebook, or a cell within a notebook.
///
/// The `DocumentKey` is very similar to `AnySystemPath`. The important distinction is that
/// ty doesn't know about individual notebook cells, instead, ty operates on full notebook documents.
/// ty also doesn't support resolving settings per cell, instead, settings are resolved per file or notebook.
///
/// Thus, the motivation of `DocumentKey` is to prevent accidental use of Cell keys for operations
/// that expect to work on a file path level.
/// [`OpenDocumentHandle::notebook_or_file_path`](crate::session::OpenDocumentHandle::notebook_or_file_path)
/// returns the containing notebook's path for a cell, and the document's own path otherwise.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(super) enum DocumentKey {
    /// A URI using the `file` schema and maps to a valid path.
    File(SystemPathBuf),

    /// Any other URI.
    ///
    /// Used for Notebook-cells, URI's with non-`file` schemes, or invalid `file` URI's.
    Opaque(String),
}

impl DocumentKey {
    /// Converts the given [`Uri`] to an [`DocumentKey`].
    ///
    /// If the URI scheme is `file`, then the path is converted to a [`SystemPathBuf`] unless
    /// the uri isn't a valid file path.
    ///
    /// In all other cases, the URI is kept as an opaque identifier ([`Self::Opaque`]).
    pub(crate) fn from_uri(uri: &Uri) -> Self {
        if uri.scheme() == "file" {
            if let Ok(path) = uri.to_file_path() {
                Self::File(SystemPathBuf::from_path_buf(path).expect("URI to be valid UTF-8"))
            } else {
                tracing::warn!(
                    "Treating `file:` uri `{uri}` as opaque URI as it isn't a valid file path"
                );
                Self::Opaque(uri.to_string())
            }
        } else {
            Self::Opaque(uri.to_string())
        }
    }

    /// Returns the corresponding [`AnySystemPath`] for this document key.
    ///
    /// Note, calling this method on a `DocumentKey::Opaque` representing a cell document
    /// will return a `SystemVirtualPath` corresponding to the cell URI but not the notebook file path.
    /// That's most likely not what you want.
    pub(super) fn to_file_path(&self) -> AnySystemPath {
        match self {
            Self::File(path) => AnySystemPath::System(path.clone()),
            Self::Opaque(uri) => {
                AnySystemPath::SystemVirtual(SystemVirtualPath::new(uri).to_path_buf())
            }
        }
    }

    pub(super) fn into_file_path(self) -> AnySystemPath {
        match self {
            Self::File(path) => AnySystemPath::System(path),
            Self::Opaque(uri) => AnySystemPath::SystemVirtual(SystemVirtualPathBuf::from(uri)),
        }
    }
}

impl From<AnySystemPath> for DocumentKey {
    fn from(value: AnySystemPath) -> Self {
        match value {
            AnySystemPath::System(system_path) => Self::File(system_path),
            AnySystemPath::SystemVirtual(virtual_path) => Self::Opaque(virtual_path.to_string()),
        }
    }
}

impl std::fmt::Display for DocumentKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File(path) => path.fmt(f),
            Self::Opaque(uri) => uri.fmt(f),
        }
    }
}

impl From<PositionEncoding> for PositionEncodingKind {
    fn from(value: PositionEncoding) -> Self {
        match value {
            PositionEncoding::UTF8 => PositionEncodingKind::UTF8,
            PositionEncoding::UTF16 => PositionEncodingKind::UTF16,
            PositionEncoding::UTF32 => PositionEncodingKind::UTF32,
        }
    }
}

impl TryFrom<&PositionEncodingKind> for PositionEncoding {
    type Error = ();

    fn try_from(value: &PositionEncodingKind) -> Result<Self, Self::Error> {
        Ok(if value == &PositionEncodingKind::UTF8 {
            PositionEncoding::UTF8
        } else if value == &PositionEncodingKind::UTF16 {
            PositionEncoding::UTF16
        } else if value == &PositionEncodingKind::UTF32 {
            PositionEncoding::UTF32
        } else {
            return Err(());
        })
    }
}
