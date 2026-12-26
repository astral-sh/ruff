//! Testing server for the ty language server.
//!
//! This module provides mock server infrastructure for testing LSP functionality using a
//! temporary directory on the real filesystem.
//!
//! The design is inspired by the Starlark LSP test server but adapted for ty server architecture.
//!
//! To get started, use the [`TestServerBuilder`] to configure the server with workspace folders,
//! enable or disable specific client capabilities, and add test files. Then, use the [`build`]
//! method to create the [`TestServer`]. This will start the server and perform the initialization
//! handshake. It might be useful to call [`wait_until_workspaces_are_initialized`] to ensure that
//! the server side initialization is complete before sending any requests.
//!
//! Once the setup is done, you can use the server to [`send_request`] and [`send_notification`] to
//! send messages to the server and [`await_response`], [`await_request`], and
//! [`await_notification`] to wait for responses, requests, and notifications from the server.
//!
//! The [`Drop`] implementation of the [`TestServer`] ensures that the server is shut down
//! gracefully using the LSP protocol. It also asserts that all messages sent by the server
//! have been handled by the test client before the server is dropped.
//!
//! [`build`]: TestServerBuilder::build
//! [`wait_until_workspaces_are_initialized`]: TestServer::wait_until_workspaces_are_initialized
//! [`send_request`]: TestServer::send_request
//! [`send_notification`]: TestServer::send_notification
//! [`await_response`]: TestServer::await_response
//! [`await_request`]: TestServer::await_request
//! [`await_notification`]: TestServer::await_notification

mod call_hierarchy;
mod closed_documents;
mod code_actions;
mod commands;
mod completions;
mod configuration;
mod diagnostic_snapshots;
mod file_watching;
mod folding_range;
mod goto_definition;
mod hover;
mod implementation;
mod initialize;
mod inlay_hints;
mod notebook;
mod publish_diagnostics;
mod pull_diagnostics;
mod rename;
mod script_preparation;
mod semantic_tokens;
mod signature_help;
mod type_hierarchy;
mod will_rename_files;
mod workspace_folders;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::Duration;
use std::{fmt, fs};

use anyhow::{Context, Result, anyhow};
use crossbeam::channel::RecvTimeoutError;
use insta::internals::SettingsBindDropGuard;
use lsp_server::{Connection, Message, RequestId, Response, ResponseError};
use lsp_types::{
    ClientCapabilities, CompletionItem, CompletionParams, CompletionRequest, CompletionResponse,
    CompletionTriggerKind, ConfigurationParams, ConfigurationRequest, DefinitionParams,
    DefinitionRequest, DefinitionResponse, DiagnosticClientCapabilities,
    DidChangeConfigurationClientCapabilities, DidChangeConfigurationNotification,
    DidChangeConfigurationParams, DidChangeTextDocumentNotification, DidChangeTextDocumentParams,
    DidChangeWatchedFilesClientCapabilities, DidChangeWatchedFilesNotification,
    DidChangeWatchedFilesParams, DidChangeWatchedFilesRegistrationOptions,
    DidChangeWorkspaceFoldersNotification, DidChangeWorkspaceFoldersParams,
    DidCloseTextDocumentNotification, DidCloseTextDocumentParams, DidOpenTextDocumentNotification,
    DidOpenTextDocumentParams, DidSaveTextDocumentNotification, DidSaveTextDocumentParams,
    DocumentDiagnosticParams, DocumentDiagnosticReport, DocumentDiagnosticRequest,
    ExitNotification, FileChangeType, FileEvent, FileSystemWatcher, FoldingRange,
    FoldingRangeParams, Hover, HoverParams, HoverRequest, InitializeParams, InitializeRequest,
    InitializeResult, InitializedNotification, InitializedParams, InlayHint,
    InlayHintClientCapabilities, InlayHintParams, InlayHintRequest, LanguageKind, Notification,
    PartialResultParams, Position, PrepareRenameRequest, PreviousResultId,
    PublishDiagnosticsClientCapabilities, Range, RegistrationRequest, Request, SemanticTokens,
    ShutdownRequest, SignatureHelp, SignatureHelpParams, SignatureHelpRequest,
    SignatureHelpTriggerKind, TextDocumentClientCapabilities, TextDocumentContentChangeEvent,
    TextDocumentIdentifier, TextDocumentItem, TextDocumentPositionParams, UnregistrationRequest,
    Uri, VersionedTextDocumentIdentifier, WorkDoneProgressParams, WorkspaceClientCapabilities,
    WorkspaceDiagnosticParams, WorkspaceDiagnosticReport, WorkspaceDiagnosticRequest,
    WorkspaceEdit, WorkspaceFolder, WorkspaceFoldersChangeEvent, WorkspaceFoldersInitializeParams,
};
use lsp_types::{FileRename, WillRenameFilesRequest};
#[cfg(feature = "test-uv")]
use ruff_db::system::System as _;
use ruff_db::system::{OsSystem, SystemPath, SystemPathBuf, SystemVirtualPath, TestSystem};
use rustc_hash::FxHashMap;
use serde_json::{Value, json};
use tempfile::TempDir;
use ty_project::UseUv;
#[cfg(feature = "test-uv")]
use ty_project::uv_test_env_vars;
use ty_server::{ClientOptions, LogLevel, Server, init_logging};

/// Number of times to retry receiving a message before giving up
const RETRY_COUNT: usize = 5;

static INIT_TRACING: OnceLock<()> = OnceLock::new();

/// Setup tracing for the test server.
///
/// This will make sure that the tracing subscriber is initialized only once, so that running
/// multiple tests does not cause multiple subscribers to be registered.
fn setup_tracing() {
    INIT_TRACING.get_or_init(|| {
        init_logging(LogLevel::Debug, None);
    });
}

/// Errors when receiving a notification or request from the server.
#[derive(thiserror::Error, Debug)]
pub(crate) enum ServerMessageError {
    #[error("waiting for message timed out")]
    Timeout,

    #[error("server disconnected")]
    ServerDisconnected,

    #[error("Failed to deserialize message body: {0}")]
    DeserializationError(#[from] serde_json::Error),
}

impl From<ReceiveError> for ServerMessageError {
    fn from(value: ReceiveError) -> Self {
        match value {
            ReceiveError::Timeout => Self::Timeout,
            ReceiveError::ServerDisconnected => Self::ServerDisconnected,
        }
    }
}

/// Errors when receiving a response from the server.
#[derive(thiserror::Error, Debug)]
pub(crate) enum AwaitResponseError {
    /// The response came back, but was an error response, not a successful one.
    #[error("request failed because the server replied with an error: {0:?}")]
    RequestFailed(ResponseError),

    #[error("received multiple responses for the same request ID: {0:#?}")]
    MultipleResponses(Box<[Response]>),

    #[error("waiting for response timed out")]
    Timeout,

    #[error("server disconnected")]
    ServerDisconnected,

