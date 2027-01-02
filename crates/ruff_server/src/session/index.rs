use std::borrow::Cow;
use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::{collections::BTreeMap, path::Path, sync::Arc};

use anyhow::anyhow;
use lsp_types::{FileEvent, Uri};
use ruff_db::diagnostic::Diagnostic;
use ruff_workspace::Settings;
use ruff_workspace::script::Script;
use rustc_hash::{FxHashMap, FxHashSet};
use thiserror::Error;

pub(crate) use ruff_settings::RuffSettings;

use crate::edit::LanguageId;
use crate::session::Client;
use crate::session::options::Combine;
use crate::session::settings::GlobalClientSettings;
use crate::workspace::{Workspace, Workspaces};
use crate::{
    PositionEncoding, TextDocument,
    edit::{DocumentKey, DocumentVersion, NotebookDocument},
};

use super::settings::ClientSettings;

mod ruff_settings;

/// Stores and tracks all open documents in a session, along with their associated settings.
#[derive(Default)]
pub(crate) struct Index {
    /// Maps all document file URIs to the associated document controller
    documents: FxHashMap<Uri, DocumentController>,

    /// Maps opaque cell URIs to a notebook URI (document)
    notebook_cells: FxHashMap<Uri, Uri>,

    /// Maps a workspace folder root to its settings.
    settings: WorkspaceSettingsIndex,
}

/// Settings associated with a workspace.
struct WorkspaceSettings {
    client_settings: Arc<ClientSettings>,
    ruff_settings: ruff_settings::RuffSettingsIndex,
}

/// A mutable handler to an underlying document.
#[derive(Debug)]
enum DocumentController {
    Text(Arc<TextDocument>),
    Notebook(Arc<NotebookDocument>),
}

/// A read-only query to an open document.
/// This query can 'select' a text document, full notebook, or a specific notebook cell.
/// It also includes document settings.
pub(crate) enum DocumentQuery {
    Text {
        file_uri: Uri,
        document: Arc<TextDocument>,
        settings: Arc<RuffSettings>,
        script: OnceLock<Result<Option<Script>, Diagnostic>>,
    },
    Notebook {
        /// The selected notebook cell, if it exists.
        cell_uri: Option<Uri>,
        /// The URI of the notebook.
        file_uri: Uri,
        notebook: Arc<NotebookDocument>,
        settings: Arc<RuffSettings>,
    },
}

impl Index {
    pub(super) fn new(
        workspaces: &Workspaces,
        global: &GlobalClientSettings,
        client: &Client,
    ) -> crate::Result<Self> {
        let mut settings = WorkspaceSettingsIndex::default();
        for workspace in &**workspaces {
            settings.register_workspace(workspace, global, client)?;
        }

        Ok(Self {
            documents: FxHashMap::default(),
            notebook_cells: FxHashMap::default(),
            settings,
        })
    }

