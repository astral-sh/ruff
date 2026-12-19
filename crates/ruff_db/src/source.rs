use std::borrow::Cow;
use std::ops::Deref;
use std::sync::Arc;

use ruff_diagnostics::SourceMap;
use ruff_notebook::Notebook;
use ruff_python_ast::PySourceType;
use ruff_python_ast::script::ScriptTag;
use ruff_source_file::LineIndex;

use crate::Db;
use crate::files::{File, FilePath};
use crate::system::System;

/// Reads the source text of a python text file (must be valid UTF8) or notebook.
pub fn source_text(db: &dyn Db, file: File) -> SourceText {
    cached::source_text(db, file).load()
}

/// Try to shrink the cached text of a file that has finished checking.
/// A later read restores this revision's snapshot from memory.
pub fn compress_source_text(db: &dyn Db, file: File) {
    cached::source_text(db, file).compress();
}

mod cached {
    use arc_swap::ArcSwap;
    use get_size2::{GetSize, GetSizeTracker};

    use super::{Arc, Db, File, SourceText, SourceTextInner, SourceTextKind, read_source_text};

    #[salsa::tracked(returns(ref), heap_size=ruff_memory_usage::heap_size)]
    pub(super) fn source_text(db: &dyn Db, file: File) -> CachedSourceText {
        CachedSourceText(ArcSwap::from_pointee(Representation::Expanded(
            read_source_text(db, file),
        )))
    }

    /// Every representation holds the same snapshot of the file. Readers own
    /// their source handles, so changing the representation only affects future reads.
    pub(super) struct CachedSourceText(ArcSwap<Representation>);

    #[derive(GetSize)]
    enum Representation {
        Expanded(SourceText),
        Compressed(Box<[u8]>),
    }

    impl CachedSourceText {
        pub(super) fn load(&self) -> SourceText {
            let entry = self.0.load();
            match entry.as_ref() {
                Representation::Expanded(source) => source.clone(),
                Representation::Compressed(bytes) => {
                    let source = decompress(bytes);
                    let expanded = Arc::new(Representation::Expanded(source.clone()));
                    let previous = self.0.compare_and_swap(&entry, expanded);
                    // Reuse the buffer if another reader already published it.
                    if let Representation::Expanded(winner) = previous.as_ref() {
                        return winner.clone();
                    }
                    source
                }
            }
        }

        pub(super) fn compress(&self) {
            let entry = self.0.load();
            let Representation::Expanded(source) = entry.as_ref() else {
                return;
            };
            // Shared buffers, including editor overrides, would stay allocated.
            // This is a hint because readers can acquire handles during compression.
            if Arc::strong_count(&source.inner) == 1
                && let Some(bytes) = compress_text(&source.inner)
            {
                let compressed = Arc::new(Representation::Compressed(bytes));
                self.0.compare_and_swap(&entry, compressed);
            }
        }
    }

    impl GetSize for CachedSourceText {
        fn get_heap_size_with_tracker<T: GetSizeTracker>(&self, tracker: T) -> (usize, T) {
            self.0.load().get_heap_size_with_tracker(tracker)
        }
    }

    fn compress_text(source: &SourceTextInner) -> Option<Box<[u8]>> {
        let SourceTextInner {
            kind: SourceTextKind::Text(text),
            read_error: None,
        } = source
        else {
            return None;
        };
        if text.is_empty() || u32::try_from(text.len()).is_err() {
            return None;
        }

        let compressed = lz4_flex::compress_prepend_size(text.as_bytes());
        (compressed.len() < text.len()).then(|| compressed.into_boxed_slice())
    }

    fn decompress(bytes: &[u8]) -> SourceText {
        let bytes = lz4_flex::decompress_size_prepended(bytes).expect("valid compressed source");
        let text = String::from_utf8(bytes).expect("source was UTF-8 before compression");
        SourceText {
            inner: Arc::new(SourceTextInner {
                kind: SourceTextKind::Text(text),
                read_error: None,
            }),
        }
    }