    #[error("failed to deserialize response result: {0}")]
    DeserializationError(#[from] serde_json::Error),
}

impl From<ReceiveError> for AwaitResponseError {
    fn from(err: ReceiveError) -> Self {
        match err {
            ReceiveError::Timeout => Self::Timeout,
            ReceiveError::ServerDisconnected => Self::ServerDisconnected,
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub(crate) enum ReceiveError {
    #[error("waiting for message timed out")]
    Timeout,

    #[error("server disconnected")]
    ServerDisconnected,
}

/// A test server for the ty language server that provides helpers for sending requests,
/// correlating responses, and handling notifications.
pub(crate) struct TestServer {
    /// The thread that's actually running the server.
    ///
    /// This is an [`Option`] so that the join handle can be taken out when the server is dropped,
    /// allowing the server thread to be joined and cleaned up properly.
    server_thread: Option<JoinHandle<()>>,

    /// Connection to communicate with the server.
    ///
    /// This is an [`Option`] so that it can be taken out when the server is dropped, allowing
    /// the connection to be cleaned up properly.
    client_connection: Option<Connection>,

    /// Test context that provides the project root directory that holds all test files.
    ///
    /// This directory is automatically cleaned up when the [`TestServer`] is dropped.
    test_context: TestContext,

    /// Incrementing counter to automatically generate request IDs
    request_counter: i32,

    /// A mapping of request IDs to responses received from the server.
    ///
    /// Valid responses contain exactly one response but may contain multiple responses
    /// when the server sends multiple responses for a single request.
    /// The responses are guaranteed to never be empty.
    responses: FxHashMap<RequestId, smallvec::SmallVec<[Response; 1]>>,

    /// An ordered queue of all the notifications received from the server
    notifications: VecDeque<lsp_server::Notification>,

    /// An ordered queue of all the requests received from the server
    requests: VecDeque<lsp_server::Request>,

    /// The response from server initialization
    initialize_response: Option<InitializeResult>,

    /// Workspace configurations for `workspace/configuration` requests
    workspace_configurations: HashMap<Uri, ClientOptions>,

    /// Whether a Shutdown request has been sent by the test
    /// and the exit sequence should be skipped during `Drop`
    shutdown_requested: bool,
}

impl TestServer {
    /// Create a new test server with the given workspace configurations
    fn new(
        workspaces: Vec<(WorkspaceFolder, Option<ClientOptions>)>,
        test_context: TestContext,
        capabilities: ClientCapabilities,
        initialization_options: Option<Value>,
        env_vars: Vec<(String, Option<String>)>,
    ) -> Self {
        setup_tracing();

        tracing::debug!("Starting test client with capabilities {:#?}", capabilities);

        let (server_connection, client_connection) = Connection::memory();

        // Create OS system with the test directory as cwd
        let os_system = OsSystem::new(test_context.root());

        // Create test system and set environment variable overrides
        let test_system = Arc::new(TestSystem::new(os_system));
        test_system.clear_env_vars();
        for (name, value) in env_vars {
            match value {
                Some(value) => {
                    test_system.set_env_var(name, value);
                }
                None => test_system.remove_env_var(name),
            }
        }

        // Start the server in a separate thread
        let server_thread = std::thread::spawn(move || {
            // TODO: This should probably be configurable to test concurrency issues
            let worker_threads = NonZeroUsize::new(1).unwrap();

            match Server::new(worker_threads, server_connection, test_system, true) {
                Ok(server) => {
                    if let Err(err) = server.run() {
                        panic!("Server stopped with error: {err:?}");
                    }
                }
                Err(err) => {
                    panic!("Failed to create server: {err:?}");
                }
            }
        });

        let workspace_folders = workspaces
            .iter()
            .map(|(folder, _)| folder.clone())
            .collect::<Vec<_>>();

        let workspace_configurations = workspaces
            .into_iter()
            .map(|(folder, options)| (folder.uri, options.unwrap_or_default()))
            .collect::<HashMap<_, _>>();

        Self {
            server_thread: Some(server_thread),
            client_connection: Some(client_connection),
            test_context,
            request_counter: 0,
            responses: FxHashMap::default(),
            notifications: VecDeque::new(),
            requests: VecDeque::new(),
            initialize_response: None,
            workspace_configurations,
            shutdown_requested: false,
        }
        .initialize(workspace_folders, capabilities, initialization_options)
    }

    /// Perform LSP initialization handshake
    fn initialize(
        mut self,
        workspace_folders: Vec<WorkspaceFolder>,
        capabilities: ClientCapabilities,
        initialization_options: Option<Value>,
    ) -> Self {
        let init_params = InitializeParams {
            capabilities,
            workspace_folders_initialize_params: WorkspaceFoldersInitializeParams {
                workspace_folders: Some(workspace_folders.into()),
            },
            initialization_options,
            ..Default::default()
        };

        let init_request_id = self.send_request::<InitializeRequest>(init_params);
        self.initialize_response = Some(self.await_response::<InitializeRequest>(&init_request_id));
        self.send_notification::<InitializedNotification>(InitializedParams {});

        self
    }

    /// Wait until the server has initialized all workspaces.
    ///
    /// This will wait until the client receives a `workspace/configuration` request from the
    /// server, and handles the request.
    ///
    /// This should only be called if the server is expected to send this request.
    #[track_caller]
    pub(crate) fn wait_until_workspaces_are_initialized(mut self) -> Self {
        let (request_id, params) = self.await_request::<ConfigurationRequest>();
        self.handle_workspace_configuration_request(request_id, &params);
        self
    }

    /// Drain all messages from the server.
    fn drain_messages(&mut self) {
        // Don't wait too long to drain the messages, as this is called in the `Drop`
        // implementation which happens everytime the test ends.
        while let Ok(()) = self.receive(Some(Duration::from_millis(10))) {}
    }

    /// Validate that there are no pending messages from the server.
    ///
    /// This should be called before the test server is dropped to ensure that all server messages
    /// have been properly consumed by the test. If there are any pending messages, this will panic
    /// with detailed information about what was left unconsumed.
    #[track_caller]
    fn assert_no_pending_messages(&self) {
        let mut errors = Vec::new();

        if !self.responses.is_empty() {
            errors.push(format!("Unclaimed responses: {:#?}", self.responses));
        }

        if !self.notifications.is_empty() {
            errors.push(format!(
                "Unclaimed notifications: {:#?}",
                self.notifications
            ));
        }

        if !self.requests.is_empty() {
            errors.push(format!("Unclaimed requests: {:#?}", self.requests));
        }

        assert!(
            errors.is_empty(),
            "Test server has pending messages that were not consumed by the test:\n{}",
            errors.join("\n")
        );
    }

    /// Generate a new request ID
    fn next_request_id(&mut self) -> RequestId {
        self.request_counter += 1;
        RequestId::from(self.request_counter)
    }

    /// Send a message to the server.
    ///
    /// # Panics
    ///
    /// If the server is still running but the client connection got dropped, or if the server
    /// exited unexpectedly or panicked.
    #[track_caller]
    fn send(&mut self, message: Message) {
        if self
            .client_connection
            .as_ref()
            .unwrap()
            .sender
            .send(message)
            .is_err()
        {
            self.panic_on_server_disconnect();
        }
    }

    /// Send a request to the server and return the request ID.
    ///
    /// The caller can use this ID to later retrieve the response using [`await_response`].
    ///
    /// [`await_response`]: TestServer::await_response
    pub(crate) fn send_request<R>(&mut self, params: R::Params) -> RequestId
    where
        R: Request,
    {
        // Track if an Exit notification is being sent
        if R::METHOD == lsp_types::ShutdownRequest::METHOD {
            self.shutdown_requested = true;
        }

        let id = self.next_request_id();
        tracing::debug!("Client sends request `{}` with ID {}", R::METHOD, id);
        let request = lsp_server::Request::new(id.clone(), R::METHOD.to_string(), params);
        self.send(Message::Request(request));
        id
    }

    /// Send a notification to the server.
    pub(crate) fn send_notification<N>(&mut self, params: N::Params)
    where
        N: Notification,
    {
        let notification = lsp_server::Notification::new(N::METHOD.to_string(), params);
        tracing::debug!("Client sends notification `{}`", N::METHOD);
        self.send(Message::Notification(notification));
    }

    /// Wait for a server response corresponding to the given request ID.
    ///
    /// This should only be called if a request was already sent to the server via [`send_request`]
    /// which returns the request ID that should be used here.
    ///
    /// This method will remove the response from the internal data structure, so it can only be
    /// called once per request ID.
    ///
    /// # Panics
    ///
    /// If the server didn't send a response, the response failed with an error code, failed to deserialize,
    /// or the server responded twice. Use [`Self::try_await_response`] if you want a non-panicking version.
    ///
    /// [`send_request`]: TestServer::send_request
    #[track_caller]
    pub(crate) fn await_response<R>(&mut self, id: &RequestId) -> R::Result
    where
        R: Request,
    {
        self.try_await_response::<R>(id, None)
            .unwrap_or_else(|err| panic!("Failed to receive response for request {id}: {err}"))
    }

    #[track_caller]
    pub(crate) fn send_request_await<R>(&mut self, params: R::Params) -> R::Result
    where
        R: Request,
    {
        let id = self.send_request::<R>(params);
        self.try_await_response::<R>(&id, None)
            .unwrap_or_else(|err| panic!("Failed to receive response for request {id}: {err}"))
    }

    /// Wait for a server response corresponding to the given request ID.
    ///
    /// This should only be called if a request was already sent to the server via [`send_request`]
    /// which returns the request ID that should be used here.
    ///
    /// This method will remove the response from the internal data structure, so it can only be
    /// called once per request ID.
    ///
    /// [`send_request`]: TestServer::send_request
    pub(crate) fn try_await_response<R>(
        &mut self,
        id: &RequestId,
        timeout: Option<Duration>,
    ) -> Result<R::Result, AwaitResponseError>
    where
        R: Request,
    {
        loop {
            if let Some(mut responses) = self.responses.remove(id) {
                if responses.len() > 1 {
                    return Err(AwaitResponseError::MultipleResponses(
                        responses.into_boxed_slice(),
                    ));
                }

                let response = responses.pop().unwrap();

                match response.response_result {
                    Ok(result) => {
                        return Ok(serde_json::from_value::<R::Result>(result)?);
                    }
                    Err(err) => {
                        return Err(AwaitResponseError::RequestFailed(err));
                    }
                }
            }

            self.receive(timeout)?;
        }
    }

    /// Wait for a notification of the specified type from the server and return its parameters.
    ///
    /// The caller should ensure that the server is expected to send this notification type. It
    /// will keep polling the server for this notification up to 10 times before giving up after
    /// which it will return an error. It will also return an error if the notification is not
    /// received within `recv_timeout` duration.
    ///
    /// This method will remove the notification from the internal data structure, so it should
    /// only be called if the notification is expected to be sent by the server.
    ///
    /// # Panics
    ///
    /// If the server doesn't send the notification within the default timeout or
    /// the notification failed to deserialize. Use [`Self::try_await_notification`] for
    /// a panic-free alternative.
    #[track_caller]
    pub(crate) fn await_notification<N: Notification>(&mut self) -> N::Params {
        match self.try_await_notification::<N>(None) {
            Ok(result) => result,
            Err(err) => {
                panic!("Failed to receive notification `{}`: {err}", N::METHOD)
            }
        }
    }

    /// Wait for a notification of the specified type from the server and return its parameters.
    ///
    /// The caller should ensure that the server is expected to send this notification type. It
    /// will keep polling the server for this notification up to 10 times before giving up after
    /// which it will return an error. It will also return an error if the notification is not
    /// received within `recv_timeout` duration.
    ///
    /// This method will remove the notification from the internal data structure, so it should
    /// only be called if the notification is expected to be sent by the server.
    pub(crate) fn try_await_notification<N: Notification>(
        &mut self,
        timeout: Option<Duration>,
    ) -> Result<N::Params, ServerMessageError> {
        for retry_count in 0..RETRY_COUNT {
            if retry_count > 0 {
                tracing::info!("Retrying to receive `{}` notification", N::METHOD);
            }
            let notification = self
                .notifications
                .iter()
                .position(|notification| N::METHOD.as_str() == notification.method)
                .and_then(|index| self.notifications.remove(index));
            if let Some(notification) = notification {
                let params = serde_json::from_value(notification.params)?;
                return Ok(params);
            }

            self.receive(timeout)?;
        }

        Err(ServerMessageError::Timeout)
    }

    /// Collects `N` publish diagnostic notifications into a map, indexed by the document URI.
    ///
    /// ## Panics
    /// If there are multiple publish diagnostics notifications for the same document.
    #[track_caller]
    pub(crate) fn collect_publish_diagnostic_notifications(
        &mut self,
        count: usize,
    ) -> BTreeMap<Uri, Vec<lsp_types::Diagnostic>> {
        let mut results = BTreeMap::default();

        for _ in 0..count {
            let notification =
                self.await_notification::<lsp_types::PublishDiagnosticsNotification>();

            if let Some(existing) =
                results.insert(notification.uri.clone(), notification.diagnostics)
            {
                panic!(
                    "Received multiple publish diagnostic notifications for {uri}: ({existing:#?})",
                    uri = notification.uri
                );
            }
        }

        results
    }

    /// Wait for a request of the specified type from the server and return the request ID and
    /// parameters.
    ///
    /// The caller should ensure that the server is expected to send this request type. It will
    /// keep polling the server for this request up to 10 times before giving up after which it
    /// will return an error. It can also return an error if the request is not received within
    /// `recv_timeout` duration.
    ///
    /// This method will remove the request from the internal data structure, so it should only be
    /// called if the request is expected to be sent by the server.
    ///
    /// # Panics
    ///
    /// If receiving the request fails.
    #[track_caller]
    pub(crate) fn await_request<R: Request>(&mut self) -> (RequestId, R::Params) {
        match self.try_await_request::<R>(None) {
            Ok(result) => result,
            Err(err) => {
                panic!("Failed to receive server request `{}`: {err}", R::METHOD)
            }
        }
    }

    /// Wait for and acknowledge a server-requested diagnostic refresh.
    pub(crate) fn await_diagnostic_refresh(&mut self) {
        let (id, ()) = self.await_request::<lsp_types::DiagnosticRefreshRequest>();
        self.send(Message::Response(Response::new_ok(id, ())));
    }

    /// Acknowledge a successful server-to-client request.
    pub(crate) fn acknowledge_request(&mut self, id: RequestId) {
        self.send(Message::Response(Response::new_ok(id, ())));
    }

    pub(crate) fn watcher_registration_request(
        &mut self,
    ) -> Result<(RequestId, String, Vec<FileSystemWatcher>)> {
        let (request_id, params) = self.await_request::<RegistrationRequest>();
        let [registration] = params.registrations.as_slice() else {
            anyhow::bail!("expected exactly one file watcher registration");
        };
        anyhow::ensure!(
            registration.method == "workspace/didChangeWatchedFiles",
            "unexpected registration method: {}",
            registration.method
        );
        let options: DidChangeWatchedFilesRegistrationOptions = serde_json::from_value(
            registration
                .register_options
                .clone()
                .context("expected file watcher options")?,
        )?;
        Ok((request_id, registration.id.clone(), options.watchers))
    }

    pub(crate) fn acknowledge_unregistration(&mut self) -> Result<String> {
        let (request_id, params) = self.await_request::<UnregistrationRequest>();
        let [unregistration] = params.unregisterations.as_slice() else {
            anyhow::bail!("expected exactly one unregistration");
        };
        let registration_id = unregistration.id.clone();
        self.acknowledge_request(request_id);
        Ok(registration_id)
    }

    /// Checks server-created progress with matching begin, report, and end notifications.
    #[cfg(feature = "test-uv")]
    #[track_caller]
    pub(crate) fn assert_work_done_progress(
        &mut self,
        expected_title: &str,
    ) -> Result<lsp_types::WorkDoneProgressEnd> {
        let (request_id, progress) =
            self.await_request::<lsp_types::WorkDoneProgressCreateRequest>();
        self.send(Message::Response(Response::new_ok(request_id, ())));

        let begin = self.await_notification::<lsp_types::ProgressNotification>();
        assert_eq!(begin.token, progress.token);
        assert_eq!(begin.value["kind"], "begin");
        let begin: lsp_types::WorkDoneProgressBegin = serde_json::from_value(begin.value)?;
        assert_eq!(begin.title, expected_title);

        loop {
            let notification = self.await_notification::<lsp_types::ProgressNotification>();
            assert_eq!(notification.token, progress.token);
            if notification.value["kind"] == "report" {
                let _: lsp_types::WorkDoneProgressReport =
                    serde_json::from_value(notification.value)?;
            } else {
                assert_eq!(notification.value["kind"], "end");
                return Ok(serde_json::from_value(notification.value)?);
            }
        }
    }

    /// Wait for a request of the specified type from the server and return the request ID and
    /// parameters.
    ///
    /// The caller should ensure that the server is expected to send this request type. It will
    /// keep polling the server for this request up to 10 times before giving up after which it
    /// will return an error. It can also return an error if the request is not received within
    /// `recv_timeout` duration.
    ///
    /// This method will remove the request from the internal data structure, so it should only be
    /// called if the request is expected to be sent by the server.
    #[track_caller]
    pub(crate) fn try_await_request<R: Request>(
        &mut self,
        timeout: Option<Duration>,
    ) -> Result<(RequestId, R::Params), ServerMessageError> {
        for retry_count in 0..RETRY_COUNT {
            if retry_count > 0 {
                tracing::info!("Retrying to receive `{}` request", R::METHOD);
            }
            let request = self
                .requests
                .iter()
                .position(|request| R::METHOD.as_str() == request.method)
                .and_then(|index| self.requests.remove(index));
            if let Some(request) = request {
                let params = serde_json::from_value(request.params)?;
                return Ok((request.id, params));
            }

            self.receive(timeout)?;
        }
        Err(ServerMessageError::Timeout)
    }

    /// Receive a message from the server.
    ///
    /// It will wait for `timeout` duration for a message to arrive. If no message is received
    /// within that time, it will return an error.
    ///
    /// If `timeout` is `None`, it will use a default timeout of 10 second.
    fn receive(&mut self, timeout: Option<Duration>) -> Result<(), ReceiveError> {
        static DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

        let receiver = self.client_connection.as_ref().unwrap().receiver.clone();
        let message = receiver
            .recv_timeout(timeout.unwrap_or(DEFAULT_TIMEOUT))
            .map_err(|err| match err {
                RecvTimeoutError::Disconnected => ReceiveError::ServerDisconnected,
                RecvTimeoutError::Timeout => ReceiveError::Timeout,
            })?;

        self.handle_message(message);

        for message in receiver.try_iter() {
            self.handle_message(message);
        }

        Ok(())
    }

    /// Handle the incoming message from the server.
    ///
    /// This method will store the message as follows:
    /// - Requests are stored in `self.requests`
    /// - Responses are stored in `self.responses` with the request ID as the key
    /// - Notifications are stored in `self.notifications`
    fn handle_message(&mut self, message: Message) {
        match message {
            Message::Request(request) => {
                tracing::debug!("Received server request `{}`", &request.method);
                self.requests.push_back(request);
            }
            Message::Response(response) => {
                tracing::debug!("Received server response for request {}", &response.id);
                self.responses
                    .entry(response.id.clone())
                    .or_default()
                    .push(response);
            }
            Message::Notification(notification) => {
                tracing::debug!("Received notification `{}`", &notification.method);
                self.notifications.push_back(notification);
            }
        }
    }

    #[track_caller]
    fn panic_on_server_disconnect(&mut self) -> ! {
        if let Some(handle) = &self.server_thread {
            if handle.is_finished() {
                let handle = self.server_thread.take().unwrap();
                if let Err(panic) = handle.join() {
                    std::panic::resume_unwind(panic);
                }
                panic!("Server exited unexpectedly");
            }
        }

        panic!("Server dropped client receiver while still running");
    }

    pub(crate) fn cancel(&mut self, request_id: &RequestId) {
        let id_string = request_id.to_string();
        self.send_notification::<lsp_types::CancelNotification>(lsp_types::CancelParams {
            id: match id_string.parse() {
                Ok(id) => lsp_types::Id::Int(id),
                Err(_) => lsp_types::Id::String(id_string),
            },
        });
    }

    /// Handle workspace configuration requests from the server.
    ///
    /// Use the [`await_request`] method to wait for the server to send this request.
    ///
    /// [`await_request`]: TestServer::await_request
    #[track_caller]
    fn handle_workspace_configuration_request(
        &mut self,
        request_id: RequestId,
        params: &ConfigurationParams,
    ) {
        let mut results = Vec::new();

        for item in &params.items {
            let Some(scope_uri) = &item.scope_uri else {
                unimplemented!("Handling global configuration requests is not implemented yet");
            };
            let config_value = if let Some(options) = self.workspace_configurations.get(scope_uri) {
                // Return the configuration for the specific workspace
                //
                // As per the spec:
                //
                // > If the client can't provide a configuration setting for a given scope
                // > then null needs to be present in the returned array.
                match item.section.as_deref() {
                    Some("ty") => match serde_json::to_value(options) {
                        Ok(value) => value,
                        Err(err) => {
                            panic!("Failed to deserialize workspace configuration options: {err}")
                        }
                    },
                    Some(section) => {
                        tracing::debug!("Unrecognized section `{section}` for {scope_uri}");
                        serde_json::Value::Null
                    }
                    None => {
                        tracing::debug!(
                            "No section specified for workspace configuration of {scope_uri}",
                        );
                        serde_json::Value::Null
                    }
                }
            } else {
                tracing::debug!("No workspace configuration provided for {scope_uri}");
                serde_json::Value::Null
            };
            results.push(config_value);
        }

        let response = Response::new_ok(request_id, results);
        self.send(Message::Response(response));
    }

    /// Replaces the options that the client returns for the workspace folder at `path`
    /// when the server sends a `workspace/configuration` request.
    pub(crate) fn set_workspace_configuration(
        &mut self,
        path: &SystemPath,
        options: ClientOptions,
    ) -> Result<()> {
        let path = self.test_context.root().join(path);
        let uri = Uri::from_file_path(path.as_std_path())
            .map_err(|()| anyhow!("Failed to convert workspace path to URI: {path}"))?;
        self.workspace_configurations.insert(uri, options);
        Ok(())
    }

    /// Sends a `workspace/didChangeConfiguration` notification without any settings, the same
    /// as VS Code, and handles the `workspace/configuration` request that the server sends
    /// in response.
    #[track_caller]
    pub(crate) fn did_change_configuration(&mut self) {
        self.send_notification::<DidChangeConfigurationNotification>(
            DidChangeConfigurationParams {
                settings: Value::Null,
            },
        );
        let (request_id, params) = self.await_request::<ConfigurationRequest>();
        self.handle_workspace_configuration_request(request_id, &params);
    }

    /// Get the initialization result
    pub(crate) fn initialization_result(&self) -> Option<&InitializeResult> {
        self.initialize_response.as_ref()
    }

    pub(crate) fn file_uri(&self, path: impl AsRef<SystemPath>) -> Uri {
        Uri::from_file_path(self.file_path(path).as_std_path()).expect("Path must be a valid URI")
    }

    pub(crate) fn file_path(&self, path: impl AsRef<SystemPath>) -> SystemPathBuf {
        self.test_context.root().join(path)
    }

    pub(crate) fn write_file(
        &self,
        path: impl AsRef<SystemPath>,
        content: impl AsRef<str>,
    ) -> Result<()> {
        let file_path = self.file_path(path);
        // Ensure parent directories exists
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent.as_std_path())?;
        }
        fs::write(file_path.as_std_path(), content.as_ref())?;
        Ok(())
    }

    /// Send a `textDocument/didOpen` notification
    pub(crate) fn open_text_document(
        &mut self,
        path: impl AsRef<SystemPath>,
        content: impl AsRef<str>,
        version: i32,
    ) {
        self.open_text_document_with_uri(self.file_uri(path), content, version);
    }

    /// Send a `textDocument/didOpen` notification for an unsaved virtual document.
    pub(crate) fn open_virtual_text_document(
        &mut self,
        path: impl AsRef<SystemVirtualPath>,
        content: impl AsRef<str>,
        version: i32,
    ) -> Result<()> {
        let uri = Uri::parse(path.as_ref().as_str())?;
        self.open_text_document_with_uri(uri, content, version);
        Ok(())
    }

    fn open_text_document_with_uri(&mut self, uri: Uri, content: impl AsRef<str>, version: i32) {
        let params = DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri,
                language_id: LanguageKind::Python,
                version,
                text: content.as_ref().to_string(),
            },
        };
        self.send_notification::<DidOpenTextDocumentNotification>(params);
    }

