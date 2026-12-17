use lsp_types::{
    DidCloseNotebookDocumentNotification, DidCloseNotebookDocumentParams,
    NotebookDocumentIdentifier,
};

use crate::server::api::LSPResult;
use crate::server::api::traits::{
    NotificationHandler, NotificationResult, SyncNotificationHandler,
};
use crate::session::Session;
use crate::session::client::Client;

pub(crate) struct DidCloseNotebookHandler;

impl NotificationHandler for DidCloseNotebookHandler {
    type NotificationType = DidCloseNotebookDocumentNotification;
}

impl SyncNotificationHandler for DidCloseNotebookHandler {
    fn run(
        session: &mut Session,
        client: &Client,
        params: DidCloseNotebookDocumentParams,
    ) -> NotificationResult {
        let DidCloseNotebookDocumentParams {
            notebook_document: NotebookDocumentIdentifier { uri },
            ..
        } = params;

        let document = session
            .open_document_handle(&uri)
            .with_failure_code(lsp_server::ErrorCode::InternalError)?;

        // We don't need to call publish any diagnostics because we clear
        // the diagnostics when closing the corresponding cell documents.
        let _ = document
            .close(session, client)
            .with_failure_code(lsp_server::ErrorCode::InternalError)?;

        Ok(None)
    }
}