    impl PartialEq for CachedSourceText {
        fn eq(&self, other: &Self) -> bool {
            self.load() == other.load()
        }
    }
}

/// Reads the source text of a Python file or notebook without caching it in Salsa.
///
/// Prefer [`source_text`] unless the caller caches a smaller result and is unlikely
/// to need the source again.
pub fn read_source_text(db: &dyn Db, file: File) -> SourceText {
    let path = file.path(db);
    let _span = tracing::trace_span!("source_text", file = %path).entered();
    let mut read_error = None;

    if let Some(source) = file.source_text_override(db) {
        return source.clone();
    }

    let kind = if is_notebook_path(db.system(), path) {
        file.read_to_notebook(db)
            .unwrap_or_else(|error| {
                tracing::debug!("Failed to read notebook '{path}': {error}");

                read_error = Some(SourceTextError::FailedToReadNotebook(error.to_string()));
                Notebook::empty()
            })
            .into()
    } else {
        file.read_to_string(db)
            .unwrap_or_else(|error| {
                tracing::debug!("Failed to read file '{path}': {error}");

                read_error = Some(SourceTextError::FailedToReadFile(error.to_string()));
                String::new()
            })
            .into()
    };

    SourceText {
        inner: Arc::new(SourceTextInner { kind, read_error }),
    }
}

/// Returns the PEP 723 script tag embedded in `file`.
///
/// Most files have no script tag. Boxing keeps the cached result compact when it is `None`.
#[salsa::tracked(returns(as_deref))]
pub fn script_tag(db: &dyn Db, file: File) -> Option<Box<ScriptTag>> {
    let path = file.path(db);
    if path.is_vendored_path() {
        return None;
    }

    // Notebook outputs can be large, so skip notebooks before reading their contents.
    if is_notebook(db, file) {
        return None;
    }

    let source = source_text(db, file);
    ScriptTag::parse(&source).map(Box::new)
}

/// Returns whether a file is a notebook without reading its contents.
pub fn is_notebook(db: &dyn Db, file: File) -> bool {
    if let Some(source) = file.source_text_override(db) {
        return source.is_notebook();
    }

    // The editor can change a file's source type without changing its path.
    let _ = file.revision(db);

    is_notebook_path(db.system(), file.path(db))
}

fn is_notebook_path(system: &dyn System, path: &FilePath) -> bool {
    let source_type = match path {
        FilePath::System(path) => system.source_type(path),
        FilePath::SystemVirtual(system_virtual) => system.virtual_path_source_type(system_virtual),
        FilePath::Vendored(_) => return false,
    };

    let with_extension_fallback =
        source_type.or_else(|| PySourceType::try_from_extension(path.extension()?));

    with_extension_fallback == Some(PySourceType::Ipynb)
}

/// The source text of a file containing python code.
///
/// The file containing the source text can either be a text file or a notebook.
///
/// Cheap cloneable in `O(1)`.
#[derive(Clone, Eq, PartialEq, get_size2::GetSize)]
pub struct SourceText {
    inner: Arc<SourceTextInner>,
}

impl SourceText {
    /// Returns the python code as a `str`.
    pub fn as_str(&self) -> &str {
        match &self.inner.kind {
            SourceTextKind::Text(source) => source,
            SourceTextKind::Notebook { notebook } => notebook.source_code(),
        }
    }

    /// Returns the underlying notebook if this is a notebook file.
    pub fn as_notebook(&self) -> Option<&Notebook> {
        match &self.inner.kind {
            SourceTextKind::Notebook { notebook } => Some(notebook),
            SourceTextKind::Text(_) => None,
        }
    }

    /// Returns `true` if this is a notebook source file.
    pub fn is_notebook(&self) -> bool {
        matches!(&self.inner.kind, SourceTextKind::Notebook { .. })
    }