    /// Send a `textDocument/didChange` notification with the given content changes
    pub(crate) fn change_text_document(
        &mut self,
        path: impl AsRef<SystemPath>,
        changes: Vec<TextDocumentContentChangeEvent>,
        version: i32,
    ) {
        let params = DidChangeTextDocumentParams {
            text_document: VersionedTextDocumentIdentifier {
                text_document_identifier: TextDocumentIdentifier {
                    uri: self.file_uri(path),
                },
                version,
            },
            content_changes: changes,
        };
        self.send_notification::<DidChangeTextDocumentNotification>(params);
    }

    /// Send a `textDocument/didSave` notification
    pub(crate) fn save_text_document(&mut self, path: impl AsRef<SystemPath>) {
        let params = DidSaveTextDocumentParams {
            text_document: TextDocumentIdentifier {
                uri: self.file_uri(path),
            },
            text: None,
        };
        self.send_notification::<DidSaveTextDocumentNotification>(params);
    }

    /// Send a `textDocument/didClose` notification
    pub(crate) fn close_text_document(&mut self, path: impl AsRef<SystemPath>) {
        let params = DidCloseTextDocumentParams {
            text_document: TextDocumentIdentifier {
                uri: self.file_uri(path),
            },
        };
        self.send_notification::<DidCloseTextDocumentNotification>(params);
    }