    pub(super) fn text_document_uris(&self) -> impl Iterator<Item = &Uri> + '_ {
        self.documents
            .iter()
            .filter(|(_, doc)| doc.as_text().is_some())
            .map(|(uri, _)| uri)
    }

    pub(super) fn notebook_document_uris(&self) -> impl Iterator<Item = &Uri> + '_ {
        self.documents
            .iter()
            .filter(|(_, doc)| doc.as_notebook().is_some())
            .map(|(uri, _)| uri)
    }

    pub(super) fn update_text_document(
        &mut self,
        key: &DocumentKey,
        content_changes: Vec<lsp_types::TextDocumentContentChangeEvent>,
        new_version: DocumentVersion,
        encoding: PositionEncoding,
    ) -> crate::Result<()> {
        let controller = self.document_controller_for_key(key)?;
        let Some(document) = controller.as_text_mut() else {
            anyhow::bail!("Text document URI does not point to a text document");
        };

        if content_changes.is_empty() {
            document.update_version(new_version);
            return Ok(());
        }

        document.apply_changes(content_changes, new_version, encoding);

        Ok(())
    }

    pub(super) fn key_from_uri(&self, uri: Uri) -> DocumentKey {
        if self.notebook_cells.contains_key(&uri) {
            DocumentKey::NotebookCell(uri)
        } else if self
            .documents
            .get(&uri)
            .is_some_and(|controller| controller.as_notebook().is_some())
        {
            DocumentKey::Notebook(uri)
        } else {
            DocumentKey::Text(uri)
        }
    }

    pub(super) fn update_notebook_document(
        &mut self,
        key: &DocumentKey,
        cells: Option<lsp_types::NotebookDocumentCellChanges>,
        metadata: Option<serde_json::Map<String, serde_json::Value>>,
        new_version: DocumentVersion,
        encoding: PositionEncoding,
    ) -> crate::Result<()> {
        // update notebook cell index
        if let Some(lsp_types::NotebookDocumentCellChangeStructure {
            did_open: Some(did_open),
            ..
        }) = cells.as_ref().and_then(|cells| cells.structure.as_ref())
        {
            let Some(path) = self.uri_for_key(key).cloned() else {
                anyhow::bail!("Tried to open unavailable document `{key}`");
            };

            for opened_cell in did_open {
                self.notebook_cells
                    .insert(opened_cell.uri.clone(), path.clone());
            }
            // deleted notebook cells are closed via textDocument/didClose - we don't close them here.
        }

        let controller = self.document_controller_for_key(key)?;
        let Some(notebook) = controller.as_notebook_mut() else {
            anyhow::bail!("Notebook document URI does not point to a notebook document");
        };

        notebook.update(cells, metadata, new_version, encoding)?;
        Ok(())
    }

    pub(super) fn open_workspace_folder(
        &mut self,
        uri: Uri,
        global: &GlobalClientSettings,
        client: &Client,
    ) -> crate::Result<()> {
        // TODO(jane): Find a way for workspace client settings to be added or changed dynamically.
        self.settings
            .register_workspace(&Workspace::new(uri), global, client)
    }

    pub(super) fn close_workspace_folder(&mut self, workspace_uri: &Uri) -> crate::Result<()> {
        let workspace_path = workspace_uri.to_file_path().map_err(|()| {
            anyhow!("Failed to convert workspace URI to file path: {workspace_uri}")
        })?;

        self.settings
            .remove(&workspace_path)
            .ok_or_else(|| anyhow!("Tried to remove non-existent workspace URI {workspace_uri}"))?;

        // O(n) complexity, which isn't ideal... but this is an uncommon operation.
        self.documents
            .retain(|uri, _| !Path::new(uri.path()).starts_with(&workspace_path));
        self.notebook_cells
            .retain(|_, uri| !Path::new(uri.path()).starts_with(&workspace_path));

        Ok(())
    }

    pub(super) fn make_document_ref(
        &self,
        key: DocumentKey,
        global: &GlobalClientSettings,
    ) -> Option<DocumentQuery> {
        let uri = self.uri_for_key(&key)?.clone();

        let document_settings = self
            .settings_for_uri(&uri)
            .map(|settings| {
                if let Ok(file_path) = uri.to_file_path() {
                    settings.ruff_settings.get(&file_path)
                } else {
                    // For a new unsaved and untitled document, use the ruff settings from the top of the workspace
                    // but only IF:
                    // * It is the only workspace
                    // * The ruff setting is at the top of the workspace (in the root folder)
                    // Otherwise, use the fallback settings.
                    if self.settings.len() == 1 {
                        let workspace_path = self.settings.keys().next().unwrap();
                        settings.ruff_settings.get(&workspace_path.join("untitled"))
                    } else {
                        tracing::debug!("Use the fallback settings for the new document '{uri}'.");
                        settings.ruff_settings.fallback()
                    }
                }
            })
            .unwrap_or_else(|| {
                tracing::warn!(
                    "No settings available for {} - falling back to default settings",
                    uri
                );
                // The path here is only for completeness, it's okay to use a non-existing path
                // in case this is an unsaved (untitled) document.
                let path = Path::new(uri.path());
                let root = path.parent().unwrap_or(path);
                Arc::new(RuffSettings::fallback(
                    global.to_settings().editor_settings(),
                    root,
                ))
            });

        let controller = self.documents.get(&uri)?;
        let cell_uri = match key {
            DocumentKey::NotebookCell(cell_uri) => Some(cell_uri),
            _ => None,
        };
        Some(controller.make_ref(cell_uri, uri, document_settings))
    }

    /// Reload the settings for all the workspace folders that contain the changed files.
    ///
    /// This method avoids re-indexing the same workspace multiple times if multiple files
    /// belonging to the same workspace have been changed.
    ///
    /// The file events are expected to only contain paths that map to configuration files. This is
    /// registered in [`try_register_capabilities`] method.
    ///
    /// [`try_register_capabilities`]: crate::server::Server::try_register_capabilities
    pub(super) fn reload_settings(&mut self, changes: &[FileEvent], client: &Client) {
        let mut indexed = FxHashSet::default();

        for change in changes {
            let Ok(changed_path) = change.uri.to_file_path() else {
                // Files that don't map to a path can't be a workspace configuration file.
                return;
            };

            let Some(enclosing_folder) = changed_path.parent() else {
                return;
            };

            for (root, settings) in self
                .settings
                .range_mut(..=enclosing_folder.to_path_buf())
                .rev()
            {
                if !enclosing_folder.starts_with(root) {
                    break;
                }

                if indexed.contains(root) {
                    continue;
                }
                indexed.insert(root.clone());

                settings.ruff_settings = ruff_settings::RuffSettingsIndex::new(
                    client,
                    root,
                    settings.client_settings.editor_settings(),
                    false,
                );
            }
        }
    }

    pub(super) fn open_text_document(&mut self, uri: Uri, document: TextDocument) {
        self.documents
            .insert(uri, DocumentController::new_text(document));
    }

    pub(super) fn open_notebook_document(&mut self, notebook_uri: Uri, document: NotebookDocument) {
        for cell_uri in document.uris() {
            self.notebook_cells
                .insert(cell_uri.clone(), notebook_uri.clone());
        }
        self.documents
            .insert(notebook_uri, DocumentController::new_notebook(document));
    }

    pub(super) fn close_document(&mut self, key: &DocumentKey) -> crate::Result<()> {
        // Notebook cells URIs are removed from the index here, instead of during
        // `update_notebook_document`. This is because a notebook cell, as a text document,
        // is requested to be `closed` by VS Code after the notebook gets updated.
        // This is not documented in the LSP specification explicitly, and this assumption
        // may need revisiting in the future as we support more editors with notebook support.
        if let DocumentKey::NotebookCell(uri) = key {
            if self.notebook_cells.remove(uri).is_none() {
                tracing::warn!("Tried to remove a notebook cell that does not exist: {uri}",);
            }
            return Ok(());
        }
        let Some(uri) = self.uri_for_key(key).cloned() else {
            anyhow::bail!("Tried to close unavailable document `{key}`");
        };

        let Some(document) = self.documents.remove(&uri) else {
            anyhow::bail!("tried to close document that didn't exist at {uri}")
        };
        if document.as_notebook().is_some() {
            // Remove every cell mapping for the closed notebook (including cells removed in
            // earlier `didChange` updates that never received a `textDocument/didClose`) so
            // `key_from_uri` no longer treats those URIs as cells of a closed notebook.
            self.notebook_cells
                .retain(|_, notebook_uri| notebook_uri != &uri);
        }
        Ok(())
    }

    pub(super) fn client_settings(&self, key: &DocumentKey) -> Option<Arc<ClientSettings>> {
        let uri = self.uri_for_key(key)?;
        let WorkspaceSettings {
            client_settings, ..
        } = self.settings_for_uri(uri)?;
        Some(client_settings.clone())
    }

    fn document_controller_for_key(
        &mut self,
        key: &DocumentKey,
    ) -> crate::Result<&mut DocumentController> {
        let Some(uri) = self.uri_for_key(key).cloned() else {
            anyhow::bail!("Tried to open unavailable document `{key}`");
        };
        let Some(controller) = self.documents.get_mut(&uri) else {
            anyhow::bail!("Document controller not available at `{uri}`");
        };
        Ok(controller)
    }

    fn uri_for_key<'a>(&'a self, key: &'a DocumentKey) -> Option<&'a Uri> {
        match key {
            DocumentKey::Notebook(path) | DocumentKey::Text(path) => Some(path),
            DocumentKey::NotebookCell(uri) => self.notebook_cells.get(uri),
        }
    }

    fn settings_for_uri(&self, uri: &Uri) -> Option<&WorkspaceSettings> {
        if let Ok(path) = uri.to_file_path() {
            self.settings_for_path(&path)
        } else {
            // If there's only a single workspace, use that configuration for an untitled document.
            if self.settings.len() == 1 {
                tracing::debug!(
                    "Falling back to configuration of the only active workspace for the new document '{uri}'."
                );
                self.settings.values().next()
            } else {
                None
            }
        }
    }

    fn settings_for_path(&self, path: &Path) -> Option<&WorkspaceSettings> {
        self.settings
            .range(..path.to_path_buf())
            .rfind(|(root, _)| path.starts_with(root))
            .map(|(_, settings)| settings)
    }

    /// Returns an iterator over the workspace root folders contained in this index.
    pub(super) fn workspace_root_folders(&self) -> impl Iterator<Item = &Path> {
        self.settings.keys().map(PathBuf::as_path)
    }

    /// Returns the number of open documents.
    pub(super) fn open_documents_len(&self) -> usize {
        self.documents.len()
    }

    /// Returns an iterator over the paths to the configuration files in the index.
    pub(super) fn config_file_paths(&self) -> impl Iterator<Item = &Path> {
        self.settings
            .values()
            .flat_map(|WorkspaceSettings { ruff_settings, .. }| ruff_settings.config_file_paths())
    }
}