    /// Returns `true` if there was an error when reading the content of the file.
    pub fn read_error(&self) -> Option<&SourceTextError> {
        self.inner.read_error.as_ref()
    }

    /// Returns a new instance for this file with the updated source text (Python code).
    ///
    /// Uses the `source_map` to preserve the cell-boundaries.
    #[must_use]
    pub fn with_text(&self, new_text: String, source_map: &SourceMap) -> Self {
        let new_kind = match &self.inner.kind {
            SourceTextKind::Text(_) => SourceTextKind::Text(new_text),

            SourceTextKind::Notebook { notebook } => {
                let mut new_notebook = notebook.as_ref().clone();
                new_notebook.update(source_map, new_text);
                SourceTextKind::Notebook {
                    notebook: new_notebook.into(),
                }
            }
        };

        Self {
            inner: Arc::new(SourceTextInner {
                kind: new_kind,
                read_error: self.inner.read_error.clone(),
            }),
        }
    }

    pub fn to_bytes(&self) -> Cow<'_, [u8]> {
        match &self.inner.kind {
            SourceTextKind::Text(source) => Cow::Borrowed(source.as_bytes()),
            SourceTextKind::Notebook { notebook } => {
                let mut output: Vec<u8> = Vec::new();
                notebook
                    .write(&mut output)
                    .expect("writing to a Vec should never fail");

                Cow::Owned(output)
            }
        }
    }
}

impl Deref for SourceText {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Debug for SourceText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut dbg = f.debug_tuple("SourceText");

        match &self.inner.kind {
            SourceTextKind::Text(text) => {
                dbg.field(text);
            }
            SourceTextKind::Notebook { notebook } => {
                dbg.field(notebook);
            }
        }

        dbg.finish()
    }
}

#[derive(Eq, PartialEq, get_size2::GetSize, Clone)]
struct SourceTextInner {
    kind: SourceTextKind,
    read_error: Option<SourceTextError>,
}

#[derive(Eq, PartialEq, get_size2::GetSize, Clone)]
enum SourceTextKind {
    Text(String),
    Notebook {
        // Jupyter notebooks are not very relevant for memory profiling, and contain
        // arbitrary JSON values that do not implement the `GetSize` trait.
        #[get_size(ignore)]
        notebook: Box<Notebook>,
    },
}

impl From<String> for SourceTextKind {
    fn from(value: String) -> Self {
        SourceTextKind::Text(value)
    }
}

impl From<Notebook> for SourceTextKind {
    fn from(notebook: Notebook) -> Self {
        SourceTextKind::Notebook {
            notebook: Box::new(notebook),
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq, Clone, get_size2::GetSize)]
pub enum SourceTextError {
    #[error("Failed to read notebook: {0}")]
    FailedToReadNotebook(String),
    #[error("Failed to read file: {0}")]
    FailedToReadFile(String),
}

/// Computes the [`LineIndex`] for `file`.
#[salsa::tracked(returns(clone), heap_size=ruff_memory_usage::heap_size)]
pub fn line_index(db: &dyn Db, file: File) -> LineIndex {
    let _span = tracing::trace_span!("line_index", ?file).entered();

    let source = source_text(db, file);

    LineIndex::from_source_text(&source)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Barrier};

    use salsa::EventKind;
    use salsa::Setter as _;

    use ruff_source_file::OneIndexed;
    use ruff_text_size::TextSize;

    use crate::files::system_path_to_file;
    use crate::source::{cached, compress_source_text, line_index, source_text};
    use crate::system::{DbWithTestSystem as _, DbWithWritableSystem as _, SystemPath};
    use crate::tests::TestDb;

    #[test]
    fn readers_share_the_buffer_before_and_after_compression() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemPath::new("test.py");
        let original = "x = 1\n".repeat(1_000);
        db.write_file(path, &original)?;
        let file = system_path_to_file(&db, path).unwrap();
        let cache = cached::source_text(&db, file);

