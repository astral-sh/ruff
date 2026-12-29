use crate::server::Result;
use crate::server::api::LSPResult;
use crate::server::api::diagnostics::clear_diagnostics_for_document;
use crate::session::{Client, Session};
use lsp_types::{self as types, DidCloseTextDocumentNotification};

pub(crate) struct DidClose;

impl super::NotificationHandler for DidClose {
    type NotificationType = DidCloseTextDocumentNotification;
}

impl super::SyncNotificationHandler for DidClose {
    fn run(
        session: &mut Session,
        client: &Client,
        types::DidCloseTextDocumentParams {
            text_document: types::TextDocumentIdentifier { uri },
        }: types::DidCloseTextDocumentParams,
    ) -> Result<()> {
        let key = session.key_from_uri(uri.clone());
        // Publish an empty diagnostic report for the document. This will de-register any existing diagnostics.
        let Some(snapshot) = session.take_snapshot(uri.clone()) else {
            tracing::debug!(
                "Unable to close document with key {key} - the snapshot was unavailable"
            );
            return Ok(());
        };
        clear_diagnostics_for_document(uri, snapshot.query().version(), client)?;

        session
            .close_document(&key)
            .with_failure_code(lsp_server::ErrorCode::InternalError)
    }
}