/// Maps a workspace folder root to its settings.
#[derive(Default)]
struct WorkspaceSettingsIndex {
    index: BTreeMap<PathBuf, WorkspaceSettings>,
}

impl WorkspaceSettingsIndex {
    /// Register a workspace folder with the given settings.
    ///
    /// If the `workspace_settings` is [`Some`], it is preferred over the global settings for the
    /// workspace. Otherwise, the global settings are used exclusively.
    fn register_workspace(
        &mut self,
        workspace: &Workspace,
        global: &GlobalClientSettings,
        client: &Client,
    ) -> crate::Result<()> {
        let workspace_uri = workspace.uri();
        if workspace_uri.scheme() != "file" {
            tracing::info!("Ignoring non-file workspace URI: {workspace_uri}");
            client.show_warning_message(format_args!(
                "Ruff does not support non-file workspaces; Ignoring {workspace_uri}"
            ));
            return Ok(());
        }
        let workspace_path = workspace_uri.to_file_path().map_err(|()| {
            anyhow!("Failed to convert workspace URI to file path: {workspace_uri}")
        })?;

        let client_settings = if let Some(workspace_options) = workspace.options() {
            let options = workspace_options.clone().combine(global.options().clone());
            let settings = match options.into_settings(global.server_preview) {
                Ok(settings) => settings,
                Err(settings) => {
                    client.show_error_message(format_args!(
                        "The settings for the workspace {workspace_path} are invalid. Refer to the logs for more information.",
                        workspace_path = workspace_path.display()
                    ));
                    settings
                }
            };
            Arc::new(settings)
        } else {
            global.to_settings_arc()
        };

        let workspace_settings_index = ruff_settings::RuffSettingsIndex::new(
            client,
            &workspace_path,
            client_settings.editor_settings(),
            workspace.is_default(),
        );

        tracing::info!("Registering workspace: {}", workspace_path.display());
        self.insert(
            workspace_path,
            WorkspaceSettings {
                client_settings,
                ruff_settings: workspace_settings_index,
            },
        );

        Ok(())
    }
}

