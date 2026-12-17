use lsp_server::ErrorCode;
use lsp_types::{self as types, DidChangeNotebookDocumentNotification};

use crate::server::api::LSPResult;
use crate::server::api::diagnostics::publish_diagnostics_if_needed;
use crate::server::api::traits::{
    NotificationHandler, NotificationResult, SyncNotificationHandler,
};
use crate::session::Session;
use crate::session::client::Client;

pub(crate) struct DidChangeNotebookHandler;

impl NotificationHandler for DidChangeNotebookHandler {
    type NotificationType = DidChangeNotebookDocumentNotification;
}

impl SyncNotificationHandler for DidChangeNotebookHandler {
    fn run(
        session: &mut Session,
        client: &Client,
        types::DidChangeNotebookDocumentParams {
            notebook_document: types::VersionedNotebookDocumentIdentifier { uri, version },
            change: types::NotebookDocumentChangeEvent { cells, metadata },
        }: types::DidChangeNotebookDocumentParams,
    ) -> NotificationResult {
        let mut document = session
            .open_document_handle(&uri)
            .with_failure_code(ErrorCode::InternalError)?;

        document
            .update_notebook_document(session, client, cells, metadata, version)
            .with_failure_code(ErrorCode::InternalError)?;

        Ok(publish_diagnostics_if_needed(&document, session, client))
    }
}