    /// Send a `workspace/didChangeWatchedFiles` notification with the given file events
    pub(crate) fn did_change_watched_files(&mut self, events: Vec<FileEvent>) {
        let params = DidChangeWatchedFilesParams { changes: events };
        self.send_notification::<DidChangeWatchedFilesNotification>(params);
    }

    /// Sends a `workspace/didChangeWatchedFiles` notification for one path.
    pub(crate) fn did_change_watched_file(
        &mut self,
        path: impl AsRef<SystemPath>,
        kind: FileChangeType,
    ) {
        self.did_change_watched_files(vec![FileEvent {
            uri: self.file_uri(path),
            kind,
        }]);
    }

    /// Send a `workspace/didChangeWorkspaceFolders` notification with the given added/removed
    /// workspace folders. The paths provided should be paths to the root of the workspace folder.
    pub(crate) fn change_workspace_folders<P: AsRef<SystemPath>>(
        &mut self,
        added: impl IntoIterator<Item = P>,
        removed: impl IntoIterator<Item = P>,
    ) {
        let path_to_workspace_folder = |path: &SystemPath| -> WorkspaceFolder {
            let uri = self.file_uri(path);
            WorkspaceFolder {
                uri,
                name: path.file_name().unwrap_or("").to_string(),
            }
        };
        let params = DidChangeWorkspaceFoldersParams {
            event: WorkspaceFoldersChangeEvent {
                added: added
                    .into_iter()
                    .map(|path| path_to_workspace_folder(path.as_ref()))
                    .collect(),
                removed: removed
                    .into_iter()
                    .map(|path| path_to_workspace_folder(path.as_ref()))
                    .collect(),
            },
        };
        self.send_notification::<DidChangeWorkspaceFoldersNotification>(params);
    }