impl Deref for WorkspaceSettingsIndex {
    type Target = BTreeMap<PathBuf, WorkspaceSettings>;

    fn deref(&self) -> &Self::Target {
        &self.index
    }
}

impl DerefMut for WorkspaceSettingsIndex {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.index
    }
}

impl DocumentController {
    fn new_text(document: TextDocument) -> Self {
        Self::Text(Arc::new(document))
    }

    fn new_notebook(document: NotebookDocument) -> Self {
        Self::Notebook(Arc::new(document))
    }

    fn make_ref(
        &self,
        cell_uri: Option<Uri>,
        file_uri: Uri,
        settings: Arc<RuffSettings>,
    ) -> DocumentQuery {
        match &self {
            Self::Notebook(notebook) => DocumentQuery::Notebook {
                cell_uri,
                file_uri,
                notebook: notebook.clone(),
                settings,
            },
            Self::Text(document) => DocumentQuery::Text {
                script: OnceLock::new(),
                file_uri,
                document: document.clone(),
                settings,
            },
        }
    }

    fn as_notebook_mut(&mut self) -> Option<&mut NotebookDocument> {
        Some(match self {
            Self::Notebook(notebook) => Arc::make_mut(notebook),
            Self::Text(_) => return None,
        })
    }

    fn as_notebook(&self) -> Option<&NotebookDocument> {
        match self {
            Self::Notebook(notebook) => Some(notebook),
            Self::Text(_) => None,
        }
    }

    fn as_text(&self) -> Option<&TextDocument> {
        match self {
            Self::Text(document) => Some(document),
            Self::Notebook(_) => None,
        }
    }

    fn as_text_mut(&mut self) -> Option<&mut TextDocument> {
        Some(match self {
            Self::Text(document) => Arc::make_mut(document),
            Self::Notebook(_) => return None,
        })
    }
}

