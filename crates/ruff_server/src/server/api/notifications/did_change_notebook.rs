use crate::server::Result;
use crate::server::api::LSPResult;
use crate::server::api::diagnostics::{
    clear_diagnostics_for_uri, publish_diagnostics_for_document,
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
            change:
                types::NotebookDocumentChangeEvent {
                    mut cells,
                    metadata,
                },
        }: types::DidChangeNotebookDocumentParams,
    ) -> Result<()> {
        // VS Code sends `did_close` without `textDocument/didClose` when a cell's language changes
        // away from Python, so take it here to clear stale diagnostics after updating.
        let closed_cells = cells
            .as_mut()
            .and_then(|cells| cells.structure.as_mut())
            .and_then(|structure| structure.did_close.take());

        let key = session.key_from_uri(uri);
        session
            .update_notebook_document(&key, cells, metadata, version)
            .with_failure_code(ErrorCode::InternalError)?;

        // publish new diagnostics
        let snapshot = session
            .take_snapshot(key.into_uri())
            .expect("snapshot should be available");
        publish_diagnostics_for_document(&snapshot, client)?;

        if let Some(closed_cells) = closed_cells {
            let version = Some(snapshot.query().version());
            for cell in closed_cells {
                clear_diagnostics_for_uri(cell.uri, version, client)?;
            }
        }

        Ok(())
    }
}