    pub(crate) fn rename(
        &mut self,
        document: &Uri,
        position: lsp_types::Position,
        new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, ()> {
        if self
            .send_request_await::<PrepareRenameRequest>(lsp_types::PrepareRenameParams {
                text_document_position_params: TextDocumentPositionParams {
                    text_document: TextDocumentIdentifier {
                        uri: document.clone(),
                    },
                    position,
                },
                work_done_progress_params: WorkDoneProgressParams::default(),
            })
            .is_none()
        {
            return Err(());
        }

        Ok(
            self.send_request_await::<lsp_types::RenameRequest>(lsp_types::RenameParams {
                text_document_position_params: TextDocumentPositionParams {
                    text_document: TextDocumentIdentifier {
                        uri: document.clone(),
                    },
                    position,
                },
                new_name: new_name.to_string(),
                work_done_progress_params: WorkDoneProgressParams::default(),
            }),
        )
    }

    pub(crate) fn will_rename_files(&mut self, files: Vec<FileRename>) -> Option<WorkspaceEdit> {
        self.send_request_await::<WillRenameFilesRequest>(lsp_types::RenameFilesParams { files })
    }

    /// Send a `textDocument/diagnostic` request for the document at the given path.
    pub(crate) fn document_diagnostic_request(
        &mut self,
        path: impl AsRef<SystemPath>,
        previous_result_id: Option<String>,
    ) -> DocumentDiagnosticReport {
        let params = DocumentDiagnosticParams {
            text_document: TextDocumentIdentifier {
                uri: self.file_uri(path),
            },
            identifier: Some("ty".to_string()),
            previous_result_id,
            work_done_progress_params: WorkDoneProgressParams::default(),
            partial_result_params: PartialResultParams::default(),
        };
        let id = self.send_request::<DocumentDiagnosticRequest>(params);
        self.await_response::<DocumentDiagnosticRequest>(&id)
    }

    /// Send a `workspace/diagnostic` request with optional previous result IDs.
    pub(crate) fn workspace_diagnostic_request(
        &mut self,
        work_done_token: Option<lsp_types::ProgressToken>,
        previous_result_ids: Option<Vec<PreviousResultId>>,
    ) -> WorkspaceDiagnosticReport {
        let params = WorkspaceDiagnosticParams {
            identifier: Some("ty".to_string()),
            previous_result_ids: previous_result_ids.unwrap_or_default(),
            work_done_progress_params: WorkDoneProgressParams { work_done_token },
            partial_result_params: PartialResultParams::default(),
        };

        let id = self.send_request::<WorkspaceDiagnosticRequest>(params);
        self.await_response::<WorkspaceDiagnosticRequest>(&id)
    }

    /// Send a `textDocument/definition` request for the document at the given path and position.
    pub(crate) fn goto_definition_request(
        &mut self,
        path: impl AsRef<SystemPath>,
        position: Position,
    ) -> Option<DefinitionResponse> {
        let params = DefinitionParams {
            text_document_position_params: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier {
                    uri: self.file_uri(path),
                },
                position,
            },
            work_done_progress_params: WorkDoneProgressParams::default(),
            partial_result_params: PartialResultParams::default(),
        };
        let id = self.send_request::<DefinitionRequest>(params);
        self.await_response::<DefinitionRequest>(&id)
    }