impl DocumentQuery {
    /// Retrieve the original key that describes this document query.
    pub(crate) fn make_key(&self) -> DocumentKey {
        match self {
            Self::Text { file_uri, .. } => DocumentKey::Text(file_uri.clone()),
            Self::Notebook {
                cell_uri: Some(cell_uri),
                ..
            } => DocumentKey::NotebookCell(cell_uri.clone()),
            Self::Notebook { file_uri, .. } => DocumentKey::Notebook(file_uri.clone()),
        }
    }

    /// Project settings control discovery, exclusions, and whether unsafe fixes are allowed.
    pub(crate) fn project_settings(&self) -> &RuffSettings {
        match self {
            Self::Text { settings, .. } | Self::Notebook { settings, .. } => settings,
        }
    }

    /// Resolve inline settings from this snapshot of the open buffer, once per request.
    fn script(&self) -> Result<Option<&Script>, &Diagnostic> {
        let Self::Text {
            document,
            settings,
            script,
            ..
        } = self
        else {
            return Ok(None);
        };
        script
            .get_or_init(|| {
                settings
                    .script(&self.virtual_file_path(), document.contents())
                    .map_err(|error| error.diagnostic)
            })
            .as_ref()
            .map(Option::as_ref)
    }

    /// Return the settings for linting and formatting this document.
    ///
    /// Resolve inline script settings on first use and fall back to the project settings
    /// when none apply. Invalid script metadata returns a diagnostic.
    pub(crate) fn settings(&self) -> Result<&Settings, &Diagnostic> {
        let project = self.project_settings();
        Ok(match self.script()? {
            Some(script) => script.settings(project),
            None => project,
        })
    }

    /// Generate a Python source kind used by the linter.
    pub(crate) fn make_python_source_kind(
        &self,
        source_type: ruff_python_ast::PySourceType,
    ) -> ruff_linter::source_kind::SourceKind {
        match self {
            Self::Text { document, .. } => ruff_linter::source_kind::SourceKind::Python {
                code: document.contents().to_string(),
                is_stub: source_type.is_stub(),
            },
            Self::Notebook { notebook, .. } => {
                ruff_linter::source_kind::SourceKind::ipy_notebook(notebook.make_ruff_notebook())
            }
        }
    }

    /// Attempts to access the underlying notebook document that this query is selecting.
    pub(crate) fn as_notebook(&self) -> Option<&NotebookDocument> {
        match self {
            Self::Notebook { notebook, .. } => Some(notebook),
            Self::Text { .. } => None,
        }
    }

    /// Get the source type for linter-oriented operations.
    pub(crate) fn source_type_for_lint(&self) -> ruff_python_ast::SourceType {
        match self {
            Self::Text { settings, .. } => settings
                .linter
                .extension
                .get_source_type(&self.virtual_file_path()),
            Self::Notebook { .. } => {
                ruff_python_ast::SourceType::Python(ruff_python_ast::PySourceType::Ipynb)
            }
        }
    }

    /// Get the source type for formatter-oriented operations.
    pub(crate) fn source_type_for_format(&self) -> ruff_python_ast::SourceType {
        match self {
            Self::Text { settings, .. } => settings
                .formatter
                .extension
                .get_source_type(&self.virtual_file_path()),
            Self::Notebook { .. } => {
                ruff_python_ast::SourceType::Python(ruff_python_ast::PySourceType::Ipynb)
            }
        }
    }

    /// Get the version of document selected by this query.
    pub(crate) fn version(&self) -> DocumentVersion {
        match self {
            Self::Text { document, .. } => document.version(),
            Self::Notebook { notebook, .. } => notebook.version(),
        }
    }

    /// Get the URI for the document selected by this query.
    fn file_uri(&self) -> &Uri {
        match self {
            Self::Text { file_uri, .. } | Self::Notebook { file_uri, .. } => file_uri,
        }
    }

    /// Get the path for the document selected by this query.
    ///
    /// Returns `None` if this is an unsaved (untitled) document.
    ///
    /// The path isn't guaranteed to point to a real path on the filesystem. This is the case
    /// for unsaved (untitled) documents.
    pub(crate) fn file_path(&self) -> Option<PathBuf> {
        self.file_uri().to_file_path().ok()
    }

