use lsp_types::{self as types, DidChangeConfigurationNotification};

use crate::server::Result;
use crate::server::api::traits::{NotificationHandler, SyncNotificationHandler};
use crate::session::Session;
use crate::session::client::Client;

pub(crate) struct DidChangeConfigurationHandler;

impl NotificationHandler for DidChangeConfigurationHandler {
    type NotificationType = DidChangeConfigurationNotification;
}

impl SyncNotificationHandler for DidChangeConfigurationHandler {
    fn run(
        session: &mut Session,
        client: &Client,
        _params: types::DidChangeConfigurationParams,
    ) -> Result<()> {
        // Ignore the settings in the notification: their format is client-specific, and they
        // aren't scoped to a workspace folder. Pulling the configuration again gives us the
        // complete settings of each workspace folder.
        tracing::debug!("Received configuration change notification");
        session.request_workspace_folder_configuration_update(client);
        Ok(())
    }
}
