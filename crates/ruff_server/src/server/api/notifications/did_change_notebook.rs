use crate::server::Result;
use crate::server::api::LSPResult;
use crate::server::api::diagnostics::{
    clear_diagnostics_for_document, publish_diagnostics_for_document,
};
use crate::session::{Client, Session};
use lsp_server::ErrorCode;
use lsp_types::{self as types, DidChangeNotebookDocumentNotification};

pub(crate) struct DidChangeNotebook;

impl super::NotificationHandler for DidChangeNotebook {
    type NotificationType = DidChangeNotebookDocumentNotification;
}

impl super::SyncNotificationHandler for DidChangeNotebook {
    fn run(
        session: &mut Session,
        client: &Client,
        types::DidChangeNotebookDocumentParams {
            notebook_document: types::VersionedNotebookDocumentIdentifier { uri, version },
            change: types::NotebookDocumentChangeEvent { cells, metadata },
        }: types::DidChangeNotebookDocumentParams,
    ) -> Result<()> {
        let key = session.key_from_uri(uri);
        let closed_cells = session
            .update_notebook_document(&key, cells, metadata, version)
            .with_failure_code(ErrorCode::InternalError)?;

        for uri in closed_cells {
            clear_diagnostics_for_document(uri, version, client)?;
        }

        // publish new diagnostics
        let snapshot = session
            .take_snapshot(key.into_uri())
            .expect("snapshot should be available");
        publish_diagnostics_for_document(&snapshot, client)?;

        Ok(())
    }
}