    /// Get the path for the document selected by this query, ignoring whether the file exists on disk.
    ///
    /// Returns the URI's path if this is an unsaved (untitled) document.
    pub(crate) fn virtual_file_path(&self) -> Cow<'_, Path> {
        self.file_path()
            .map(Cow::Owned)
            .unwrap_or_else(|| Cow::Borrowed(Path::new(self.file_uri().path())))
    }

    /// Attempt to access the single inner text document selected by the query.
    /// If this query is selecting an entire notebook document, this will return `None`.
    pub(crate) fn as_single_document(&self) -> Result<&TextDocument, SingleDocumentError> {
        match self {
            Self::Text { document, .. } => Ok(document),
            Self::Notebook {
                notebook,
                file_uri,
                cell_uri,
                ..
            } => {
                if let Some(cell_uri) = cell_uri {
                    let cell = notebook
                        .cell_document_by_uri(cell_uri)
                        .ok_or_else(|| SingleDocumentError::CellDoesNotExist(cell_uri.clone()))?;
                    Ok(cell)
                } else {
                    Err(SingleDocumentError::Notebook(file_uri.clone()))
                }
            }
        }
    }

    pub(crate) fn text_document_language_id(&self) -> Option<LanguageId> {
        if let DocumentQuery::Text { document, .. } = self {
            document.language_id()
        } else {
            None
        }
    }
}

#[derive(Debug, Error)]
pub(crate) enum SingleDocumentError {
    #[error("Expected a single text document, but found a notebook document: {0}")]
    Notebook(Uri),
    #[error("Cell with URI {0} does not exist in the internal notebook document")]
    CellDoesNotExist(Uri),
}

#[cfg(test)]
mod tests {
    use lsp_types::{
        LanguageKind, NotebookCell, NotebookCellArrayChange, NotebookCellKind,
        NotebookDocumentCellChangeStructure, NotebookDocumentCellChanges, TextDocumentItem, Uri,
    };
    use serde_json::Map;

    use super::Index;
    use crate::PositionEncoding;
    use crate::edit::{DocumentKey, NotebookDocument};

    fn make_notebook(cell_uris: &[&Uri]) -> NotebookDocument {
        let cells = cell_uris
            .iter()
            .map(|uri| NotebookCell {
                kind: NotebookCellKind::Code,
                document: (*uri).clone(),
                metadata: None,
                execution_summary: None,
            })
            .collect();
        let cell_documents = cell_uris
            .iter()
            .map(|uri| {
                TextDocumentItem::new(
                    (*uri).clone(),
                    LanguageKind::Python,
                    0,
                    "x = 1\n".to_string(),
                )
            })
            .collect();
        NotebookDocument::new(0, cells, Map::default(), cell_documents).unwrap()
    }

    #[test]
    fn closing_notebook_removes_all_its_cell_mappings() {
        let mut index = Index::default();

        let notebook_a: Uri = "file:///a.ipynb".parse().unwrap();
        let cell_a0: Uri = "cell:///a.ipynb#0".parse().unwrap();
        let cell_a1: Uri = "cell:///a.ipynb#1".parse().unwrap();

        let notebook_b: Uri = "file:///b.ipynb".parse().unwrap();
        let cell_b0: Uri = "cell:///b.ipynb#0".parse().unwrap();

        index.open_notebook_document(notebook_a.clone(), make_notebook(&[&cell_a0, &cell_a1]));
        index.open_notebook_document(notebook_b, make_notebook(&[&cell_b0]));

        // Delete `cell_a1` structurally without a follow-up `textDocument/didClose`.
        let key_a = DocumentKey::Notebook(notebook_a);
        index
            .update_notebook_document(
                &key_a,
                Some(NotebookDocumentCellChanges {
                    structure: Some(NotebookDocumentCellChangeStructure {
                        array: NotebookCellArrayChange {
                            start: 1,
                            delete_count: 1,
                            cells: None,
                        },
                        did_open: None,
                        did_close: None,
                    }),
                    data: None,
                    text_content: None,
                }),
                None,
                1,
                PositionEncoding::default(),
            )
            .unwrap();

        index.close_document(&key_a).unwrap();

        assert!(matches!(
            index.key_from_uri(cell_a0.clone()),
            DocumentKey::Text(uri) if uri == cell_a0
        ));
        assert!(matches!(
            index.key_from_uri(cell_a1.clone()),
            DocumentKey::Text(uri) if uri == cell_a1
        ));
        assert!(matches!(
            index.key_from_uri(cell_b0.clone()),
            DocumentKey::NotebookCell(uri) if uri == cell_b0
        ));
    }
}