    /// Send a `textDocument/hover` request for the document at the given path and position.
    pub(crate) fn hover_request(
        &mut self,
        path: impl AsRef<SystemPath>,
        position: Position,
    ) -> Option<Hover> {
        let params = HoverParams {
            text_document_position_params: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier {
                    uri: self.file_uri(path),
                },
                position,
            },
            work_done_progress_params: WorkDoneProgressParams::default(),
        };
        let id = self.send_request::<HoverRequest>(params);
        self.await_response::<HoverRequest>(&id)
    }

    /// Sends a `textDocument/inlayHint` request for the document at the given path and range.
    pub(crate) fn inlay_hints_request(
        &mut self,
        path: impl AsRef<SystemPath>,
        range: Range,
    ) -> Option<Vec<InlayHint>> {
        let params = InlayHintParams {
            text_document: TextDocumentIdentifier {
                uri: self.file_uri(path),
            },
            range,
            work_done_progress_params: WorkDoneProgressParams::default(),
        };
        let id = self.send_request::<InlayHintRequest>(params);
        self.await_response::<InlayHintRequest>(&id)
    }

    /// Sends a `textDocument/completion` request for the document at the given URI and position.
    pub(crate) fn completion_request(
        &mut self,
        uri: &Uri,
        position: Position,
    ) -> Vec<CompletionItem> {
        let completions_id = self.send_request::<CompletionRequest>(CompletionParams {
            text_document_position_params: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier { uri: uri.clone() },
                position,
            },
            work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
            partial_result_params: lsp_types::PartialResultParams::default(),
            context: Some(lsp_types::CompletionContext {
                trigger_kind: CompletionTriggerKind::TriggerForIncompleteCompletions,
                trigger_character: None,
            }),
        });
        match self.await_response::<lsp_types::CompletionRequest>(&completions_id) {
            Some(CompletionResponse::CompletionItemList(array)) => array,
            Some(CompletionResponse::CompletionList(lsp_types::CompletionList {
                items, ..
            })) => items,
            None => vec![],
        }
    }

    /// Sends a `textDocument/signatureHelp` request for the document at the given URI and position.
    pub(crate) fn signature_help_request(
        &mut self,
        uri: &Uri,
        position: Position,
    ) -> Option<SignatureHelp> {
        let signature_help_id = self.send_request::<SignatureHelpRequest>(SignatureHelpParams {
            text_document_position_params: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier { uri: uri.clone() },
                position,
            },
            work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
            context: Some(lsp_types::SignatureHelpContext {
                trigger_kind: SignatureHelpTriggerKind::Invoked,
                trigger_character: None,
                is_retrigger: false,
                active_signature_help: None,
            }),
        });
        self.await_response::<SignatureHelpRequest>(&signature_help_id)
    }

    pub(crate) fn semantic_tokens_full_request(&mut self, uri: &Uri) -> Option<SemanticTokens> {
        self.send_request_await::<lsp_types::SemanticTokensRequest>(
            lsp_types::SemanticTokensParams {
                text_document: TextDocumentIdentifier { uri: uri.clone() },
                work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
                partial_result_params: PartialResultParams::default(),
            },
        )
    }

    pub(crate) fn folding_range_request(&mut self, uri: &Uri) -> Option<Vec<FoldingRange>> {
        self.send_request_await::<lsp_types::FoldingRangeRequest>(FoldingRangeParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            work_done_progress_params: WorkDoneProgressParams::default(),
            partial_result_params: PartialResultParams::default(),
        })
    }

    pub(crate) fn document_highlights_request(
        &mut self,
        uri: &Uri,
        position: Position,
    ) -> Option<Vec<lsp_types::DocumentHighlight>> {
        self.send_request_await::<lsp_types::DocumentHighlightRequest>(
            lsp_types::DocumentHighlightParams {
                text_document_position_params: lsp_types::TextDocumentPositionParams {
                    text_document: TextDocumentIdentifier { uri: uri.clone() },
                    position,
                },
                work_done_progress_params: WorkDoneProgressParams::default(),
                partial_result_params: PartialResultParams::default(),
            },
        )
    }

    pub(crate) fn document_symbols_request(
        &mut self,
        uri: &Uri,
    ) -> Option<lsp_types::DocumentSymbolResponse> {
        self.send_request_await::<lsp_types::DocumentSymbolRequest>(
            lsp_types::DocumentSymbolParams {
                text_document: TextDocumentIdentifier { uri: uri.clone() },
                work_done_progress_params: WorkDoneProgressParams::default(),
                partial_result_params: PartialResultParams::default(),
            },
        )
    }

    /// Adds a workspace folder configuration to this wrapper's state.
    ///
    /// This is meant to roughly model VS Code's "Add Folder to Workspace"
    /// functionality.
    ///
    /// This doesn't actually correspond to any communication with an LSP
    /// server. To do that, you'll want `change_workspace_folders`.
    ///
    /// # Errors
    ///
    /// This can return an error when there is a problem converting the
    /// given workspace folder root path to a URI.
    pub(crate) fn add_workspace_folder(
        &mut self,
        path: &SystemPath,
        options: Option<ClientOptions>,
    ) -> Result<()> {
        let path = self.test_context.root().join(path);
        let uri = Uri::from_file_path(path.as_std_path())
            .map_err(|()| anyhow!("Failed to convert workspace path to URI: {path}"))?;
        self.workspace_configurations
            .insert(uri, options.unwrap_or_default());
        Ok(())
    }
}

