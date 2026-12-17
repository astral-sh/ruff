use lsp_server::RequestId;
use lsp_types::CancelNotification;
use lsp_types::CancelParams;

use crate::server::api::traits::{
    NotificationHandler, NotificationResult, SyncNotificationHandler,
};
use crate::session::Session;
use crate::session::client::Client;

pub(crate) struct CancelNotificationHandler;

impl NotificationHandler for CancelNotificationHandler {
    type NotificationType = CancelNotification;
}

impl SyncNotificationHandler for CancelNotificationHandler {
    fn run(session: &mut Session, client: &Client, params: CancelParams) -> NotificationResult {
        let id: RequestId = match params.id {
            lsp_types::Id::Int(id) => id.into(),
            lsp_types::Id::String(id) => id.into(),
        };

        client.cancel(session, id);

        Ok(None)
    }
}
