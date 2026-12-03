//! Scheduling, I/O, and API endpoints.

use self::schedule::spawn_main_loop;
use crate::PositionEncoding;
use crate::capabilities::{ResolvedClientCapabilities, server_capabilities};
use crate::session::{ClientName, InitializationOptions, Session, warn_about_unknown_options};
use anyhow::Context;
use lsp_server::{Connection, ErrorCode, Message, Response};
use lsp_types::{
    ClientCapabilities, InitializeParams, MessageType, RootPath, Uri, WorkspaceFolders,
    WorkspaceFoldersInitializeParams,
};
use ruff_db::system::System;
use std::num::NonZeroUsize;
use std::panic::{PanicHookInfo, RefUnwindSafe};
use std::sync::Arc;

mod api;
mod lazy_work_done_progress;
mod main_loop;
mod schedule;
mod script_progress;

use crate::session::client::Client;
pub(crate) use api::Error;
pub(crate) use api::{
    publish_all_document_diagnostics, publish_diagnostics_if_needed, publish_settings_diagnostics,
};
pub(crate) use lazy_work_done_progress::LazyWorkDoneProgress;
pub(crate) use main_loop::{
    Action, ConnectionSender, Event, MainLoopReceiver, MainLoopSender, SendRequest,
};
pub(crate) use script_progress::ScriptProgress;
pub(crate) type Result<T> = std::result::Result<T, api::Error>;

/// Maximum number of requests waiting for a worker.
///
/// The exact number is arbitrary. A high limit leaves room for bursts of editor
/// requests. When the queue fills, the server rejects new background requests
/// to apply back pressure.
pub(crate) const MAX_QUEUED_REQUESTS: usize = 2048;

pub struct Server {
    connection: Connection,
    worker_threads: NonZeroUsize,
    main_loop_receiver: MainLoopReceiver,
    main_loop_sender: MainLoopSender,
    session: Session,
}

impl Server {
    pub fn new(
        worker_threads: NonZeroUsize,
        connection: Connection,
        native_system: Arc<dyn System + 'static + Send + Sync + RefUnwindSafe>,
        in_test: bool,
    ) -> crate::Result<Self> {
        let (id, init_value) = connection.initialize_start()?;

        #[expect(deprecated, reason = "Read the workspace root from legacy clients")]
        let InitializeParams {
            initialization_options,
            capabilities: client_capabilities,
            workspace_folders_initialize_params:
                WorkspaceFoldersInitializeParams { workspace_folders },
            root_uri,
            root_path,
            client_info,
            ..
        } = serde_json::from_value(init_value)
            .context("Failed to deserialize initialization parameters")?;

        let (initialization_options, deserialization_error) =
            match InitializationOptions::from_value(initialization_options) {
                Ok(options) => options,
                Err(error) => {
                    connection.sender.send(Message::Response(Response::new_err(
                        id,
                        ErrorCode::InvalidParams as i32,
                        format!("Invalid initialization options: {error:#}"),
                    )))?;
                    return Err(error).context("Failed to deserialize initialization options");
                }
            };

        if !in_test {
            crate::logging::init_logging(
                initialization_options.log_level.unwrap_or_default(),
                initialization_options.log_file.as_deref(),
            );
        }

        if let Some(error) = deserialization_error {
            tracing::error!("Failed to deserialize initialization options: {error}");
        }

        tracing::debug!("Client info: {client_info:#?}");
        tracing::debug!("Initialization options: {initialization_options:#?}");

        let resolved_client_capabilities = ResolvedClientCapabilities::new(&client_capabilities);

        tracing::debug!("Resolved client capabilities: {resolved_client_capabilities}");

        let position_encoding = Self::find_best_position_encoding(&client_capabilities);
        let server_capabilities =
            server_capabilities(position_encoding, resolved_client_capabilities);

        let version = ruff_db::program_version().unwrap_or("Unknown");
        tracing::info!("Version: {version}");

        connection.initialize_finish(
            id,
            serde_json::json!({
                "capabilities": server_capabilities,
                "serverInfo": {
                    "name": crate::SERVER_NAME,
                    "version": version
                }
            }),
        )?;

        // An edit can wait for database snapshots held by queued jobs. Workers must be
        // able to return their results while the main loop waits for those snapshots.
        let (main_loop_sender, main_loop_receiver) = crossbeam::channel::unbounded();
        let client = Client::new(main_loop_sender.clone(), connection.sender.clone());

        let unknown_options = &initialization_options.options.unknown;
        if !unknown_options.is_empty() {
            warn_about_unknown_options(&client, None, unknown_options);
        }

        let legacy_root = legacy_workspace_root(workspace_folders.as_ref(), root_uri, root_path);
        let workspace_uris = match workspace_folders {
            Some(WorkspaceFolders::WorkspaceFolderList(folders)) if !folders.is_empty() => folders
                .into_iter()
                .map(|folder| (folder.uri, false))
                .collect(),
            _ if let Some(uri) = legacy_root => vec![(uri, false)],
            _ => {
                let current_dir = native_system.current_directory();
                let uri = Uri::from_file_path(current_dir.as_std_path()).map_err(|()| {
                    anyhow::anyhow!(
                        "Failed to create a URI for the default workspace at {current_dir}"
                    )
                })?;
                tracing::info!(
                    "Using the default workspace at {current_dir} to discover configuration for standalone files"
                );
                vec![(uri, true)]
            }
        };

        Ok(Self {
            connection,
            worker_threads,
            main_loop_receiver,
            main_loop_sender,
            session: Session::new(
                resolved_client_capabilities,
                position_encoding,
                workspace_uris,
                initialization_options,
                native_system,
                ClientName::from(client_info),
                in_test,
            )?,
        })
    }

