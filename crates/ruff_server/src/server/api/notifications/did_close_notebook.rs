use crate::edit::DocumentKey;
use crate::server::Result;
use crate::server::api::LSPResult;
use crate::server::api::diagnostics::clear_diagnostics_for_document;
use crate::session::{Client, Session};
use lsp_types::{self as types, DidCloseNotebookDocumentNotification, NotebookDocumentIdentifier};

pub(crate) struct DidCloseNotebook;

impl super::NotificationHandler for DidCloseNotebook {
    type NotificationType = DidCloseNotebookDocumentNotification;
}

impl super::SyncNotificationHandler for DidCloseNotebook {
    fn run(
        session: &mut Session,
        client: &Client,
        types::DidCloseNotebookDocumentParams {
            notebook_document: NotebookDocumentIdentifier { uri },
            ..
        }: types::DidCloseNotebookDocumentParams,
    ) -> Result<()> {
        let key = session.key_from_uri(uri);
        let DocumentKey::Notebook(_) = &key else {
            tracing::debug!(
                "Unable to close notebook document with key {key} - document is not an open notebook"
            );
            return Ok(());
        };
        // Publish empty diagnostics for each cell before removing the notebook: clients either do
        // not send cell `textDocument/didClose` notifications, or send them after the notebook is
        // already closed when the cell snapshot is no longer available.
        let Some(snapshot) = session.take_snapshot(key.clone().into_uri()) else {
            tracing::debug!(
                "Unable to close notebook document with key {key} - the snapshot was unavailable"
            );
            return Ok(());
        };
        clear_diagnostics_for_document(snapshot.query(), client)?;

        session
            .close_document(&key)
            .with_failure_code(lsp_server::ErrorCode::InternalError)
    }
}