        let held = cache.load();
        cache.compress();
        assert!(Arc::ptr_eq(&held.inner, &cache.load().inner));

        drop(held);
        cache.compress();
        assert!(ruff_memory_usage::heap_size(cache) < original.len());

        let start = Barrier::new(2);
        let read = || {
            start.wait();
            cache.load()
        };
        let (first, second) = std::thread::scope(|scope| {
            let first = scope.spawn(read);
            let second = read();
            (first.join().unwrap(), second)
        });
        assert_eq!(first.as_str(), original);
        assert!(Arc::ptr_eq(&first.inner, &second.inner));
        Ok(())
    }

    #[test]
    fn compression_preserves_the_snapshot_until_sync() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemPath::new("test.py");
        let original = "value = 'héllo'\n".repeat(100);
        db.write_file(path, &original)?;
        let file = system_path_to_file(&db, path).unwrap();

        compress_source_text(&db, file);
        db.memory_file_system().write_file(path, "changed")?;
        assert_eq!(source_text(&db, file).as_str(), original);

        compress_source_text(&db, file);
        file.sync(&mut db);
        assert_eq!(source_text(&db, file).as_str(), "changed");
        Ok(())
    }

    #[test]
    fn re_runs_query_when_file_revision_changes() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemPath::new("test.py");

        db.write_file(path, "x = 10")?;

        let file = system_path_to_file(&db, path).unwrap();

        assert_eq!(source_text(&db, file).as_str(), "x = 10");

        db.write_file(path, "x = 20").unwrap();

        assert_eq!(source_text(&db, file).as_str(), "x = 20");

        Ok(())
    }

    #[test]
    fn text_is_cached_if_revision_is_unchanged() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemPath::new("test.py");

        db.write_file(path, "x = 10")?;

        let file = system_path_to_file(&db, path).unwrap();

        assert_eq!(source_text(&db, file).as_str(), "x = 10");

        // Change the file permission only
        file.set_permissions(&mut db).to(Some(0o777));

        db.clear_salsa_events();
        assert_eq!(source_text(&db, file).as_str(), "x = 10");

        let events = db.take_salsa_events();

        assert!(
            !events
                .iter()
                .any(|event| matches!(event.kind, EventKind::WillExecute { .. }))
        );

        Ok(())
    }

    #[test]
    fn line_index_for_source() -> crate::system::Result<()> {
        let mut db = TestDb::new();
        let path = SystemPath::new("test.py");

        db.write_file(path, "x = 10\ny = 20")?;

        let file = system_path_to_file(&db, path).unwrap();
        let index = line_index(&db, file);
        let source = source_text(&db, file);

        assert_eq!(index.line_count(), 2);
        assert_eq!(
            index.line_start(OneIndexed::from_zero_indexed(0), source.as_str()),
            TextSize::new(0)
        );

        Ok(())
    }

    #[test]
    fn notebook() -> crate::system::Result<()> {
        let mut db = TestDb::new();

        let path = SystemPath::new("test.ipynb");
        db.write_file(
            path,
            r#"
{
    "cells": [{"cell_type": "code", "source": ["x = 10"], "metadata": {}, "outputs": []}],
    "metadata": {
        "kernelspec": {
            "display_name": "Python (ruff)",
            "language": "python",
            "name": "ruff"
        },
        "language_info": {
            "file_extension": ".py",
            "mimetype": "text/x-python",
            "name": "python",
            "nbconvert_exporter": "python",
            "pygments_lexer": "ipython3",
            "version": "3.11.3"
        }
     },
     "nbformat": 4,
     "nbformat_minor": 4
}"#,
        )?;

        let file = system_path_to_file(&db, path).unwrap();
        let source = source_text(&db, file);

        assert!(source.is_notebook());
        assert_eq!(source.as_str(), "x = 10\n");
        assert!(source.as_notebook().is_some());

        Ok(())
    }
}