    pub fn run(mut self) -> crate::Result<()> {
        let client = Client::new(
            self.main_loop_sender.clone(),
            self.connection.sender.clone(),
        );

        let _panic_hook = ServerPanicHookHandler::new(client);

        spawn_main_loop(move || self.main_loop())?.join()
    }

    fn find_best_position_encoding(client_capabilities: &ClientCapabilities) -> PositionEncoding {
        client_capabilities
            .general
            .as_ref()
            .and_then(|general_capabilities| general_capabilities.position_encodings.as_ref())
            .and_then(|encodings| {
                encodings
                    .iter()
                    .filter_map(|encoding| PositionEncoding::try_from(encoding).ok())
                    .max() // this selects the highest priority position encoding
            })
            .unwrap_or_default()
    }
}

fn legacy_workspace_root(
    workspace_folders: Option<&WorkspaceFolders>,
    root_uri: Option<Uri>,
    root_path: Option<RootPath>,
) -> Option<Uri> {
    // An explicit empty list or null also takes precedence over legacy roots.
    if workspace_folders.is_some() {
        return None;
    }

    root_uri
        .filter(|uri| {
            uri.scheme() == "file" && uri.to_file_path().is_ok_and(|path| path.to_str().is_some())
        })
        .or_else(|| match root_path {
            Some(RootPath::String(path)) => Uri::from_file_path(path).ok(),
            _ => None,
        })
}

type PanicHook = Box<dyn Fn(&PanicHookInfo<'_>) + 'static + Sync + Send>;

struct ServerPanicHookHandler {
    hook: Option<PanicHook>,
    // Hold on to the strong reference for as long as the panic hook is set.
    _client: Arc<Client>,
}

impl ServerPanicHookHandler {
    fn new(client: Client) -> Self {
        let hook = std::panic::take_hook();
        let client = Arc::new(client);

        // Use a weak reference to the client because it must be dropped when exiting or the
        // io-threads join hangs forever (because client has a reference to the connection sender).
        let hook_client = Arc::downgrade(&client);

        // When we panic, try to notify the client.
        std::panic::set_hook(Box::new(move |panic_info| {
            use std::io::Write;

            let backtrace = std::backtrace::Backtrace::force_capture();
            tracing::error!("{panic_info}\n{backtrace}");

            // we also need to print to stderr directly for when using `$logTrace` because
            // the message won't be sent to the client.
            // But don't use `eprintln` because `eprintln` itself may panic if the pipe is broken.
            let mut stderr = std::io::stderr().lock();
            writeln!(stderr, "{panic_info}\n{backtrace}").ok();

            if let Some(client) = hook_client.upgrade() {
                client.show_message(
                    "The ty language server exited with a panic. See the logs for more details.",
                    MessageType::Error,
                );
            }
        }));

        Self {
            hook: Some(hook),
            _client: client,
        }
    }
}

impl Drop for ServerPanicHookHandler {
    fn drop(&mut self) {
        if std::thread::panicking() {
            // Calling `std::panic::set_hook` while panicking results in a panic.
            return;
        }

        if let Some(hook) = self.hook.take() {
            std::panic::set_hook(hook);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_workspace_roots_use_legacy_fields_only_when_folders_are_omitted() -> crate::Result<()>
    {
        let base = if cfg!(windows) {
            "C:/workspace"
        } else {
            "/workspace"
        };
        let root_path = RootPath::String(base.to_string());
        let path_uri = Uri::from_file_path(base).unwrap();
        let root_uri = Uri::from_file_path(format!("{base}/other")).unwrap();

        for (uri, expected) in [
            (Some(root_uri.clone()), &root_uri),
            (Some("untitled:/workspace".parse()?), &path_uri),
            (Some(format!("{path_uri}/%FF").parse()?), &path_uri),
            (None, &path_uri),
        ] {
            assert_eq!(
                legacy_workspace_root(None, uri, Some(root_path.clone())).as_ref(),
                Some(expected),
            );
        }

        for folders in [
            WorkspaceFolders::WorkspaceFolderList(Vec::new()),
            WorkspaceFolders::Null,
        ] {
            assert_eq!(
                legacy_workspace_root(
                    Some(&folders),
                    Some(root_uri.clone()),
                    Some(root_path.clone())
                ),
                None,
            );
        }
        Ok(())
    }
}