impl fmt::Debug for TestServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TestServer")
            .field("temp_dir", &self.test_context.root())
            .field("request_counter", &self.request_counter)
            .field("responses", &self.responses)
            .field("notifications", &self.notifications)
            .field("server_requests", &self.requests)
            .field("initialize_response", &self.initialize_response)
            .field("workspace_configurations", &self.workspace_configurations)
            .finish_non_exhaustive()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        // If initialization panicked, there is no running session to shut down. Trying to send
        // another request could panic again while the test is already unwinding.
        if self.initialize_response.is_none() {
            return;
        }

        self.drain_messages();

        // Follow the LSP protocol to shutdown the server gracefully.
        //
        // The `server_thread` could be `None` if the server exited unexpectedly or panicked or if
        // it dropped the client connection.
        let shutdown_error = if self.server_thread.is_some() && !self.shutdown_requested {
            let shutdown_id = self.send_request::<ShutdownRequest>(());
            match self.try_await_response::<ShutdownRequest>(&shutdown_id, None) {
                Ok(()) => {
                    self.send_notification::<ExitNotification>(());

                    None
                }
                Err(err) => Some(format!("Failed to get shutdown response: {err:?}")),
            }
        } else {
            None
        };

        // Drop the client connection before joining the server thread to avoid any hangs
        // in case the server didn't respond to the shutdown request.
        if let Some(client_connection) = self.client_connection.take() {
            if !std::thread::panicking() {
                // Wait for the client sender to drop (confirmation that it processed the exit notification).

                match client_connection
                    .receiver
                    .recv_timeout(Duration::from_secs(20))
                {
                    Err(RecvTimeoutError::Disconnected) => {
                        // Good, the server terminated
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        tracing::warn!(
                            "The server didn't exit within 20ms after receiving the EXIT notification"
                        );
                    }
                    Ok(message) => {
                        self.handle_message(message);
                    }
                }
            }
        }

        if std::thread::panicking() {
            // If the test server panicked, avoid further assertions.
            return;
        }

        if let Some(server_thread) = self.server_thread.take() {
            if let Err(err) = server_thread.join() {
                panic!("Panic in the server thread: {err:?}");
            }
        }

        if let Some(error) = shutdown_error {
            panic!("Test server did not shut down gracefully: {error}");
        }

        self.assert_no_pending_messages();
    }
}

/// Builder for creating test servers with specific configurations
pub(crate) struct TestServerBuilder {
    test_context: TestContext,
    workspaces: Vec<(WorkspaceFolder, Option<ClientOptions>)>,
    initialization_options: Option<Value>,
    client_capabilities: ClientCapabilities,
    env_vars: Vec<(String, Option<String>)>,
}

impl TestServerBuilder {
    /// Create a new builder
    pub(crate) fn new() -> Result<Self> {
        // Default client capabilities for the test server:
        //
        // These are common capabilities that all clients support:
        // - Supports publishing diagnostics
        //
        // These are enabled by default for convenience but can be disabled using the builder
        // methods:
        // - Supports pulling workspace configuration
        // - Support for pull diagnostics
        let client_capabilities = ClientCapabilities {
            text_document: Some(TextDocumentClientCapabilities {
                publish_diagnostics: Some(PublishDiagnosticsClientCapabilities::default()),
                diagnostic: Some(DiagnosticClientCapabilities::default()),
                ..TextDocumentClientCapabilities::default()
            }),
            workspace: Some(WorkspaceClientCapabilities {
                configuration: Some(true),
                ..Default::default()
            }),
            ..Default::default()
        };

        Ok(Self {
            workspaces: Vec::new(),
            test_context: TestContext::new()?,
            initialization_options: None,
            client_capabilities,
            env_vars: Vec::new(),
        })
    }

    /// Set the initial client options for the test server.
    pub(crate) fn with_initialization_options(self, options: &ClientOptions) -> Self {
        self.with_raw_initialization_options(json!(options))
    }

    /// Set raw initialization JSON for malformed or startup-only settings.
    pub(crate) fn with_raw_initialization_options(mut self, options: Value) -> Self {
        self.initialization_options = Some(options);
        self
    }

    /// Use the uv executable on the test process's PATH.
    #[cfg(feature = "test-uv")]
    pub(crate) fn with_real_uv(mut self) -> Result<Self> {
        let uv = OsSystem::default().which("uv")?;
        self.env_vars
            .extend(uv_test_env_vars().map(|(name, value)| (name.to_owned(), Some(value))));
        Ok(self.with_env_var("UV", uv.as_str()))
    }

    /// Select uv as the script project manager in the editor configuration.
    pub(crate) fn with_uv_script_manager(mut self) -> Self {
        let options = self.initialization_options.get_or_insert_with(|| json!({}));
        options["configuration"]["project-manager"]["script"] = json!("uv");
        self
    }

    /// Set the legacy `experimental.useUv` editor option.
    pub(crate) fn with_use_uv(mut self, use_uv: UseUv) -> Self {
        self.initialization_options.get_or_insert_with(|| json!({}))["experimental"]["useUv"] =
            json!(use_uv);
        self
    }

    /// Set an environment variable for the test server's system.
    pub(crate) fn with_env_var(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.env_vars.push((name.into(), Some(value.into())));
        self
    }

    /// Add a workspace to the test server with the given root path and options.
    /// An existing file can also be used to model clients that send file-valued workspace roots.
    ///
    /// This option will be used to respond to the `workspace/configuration` request that the
    /// server will send to the client.
    ///
    /// If `options` is `None`, the test server will respond with `null` for this workspace
    /// when the server sends a `workspace/configuration` request.
    pub(crate) fn with_workspace(
        mut self,
        workspace_root: &SystemPath,
        options: Option<ClientOptions>,
    ) -> Result<Self> {
        let workspace_path = self.test_context.root().join(workspace_root);
        if !workspace_path.as_std_path().is_file() {
            fs::create_dir_all(workspace_path.as_std_path())?;
        }

        self.workspaces.push((
            WorkspaceFolder {
                uri: Uri::from_file_path(workspace_path.as_std_path()).map_err(|()| {
                    anyhow!("Failed to convert workspace path to URI: {workspace_path}")
                })?,
                name: workspace_root.file_name().unwrap_or("test").to_string(),
            },
            options,
        ));

        Ok(self)
    }

    /// Enable or disable pull diagnostics capability
    pub(crate) fn enable_pull_diagnostics(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .diagnostic = if enabled {
            Some(DiagnosticClientCapabilities::default())
        } else {
            None
        };
        self
    }

    /// Enable or disable hierarchical document symbol responses.
    pub(crate) fn enable_hierarchical_document_symbols(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .document_symbol
            .get_or_insert_default()
            .hierarchical_document_symbol_support = Some(enabled);
        self
    }

    /// Enable server-requested refreshes for pull diagnostics.
    pub(crate) fn enable_workspace_diagnostic_refresh(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .workspace
            .get_or_insert_default()
            .diagnostics
            .get_or_insert_default()
            .refresh_support = Some(enabled);
        self
    }

    /// Enable server-created work-done progress.
    #[cfg(feature = "test-uv")]
    pub(crate) fn enable_work_done_progress(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .window
            .get_or_insert_default()
            .work_done_progress = Some(enabled);
        self
    }

    /// Enable or disable dynamic registration of diagnostics capability
    pub(crate) fn enable_diagnostic_dynamic_registration(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .diagnostic
            .get_or_insert_default()
            .dynamic_registration = Some(enabled);
        self
    }

    /// Enable or disable dynamic registration of the configuration change notification
    pub(crate) fn enable_did_change_configuration_dynamic_registration(
        mut self,
        enabled: bool,
    ) -> Self {
        self.client_capabilities
            .workspace
            .get_or_insert_default()
            .did_change_configuration = Some(DidChangeConfigurationClientCapabilities {
            dynamic_registration: Some(enabled),
        });
        self
    }

    /// Enable or disable workspace configuration capability
    pub(crate) fn enable_workspace_configuration(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .workspace
            .get_or_insert_default()
            .configuration = Some(enabled);
        self
    }

    /// Enable or disable inlay hints capability
    pub(crate) fn enable_inlay_hints(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .inlay_hint = if enabled {
            Some(InlayHintClientCapabilities::default())
        } else {
            None
        };
        self
    }

    /// Enable server-requested refreshes for inlay hints.
    pub(crate) fn enable_inlay_hint_refresh(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .workspace
            .get_or_insert_default()
            .inlay_hint
            .get_or_insert_default()
            .refresh_support = Some(enabled);
        self
    }

    /// Enable or disable the completion snippet capability.
    pub(crate) fn enable_completion_snippets(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .completion
            .get_or_insert_default()
            .completion_item
            .get_or_insert_default()
            .snippet_support = Some(enabled);
        self
    }

    /// Enable dynamic file watching, optionally with relative patterns.
    pub(crate) fn with_watched_file_support(mut self, relative_pattern_support: bool) -> Self {
        self.client_capabilities
            .workspace
            .get_or_insert_default()
            .did_change_watched_files = Some(DidChangeWatchedFilesClientCapabilities {
            dynamic_registration: Some(true),
            relative_pattern_support: Some(relative_pattern_support),
        });
        self
    }

    pub(crate) fn enable_diagnostic_related_information(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .publish_diagnostics
            .get_or_insert_default()
            .diagnostics_capabilities
            .related_information = Some(enabled);
        self
    }

    pub(crate) fn enable_multiline_token_support(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .semantic_tokens
            .get_or_insert_default()
            .multiline_token_support = Some(enabled);
        self
    }

    /// Set the hover content format preference for the client
    pub(crate) fn with_hover_content_format(mut self, formats: Vec<lsp_types::MarkupKind>) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .hover
            .get_or_insert_default()
            .content_format = Some(formats);
        self
    }

    /// Set the completion documentation format preference for the client
    pub(crate) fn with_completion_documentation_format(
        mut self,
        formats: Vec<lsp_types::MarkupKind>,
    ) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .completion
            .get_or_insert_default()
            .completion_item
            .get_or_insert_default()
            .documentation_format = Some(formats);
        self
    }

    /// Advertise support for ty's fully rendered diagnostic output.
    pub(crate) fn with_full_diagnostic_output(mut self) -> Self {
        let experimental = self
            .client_capabilities
            .experimental
            .get_or_insert_with(|| serde_json::json!({}));
        experimental
            .as_object_mut()
            .expect("experimental capabilities must be a JSON object")
            .insert("fullDiagnosticOutput".to_string(), serde_json::json!(true));
        self
    }

    /// Advertise support for the `ty.triggerParameterHints` completion command.
    pub(crate) fn with_trigger_parameter_hints_command(mut self) -> Self {
        let experimental = self
            .client_capabilities
            .experimental
            .get_or_insert_with(|| serde_json::json!({}));
        experimental
            .as_object_mut()
            .expect("experimental capabilities must be a JSON object")
            .insert(
                "commands".to_string(),
                serde_json::json!({ "commands": ["ty.triggerParameterHints"] }),
            );
        self
    }

    /// Enable or disable location link support for goto implementations
    pub(crate) fn enable_implementations_link_support(mut self, enabled: bool) -> Self {
        self.client_capabilities
            .text_document
            .get_or_insert_default()
            .implementation
            .get_or_insert_default()
            .link_support = Some(enabled);
        self
    }

    /// Set custom client capabilities (overrides any previously set capabilities)
    #[expect(dead_code)]
    pub(crate) fn with_client_capabilities(mut self, capabilities: ClientCapabilities) -> Self {
        self.client_capabilities = capabilities;
        self
    }

    pub(crate) fn file_path(&self, path: impl AsRef<SystemPath>) -> SystemPathBuf {
        self.test_context.root().join(path)
    }

    pub(crate) fn file_uri(&self, path: impl AsRef<SystemPath>) -> Uri {
        Uri::from_file_path(self.file_path(path).as_std_path()).expect("Path must be a valid URI")
    }

    /// Write a file to the test directory
    pub(crate) fn with_file(
        self,
        path: impl AsRef<SystemPath>,
        content: impl AsRef<str>,
    ) -> Result<Self> {
        let file_path = self.file_path(path);
        // Ensure parent directories exists
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent.as_std_path())?;
        }
        fs::write(file_path.as_std_path(), content.as_ref())?;
        Ok(self)
    }

    /// Write multiple files to the test directory
    pub(crate) fn with_files<P, C, I>(mut self, files: I) -> Result<Self>
    where
        I: IntoIterator<Item = (P, C)>,
        P: AsRef<SystemPath>,
        C: AsRef<str>,
    {
        for (path, content) in files {
            self = self.with_file(path, content)?;
        }
        Ok(self)
    }

    /// Build the test server
    pub(crate) fn build(self) -> TestServer {
        TestServer::new(
            self.workspaces,
            self.test_context,
            self.client_capabilities,
            self.initialization_options,
            self.env_vars,
        )
    }
}

/// A context specific to a server test.
///
/// This creates a temporary directory that is used as the current working directory for the server
/// in which the test files are stored. This also holds the insta settings scope that filters out
/// the temporary directory path from snapshots.
///
/// This is similar to the `CliTest` in `ty` crate.
struct TestContext {
    _temp_dir: TempDir,
    _settings_scope: SettingsBindDropGuard,
    project_dir: SystemPathBuf,
}

impl TestContext {
    pub(crate) fn new() -> anyhow::Result<Self> {
        let temp_dir = TempDir::new()?;

        // Canonicalize the tempdir path because macos uses symlinks for tempdirs
        // and that doesn't play well with our snapshot filtering.
        // Simplify with dunce because otherwise we get UNC paths on Windows.
        let project_dir = SystemPathBuf::from_path_buf(
            dunce::simplified(
                &temp_dir
                    .path()
                    .canonicalize()
                    .context("Failed to canonicalize project path")?,
            )
            .to_path_buf(),
        )
        .map_err(|path| {
            anyhow!(
                "Failed to create test directory: `{}` contains non-Unicode characters",
                path.display()
            )
        })?;

        let mut settings = insta::Settings::clone_current();
        let project_dir_uri = Uri::from_file_path(project_dir.as_std_path())
            .map_err(|()| anyhow!("Failed to convert root directory to uri"))?;
        settings.add_filter(&tempdir_filter(project_dir.as_str()), "<temp_dir>/");
        settings.add_filter(&tempdir_filter(project_dir_uri.path()), "<temp_dir>/");
        // Absolute globs use forward slashes on every platform.
        settings.add_filter(
            &tempdir_filter(project_dir.as_str().replace('\\', "/")),
            "<temp_dir>/",
        );
        settings.add_filter(r#"\\\\"#, "/");
        settings.add_filter(
            r#"The system cannot find the file specified."#,
            "No such file or directory",
        );
        settings.add_filter(r"file://.*/stdlib/", "file://<typeshed>/stdlib/");

        let settings_scope = settings.bind_to_scope();

        Ok(Self {
            project_dir,
            _temp_dir: temp_dir,
            _settings_scope: settings_scope,
        })
    }

    pub(crate) fn root(&self) -> &SystemPath {
        &self.project_dir
    }
}

fn tempdir_filter(path: impl AsRef<str>) -> String {
    format!(r"{}\\?/?", regex::escape(path.as_ref()))
}
