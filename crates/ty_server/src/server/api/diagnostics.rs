use std::collections::HashMap;
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use indexmap::IndexSet;
use lsp_types::{Code, PublishDiagnosticsNotification};
use lsp_types::{
    CodeDescription, Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, DiagnosticTag,
    Message, PublishDiagnosticsParams, Uri,
};
use ruff_diagnostics::Applicability;
use ruff_text_size::Ranged;
use rustc_hash::{FxHashMap, FxHashSet};
use ty_ide::{Hint, hints};

use ruff_db::diagnostic::{
    Annotation, DisplayDiagnosticConfig, HyperlinkMode, Severity, SubDiagnostic,
};
use ruff_db::files::{File, FileRange};
use ruff_db::source::source_text;
use ruff_db::system::SystemPathBuf;
use serde::{Deserialize, Serialize};
use ty_project::{Db as _, ProjectDatabase};

use super::{TaskResult, background_document_task};
use crate::capabilities::ResolvedClientCapabilities;
use crate::document::{FileRangeExt, ToRangeExt};
use crate::server::Action;
use crate::server::schedule::Task;
use crate::session::client::Client;
use crate::session::{DocumentRequestTarget, GlobalSettings, OpenDocumentHandle};
use crate::system::{AnySystemPath, file_to_uri};
use crate::{DIAGNOSTIC_NAME, Db};
use crate::{PositionEncoding, Session};

#[derive(Debug)]
pub(super) struct Diagnostics {
    items: Vec<ruff_db::diagnostic::Diagnostic>,
    unnecessary_hints: Vec<Hint>,
    encoding: PositionEncoding,
    file_or_notebook: File,
}

impl Diagnostics {
    /// Computes the result ID for the filtered `diagnostics`.
    ///
    /// The result ID is `None` if there are no diagnostics or hints.
    pub(super) fn result_id_from_hash<'a>(
        db: &dyn Db,
        diagnostics: impl Iterator<Item = &'a ruff_db::diagnostic::Diagnostic> + Clone,
        unnecessary_hints: &[Hint],
        client_capabilities: ResolvedClientCapabilities,
    ) -> Option<String> {
        let diagnostic_count = diagnostics.clone().count();
        if diagnostic_count == 0 && unnecessary_hints.is_empty() {
            return None;
        }

        // Generate the base result ID from filtered diagnostic content.
        let mut hasher = DefaultHasher::new();

        diagnostic_count.hash(&mut hasher);
        for diagnostic in diagnostics.clone() {
            diagnostic.hash(&mut hasher);
        }
        unnecessary_hints.hash(&mut hasher);

        if client_capabilities.supports_full_diagnostic_output() {
            // The rendered output includes source snippets that aren't part of the raw diagnostic.
            // Hash each referenced file's source once so that source-only changes invalidate the
            // result without eagerly rendering every diagnostic.
            // TODO: Hash only the source snippets used by the rendered output. Hashing the entire
            // file is deliberately conservative: an edit outside the rendered context can cause a
            // full report, but an edit inside it can never leave stale rendered output on the client.
            let mut hashed_files = FxHashSet::default();

            for diagnostic in diagnostics {
                let annotations = diagnostic
                    .sub_diagnostics()
                    .iter()
                    .flat_map(SubDiagnostic::annotations)
                    .chain(diagnostic.annotations());

                for annotation in annotations {
                    let file = annotation.get_span().expect_ty_file();
                    if hashed_files.insert(file) {
                        source_text(db, file).as_str().hash(&mut hasher);
                    }
                }
            }
        }

        Some(format!("{:016x}", hasher.finish()))
    }

    /// Computes the result ID for the diagnostics.
    ///
    /// The result ID is `None` if there are no diagnostics or hints.
    pub(super) fn result_id(
        &self,
        db: &dyn Db,
        client_capabilities: ResolvedClientCapabilities,
    ) -> Option<String> {
        Self::result_id_from_hash(
            db,
            self.items.iter(),
            &self.unnecessary_hints,
            client_capabilities,
        )
    }

    pub(super) fn to_lsp_diagnostics(
        &self,
        db: &ProjectDatabase,
        client_capabilities: ResolvedClientCapabilities,
    ) -> LspDiagnostics {
        if let Some(notebook_document) = db.notebook_document(self.file_or_notebook) {
            let mut cell_diagnostics: FxHashMap<Uri, Vec<Diagnostic>> = FxHashMap::default();

            // Populates all relevant URIs with an empty diagnostic list. This ensures that documents
            // without diagnostics still get updated.
            for cell_uri in notebook_document.cell_uris() {
                cell_diagnostics.entry(cell_uri.clone()).or_default();
            }

            for diagnostic in &self.items {
                let (uri, lsp_diagnostic) =
                    to_lsp_diagnostic(db, diagnostic, self.encoding, client_capabilities);

                let Some(uri) = uri else {
                    tracing::warn!("Unable to find notebook cell");
                    continue;
                };

                cell_diagnostics
                    .entry(uri)
                    .or_default()
                    .push(lsp_diagnostic);
            }

            for hint in &self.unnecessary_hints {
                let Some((uri, lsp_diagnostic)) = unnecessary_hint_to_lsp_diagnostic(
                    db,
                    self.file_or_notebook,
                    self.encoding,
                    hint,
                ) else {
                    continue;
                };

                let Some(uri) = uri else {
                    tracing::warn!("Unable to find notebook cell");
                    continue;
                };

                cell_diagnostics
                    .entry(uri)
                    .or_default()
                    .push(lsp_diagnostic);
            }

            LspDiagnostics::NotebookDocument(cell_diagnostics)
        } else {
            let mut diagnostics = self
                .items
                .iter()
                .map(|diagnostic| {
                    to_lsp_diagnostic(db, diagnostic, self.encoding, client_capabilities).1
                })
                .collect::<Vec<_>>();
            diagnostics.extend(unnecessary_hints_to_lsp_diagnostics(
                db,
                self.file_or_notebook,
                self.encoding,
                &self.unnecessary_hints,
            ));
            LspDiagnostics::TextDocument(diagnostics)
        }
    }
}

/// Represents the diagnostics for a text document or a notebook document.
#[derive(Debug)]
pub(super) enum LspDiagnostics {
    TextDocument(Vec<Diagnostic>),

    /// A map of cell URIs to the diagnostics for that cell.
    NotebookDocument(FxHashMap<Uri, Vec<Diagnostic>>),
}

impl LspDiagnostics {
    /// Returns the diagnostics for the text document or notebook cell at `uri`.
    pub(super) fn into_document_diagnostics(self, uri: &Uri) -> Vec<Diagnostic> {
        match self {
            LspDiagnostics::TextDocument(diagnostics) => diagnostics,
            LspDiagnostics::NotebookDocument(mut diagnostics) => {
                diagnostics.remove(uri).unwrap_or_default()
            }
        }
    }
}

/// Open documents awaiting push diagnostics, including the one currently being checked.
///
/// Keep only URIs until dispatch. An edit cancels database snapshots, so queueing
/// a snapshot for each document would make the edit wait for every queued job.
#[derive(Default)]
pub(crate) struct PendingDiagnostics {
    documents: IndexSet<Uri>,
    /// Set from the moment we enqueue a check until its result is handled.
    scheduled: bool,
}

impl PendingDiagnostics {
    /// Suppresses any queued or in-flight report for this URI.
    pub(crate) fn remove(&mut self, uri: &Uri) -> bool {
        self.documents.shift_remove(uri)
    }

    /// Discards pending reports. A running worker will still return its completion.
    pub(crate) fn clear(&mut self) {
        self.documents.clear();
    }

    /// Finishes pending reports when leaving open-files mode. A workspace
    /// report can outlive its document, so publish it before the next close.
    pub(crate) fn flush(session: &mut Session, client: &Client) {
        for uri in std::mem::take(&mut session.pending_diagnostics.documents) {
            if let Ok(document) = session.open_document_handle(&uri) {
                publish_diagnostics(&document, session, client);
            }
        }
    }

    fn schedule(session: &mut Session) {
        let pending = &mut session.pending_diagnostics;
        if !pending.scheduled && !pending.documents.is_empty() {
            pending.scheduled = true;
            session.pending_tasks.push(Self::next_task);
        }
    }

    fn next_task(session: &mut Session) -> Option<Task> {
        // Prefer the file the user just edited. A cancelled check for a large
        // unrelated file can otherwise delay diagnostics on every keystroke.
        let (uri, snapshot) = loop {
            let Some(uri) = session.pending_diagnostics.documents.last().cloned() else {
                session.pending_diagnostics.scheduled = false;
                return None;
            };
            if let Ok(snapshot) = session.snapshot_document(&uri)
                && matches!(
                    snapshot.document(),
                    DocumentRequestTarget::Open(OpenDocumentHandle::Text { .. })
                )
            {
                break (uri, snapshot);
            }
            session.pending_diagnostics.remove(&uri);
        };
        let revision = session.revision();
        Some(background_document_task(
            snapshot,
            |db, snapshot| {
                let file = snapshot.document().to_notebook_or_file(db)?;
                Some(
                    compute_diagnostics(db, file, snapshot.encoding(), snapshot.global_settings())
                        .to_lsp_diagnostics(db, snapshot.resolved_client_capabilities()),
                )
            },
            move |result| {
                Action::PublishDiagnostics(Box::new(PushDiagnostics {
                    uri,
                    revision,
                    result,
                }))
            },
        ))
    }
}

/// A completed check waiting for the main loop to validate its snapshot.
#[derive(Debug)]
pub(crate) struct PushDiagnostics {
    uri: Uri,
    revision: u64,
    result: TaskResult<Option<LspDiagnostics>>,
}

impl PushDiagnostics {
    pub(in crate::server) fn publish(self, session: &mut Session, client: &Client) {
        session.pending_diagnostics.scheduled = false;
        if session.is_shutdown_requested() {
            return;
        }

        // Leave stale and cancelled checks pending so we retry on the latest
        // snapshot. A synchronous refresh or close may have removed the URI.
        if self.revision == session.revision()
            && !matches!(self.result, TaskResult::Cancelled)
            && session.pending_diagnostics.remove(&self.uri)
            && let TaskResult::Completed(Some(diagnostics)) = self.result
            && let Ok(document) = session.open_document_handle(&self.uri)
        {
            send_diagnostics(&document, session, client, diagnostics);
        }
        PendingDiagnostics::schedule(session);
    }
}

/// Publishes diagnostics for all open files that need push diagnostics.
pub(crate) fn publish_all_document_diagnostics(session: &mut Session, client: &Client) {
    session.pending_diagnostics.clear();
    for document in session.file_document_handles() {
        publish_diagnostics(&document, session, client);
    }
}

/// Returns the file to check when the client needs push diagnostics for this document.
fn push_target<'a>(
    document: &OpenDocumentHandle,
    session: &'a Session,
) -> Option<(&'a ProjectDatabase, File)> {
    // VS Code doesn't support pull diagnostics for notebook cells.
    if session.global_settings().diagnostic_mode().is_off()
        || (!document.is_cell_or_notebook()
            && session.client_capabilities().supports_pull_diagnostics())
    {
        return None;
    }
    let db = session.project_db(document.notebook_or_file_path());
    let file = document.notebook_or_file(db)?;
    Some((db, file))
}

/// Schedules push diagnostics after opening or editing a text document.
pub(super) fn schedule_diagnostics(
    document: &OpenDocumentHandle,
    session: &mut Session,
    client: &Client,
) {
    session.pending_diagnostics.remove(document.uri());
    let Some((db, file)) = push_target(document, session) else {
        return;
    };
    // Workspace diagnostics can outlive an open document. Notebook cells need
    // a coordinated report, and a script awaiting its environment must clear
    // its diagnostics before the main loop processes the sync result.
    if session
        .global_settings()
        .diagnostic_mode()
        .is_open_files_only()
        && !document.is_cell_or_notebook()
        && ty_project::should_check_semantics(db, file)
    {
        session
            .pending_diagnostics
            .documents
            .insert(document.uri().clone());
        PendingDiagnostics::schedule(session);
    } else {
        compute_and_publish(db, file, document, session, client);
    }
}

/// Publishes push diagnostics synchronously for notebooks and explicit refreshes.
pub(crate) fn publish_diagnostics(
    document: &OpenDocumentHandle,
    session: &Session,
    client: &Client,
) {
    if let Some((db, file)) = push_target(document, session) {
        compute_and_publish(db, file, document, session, client);
    }
}

fn compute_and_publish(
    db: &ProjectDatabase,
    file: File,
    document: &OpenDocumentHandle,
    session: &Session,
    client: &Client,
) {
    let diagnostics = compute_diagnostics(
        db,
        file,
        session.position_encoding(),
        session.global_settings(),
    );

    send_diagnostics(
        document,
        session,
        client,
        diagnostics.to_lsp_diagnostics(db, session.client_capabilities()),
    );
}

fn send_diagnostics(
    document: &OpenDocumentHandle,
    session: &Session,
    client: &Client,
    diagnostics: LspDiagnostics,
) {
    let publish_diagnostics_notification =
        |uri: Uri, version: Option<i32>, diagnostics: Vec<Diagnostic>| {
            client.send_notification::<PublishDiagnosticsNotification>(PublishDiagnosticsParams {
                uri,
                diagnostics,
                version,
            });
        };

    match diagnostics {
        LspDiagnostics::TextDocument(diagnostics) => {
            publish_diagnostics_notification(
                document.uri().clone(),
                Some(document.version()),
                diagnostics,
            );
        }
        LspDiagnostics::NotebookDocument(cell_diagnostics) => {
            #[expect(
                clippy::iter_over_hash_type,
                reason = "diagnostic notifications for distinct cell URIs are independent"
            )]
            for (cell_uri, diagnostics) in cell_diagnostics {
                let version = session
                    .open_document_handle(&cell_uri)
                    .map(|document| document.version())
                    .ok();
                publish_diagnostics_notification(cell_uri, version, diagnostics);
            }
        }
    }
}

/// Publishes settings diagnostics for the project at the given path
/// using the [publish diagnostics notification].
///
/// [publish diagnostics notification]: https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_publishDiagnostics
pub(crate) fn publish_settings_diagnostics(
    session: &mut Session,
    client: &Client,
    path: SystemPathBuf,
) {
    // ty's language server doesn't support TOML files, so we push settings diagnostics
    // in open-files mode. Workspace pulls already include them.
    let mode = session.global_settings().diagnostic_mode();
    let client_capabilities = session.client_capabilities();
    if mode.is_off() || (mode.is_workspace() && client_capabilities.supports_pull_diagnostics()) {
        return;
    }

    let session_encoding = session.position_encoding();

    let project_path = AnySystemPath::System(path);

    let (mut diagnostics_by_uri, old_untracked) = {
        let state = session.project_state_mut(&project_path);
        let db = &state.db;
        let project = db.project();
        let settings_diagnostics = project.check_settings(db);

        // We need to send diagnostics if we have non-empty ones, or we have ones to clear.
        // These will both almost always be empty so this function will almost always be a no-op.
        if settings_diagnostics.is_empty()
            && state.untracked_files_with_pushed_diagnostics.is_empty()
        {
            return;
        }

        // Group diagnostics by URI
        let mut diagnostics_by_uri: FxHashMap<Uri, Vec<_>> = FxHashMap::default();
        for diagnostic in settings_diagnostics {
            if let Some(span) = diagnostic.primary_span() {
                let file = span.expect_ty_file();
                let Some(uri) = file_to_uri(db, file) else {
                    tracing::debug!("Failed to convert file to URI at {}", file.path(db));
                    continue;
                };
                diagnostics_by_uri.entry(uri).or_default().push(diagnostic);
            }
        }

        // Record the URIs we're sending non-empty diagnostics for, so we know to clear them
        // the next time we publish settings diagnostics!
        let old_untracked = std::mem::replace(
            &mut state.untracked_files_with_pushed_diagnostics,
            diagnostics_by_uri.keys().cloned().collect(),
        );

        (diagnostics_by_uri, old_untracked)
    };

    // Add empty diagnostics for any files that had diagnostics before but don't now.
    // This will clear them (either the file is no longer relevant to us or fixed!)
    for uri in old_untracked {
        diagnostics_by_uri.entry(uri).or_default();
    }

    let db = session.project_db(&project_path);
    let global_settings = session.global_settings();

    // Send the settings diagnostics!
    #[expect(
        clippy::iter_over_hash_type,
        reason = "diagnostic notifications for distinct document URIs are independent"
    )]
    for (uri, file_diagnostics) in diagnostics_by_uri {
        // Convert diagnostics to LSP format
        let lsp_diagnostics = file_diagnostics
            .into_iter()
            .filter(|diagnostic| global_settings.should_show_diagnostic(diagnostic))
            .map(|diagnostic| {
                to_lsp_diagnostic(db, &diagnostic, session_encoding, client_capabilities).1
            })
            .collect::<Vec<_>>();

        client.send_notification::<PublishDiagnosticsNotification>(PublishDiagnosticsParams {
            uri,
            diagnostics: lsp_diagnostics,
            version: None,
        });
    }
}

pub(super) fn compute_diagnostics(
    db: &ProjectDatabase,
    file: File,
    encoding: PositionEncoding,
    global_settings: &GlobalSettings,
) -> Diagnostics {
    let mut diagnostics = db.check_file(file);
    diagnostics.retain(|diagnostic| global_settings.should_show_diagnostic(diagnostic));
    let unnecessary_hints = hints(db, file);

    Diagnostics {
        items: diagnostics,
        unnecessary_hints,
        encoding,
        file_or_notebook: file,
    }
}

pub(super) fn unnecessary_hints_to_lsp_diagnostics(
    db: &ProjectDatabase,
    file: File,
    encoding: PositionEncoding,
    hints: &[Hint],
) -> Vec<Diagnostic> {
    hints
        .iter()
        .filter_map(|hint| unnecessary_hint_to_lsp_diagnostic(db, file, encoding, hint))
        .map(|(_, diagnostic)| diagnostic)
        .collect()
}

fn unnecessary_hint_to_lsp_diagnostic(
    db: &ProjectDatabase,
    file: File,
    encoding: PositionEncoding,
    hint: &Hint,
) -> Option<(Option<Uri>, Diagnostic)> {
    let range = hint.range.to_lsp_range(db, file, encoding)?;
    let uri = range.to_location().map(|location| location.uri);

    Some((
        uri,
        Diagnostic {
            range: range.local_range(),
            severity: Some(DiagnosticSeverity::Hint),
            code: None,
            code_description: None,
            source: Some(DIAGNOSTIC_NAME.into()),
            message: Message::String(hint.message()),
            related_information: None,
            tags: Some(vec![DiagnosticTag::Unnecessary]),
            data: None,
        },
    ))
}

/// Converts the tool specific [`Diagnostic`][ruff_db::diagnostic::Diagnostic] to an LSP
/// [`Diagnostic`].
pub(super) fn to_lsp_diagnostic(
    db: &dyn Db,
    diagnostic: &ruff_db::diagnostic::Diagnostic,
    encoding: PositionEncoding,
    client_capabilities: ResolvedClientCapabilities,
) -> (Option<lsp_types::Uri>, Diagnostic) {
    let supports_related_information =
        client_capabilities.supports_diagnostic_related_information();

    let location = diagnostic.primary_span().and_then(|span| {
        let file = span.expect_ty_file();
        span.range()?
            .to_lsp_range(db, file, encoding)
            .unwrap_or_default()
            .to_location()
    });

    let (range, uri) = match location {
        Some(location) => (location.range, Some(location.uri)),
        None => (lsp_types::Range::default(), None),
    };

    let severity = match diagnostic.severity() {
        Severity::Hint => DiagnosticSeverity::Hint,
        Severity::Info => DiagnosticSeverity::Information,
        Severity::Warning => DiagnosticSeverity::Warning,
        Severity::Error | Severity::Fatal => DiagnosticSeverity::Error,
    };

    let tags = diagnostic
        .primary_tags()
        .map(|tags| {
            tags.iter()
                .map(|tag| match tag {
                    ruff_db::diagnostic::DiagnosticTag::Unnecessary => DiagnosticTag::Unnecessary,
                    ruff_db::diagnostic::DiagnosticTag::Deprecated => DiagnosticTag::Deprecated,
                })
                .collect::<Vec<DiagnosticTag>>()
        })
        .filter(|mapped_tags| !mapped_tags.is_empty());

    let code_description = diagnostic.documentation_url().and_then(|url| {
        let href = Uri::parse(url).ok()?;

        Some(CodeDescription { href })
    });

    let related_information =
        if supports_related_information {
            let mut related_information = Vec::new();
            related_information.extend(diagnostic.secondary_annotations().filter_map(
                |annotation| annotation_to_related_information(db, annotation, encoding),
            ));

            for sub_diagnostic in diagnostic.sub_diagnostics() {
                related_information.extend(sub_diagnostic_to_related_information(
                    db,
                    sub_diagnostic,
                    encoding,
                ));

                related_information.extend(sub_diagnostic.secondary_annotations().filter_map(
                    |annotation| annotation_to_related_information(db, annotation, encoding),
                ));
            }

            Some(related_information)
        } else {
            None
        };

    let data = DiagnosticData::try_from_diagnostic(
        db,
        diagnostic,
        encoding,
        FullDiagnosticOutput::from_client_capabilities(client_capabilities),
    );

    let mut message = if supports_related_information {
        // Show both the primary and annotation messages if available,
        // because we don't create a related information for the primary message.
        if let Some(annotation_message) = diagnostic
            .primary_annotation()
            .and_then(|annotation| annotation.get_message())
        {
            format!("{}: {annotation_message}", diagnostic.headline_message())
        } else {
            diagnostic.headline_message().to_string()
        }
    } else {
        diagnostic.concise_message().to_string()
    };

    // Append info sub-diagnostics that have no location (and thus
    // can't be shown as "related information") to the message.
    let mut first = true;
    for sub_diagnostic in diagnostic.sub_diagnostics() {
        if sub_diagnostic.primary_annotation().is_none() {
            if first {
                message.push('\n');
                first = false;
            }
            write!(
                message,
                "\n{severity}: {hint}",
                hint = sub_diagnostic.concise_message(),
                severity = sub_diagnostic.severity()
            )
            .ok();
        }
    }

    (
        uri,
        Diagnostic {
            range,
            severity: Some(severity),
            tags,
            code: Some(Code::String(diagnostic.id().to_string())),
            code_description,
            source: Some(DIAGNOSTIC_NAME.into()),
            message: Message::String(message),
            related_information,
            data: serde_json::to_value(data).ok(),
        },
    )
}

/// Converts an [`Annotation`] to a [`DiagnosticRelatedInformation`].
fn annotation_to_related_information(
    db: &dyn Db,
    annotation: &Annotation,
    encoding: PositionEncoding,
) -> Option<DiagnosticRelatedInformation> {
    let span = annotation.get_span();

    let annotation_message = annotation.get_message()?;
    let range = FileRange::try_from(span).ok()?;
    let location = range.to_lsp_range(db, encoding)?.into_location()?;

    Some(DiagnosticRelatedInformation {
        location,
        message: annotation_message.to_string(),
    })
}

/// Converts a [`SubDiagnostic`] to a [`DiagnosticRelatedInformation`].
fn sub_diagnostic_to_related_information(
    db: &dyn Db,
    diagnostic: &SubDiagnostic,
    encoding: PositionEncoding,
) -> Option<DiagnosticRelatedInformation> {
    let primary_annotation = diagnostic.primary_annotation()?;

    let span = primary_annotation.get_span();
    let range = FileRange::try_from(span).ok()?;
    let location = range.to_lsp_range(db, encoding)?.into_location()?;

    Some(DiagnosticRelatedInformation {
        location,
        message: diagnostic.concise_message().to_string(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FullDiagnosticOutput {
    Enabled,
    Disabled,
}

impl FullDiagnosticOutput {
    fn from_client_capabilities(client_capabilities: ResolvedClientCapabilities) -> Self {
        if client_capabilities.supports_full_diagnostic_output() {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct FullDiagnosticData {
    rendered: String,
    pub(crate) diagnostic_id: String,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub(crate) fix: Option<DiagnosticFixData>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct DiagnosticFixData {
    pub(crate) fix_title: String,
    pub(crate) edits: HashMap<Uri, Vec<lsp_types::TextEdit>>,
    pub(crate) preferred: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum DiagnosticData {
    Full(FullDiagnosticData),
    Fix(DiagnosticFixData),
}

impl DiagnosticData {
    fn try_from_diagnostic(
        db: &dyn Db,
        diagnostic: &ruff_db::diagnostic::Diagnostic,
        encoding: PositionEncoding,
        full_diagnostic_output: FullDiagnosticOutput,
    ) -> Option<Self> {
        let fix = Self::try_fix_from_diagnostic(db, diagnostic, encoding);

        match full_diagnostic_output {
            FullDiagnosticOutput::Enabled => Some(Self::Full(FullDiagnosticData {
                rendered: diagnostic
                    .display(
                        &(db as &dyn ruff_db::Db),
                        &DisplayDiagnosticConfig::new("ty")
                            .color(true)
                            // The styled renderer can enable OSC-8 hyperlinks based on the process
                            // environment, even though this output is sent over LSP rather than to a
                            // terminal. The ANSI parser used by ty-vscode does not strip OSC-8
                            // sequences, so their escape codes would appear in the virtual diagnostic
                            // document.
                            .hyperlinks(HyperlinkMode::Never),
                    )
                    .to_string(),
                diagnostic_id: diagnostic.id().to_string(),
                fix,
            })),
            FullDiagnosticOutput::Disabled => fix.map(Self::Fix),
        }
    }

    fn try_fix_from_diagnostic(
        db: &dyn Db,
        diagnostic: &ruff_db::diagnostic::Diagnostic,
        encoding: PositionEncoding,
    ) -> Option<DiagnosticFixData> {
        let fix = diagnostic
            .fix()
            .filter(|fix| fix.applies(Applicability::Unsafe))?;

        let primary_span = diagnostic.primary_span()?;
        let file = primary_span.expect_ty_file();

        let mut lsp_edits: HashMap<Uri, Vec<lsp_types::TextEdit>> = HashMap::new();

        for edit in fix.edits() {
            let location = edit
                .range()
                .to_lsp_range(db, file, encoding)?
                .to_location()?;

            lsp_edits
                .entry(location.uri)
                .or_default()
                .push(lsp_types::TextEdit {
                    range: location.range,
                    new_text: edit.content().unwrap_or_default().to_string(),
                });
        }

        Some(DiagnosticFixData {
            fix_title: diagnostic
                .first_help_text()
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("Fix {}", diagnostic.id())),
            edits: lsp_edits,
            preferred: fix.applies(Applicability::Safe),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;
    use std::sync::Arc;

    use anyhow::Context;
    use crossbeam::channel::unbounded;
    use lsp_types::{LanguageKind, Uri};
    use ruff_db::system::{OsSystem, SystemPath};

    use super::schedule_diagnostics;
    use crate::capabilities::ResolvedClientCapabilities;
    use crate::server::schedule::Scheduler;
    use crate::server::{Action, Event};
    use crate::session::client::Client;
    use crate::session::{ClientName, InitializationOptions};
    use crate::{ClientOptions, DiagnosticMode, PositionEncoding, Session, TextDocument};

    #[test]
    fn workspace_changes_discard_a_completed_check_before_publication() -> anyhow::Result<()> {
        let directory = tempfile::tempdir()?;
        let root = SystemPath::from_std_path(directory.path()).context("UTF-8 workspace path")?;
        let workspace = Uri::from_file_path(directory.path())
            .ok()
            .context("workspace URI")?;
        for remove in [false, true] {
            let mut session = Session::new(
                ResolvedClientCapabilities::empty(),
                PositionEncoding::default(),
                vec![workspace.clone()],
                InitializationOptions::default(),
                Arc::new(OsSystem::new(root)),
                ClientName::Other,
                true,
            )?;
            let (sender, actions) = unbounded();
            let (writer, messages) = unbounded();
            let client = Client::new(sender, writer);
            session.request_uninitialized_workspace_folder_configurations(&client);
            let document = session.open_text_document(
                &client,
                TextDocument::new(
                    Uri::parse("untitled:example.py")?,
                    "x: str = 1".into(),
                    1,
                    LanguageKind::Python,
                ),
            );
            schedule_diagnostics(&document, &mut session, &client);
            // Complete the check but hold its result until the configuration changes.
            let mut scheduler = Scheduler::new(NonZeroUsize::MIN);
            scheduler.dispatch_pending(&mut session, &client)?;
            drop(scheduler);
            let Event::Action(Action::PublishDiagnostics(result)) = actions.try_recv()? else {
                anyhow::bail!("expected a diagnostic report");
            };
            if remove {
                session.remove_workspace_folder(&client, &workspace)?;
            } else {
                let options = ClientOptions::default().with_diagnostic_mode(DiagnosticMode::Off);
                session.initialize_workspace_folders(&client, vec![(workspace.clone(), options)]);
            }
            result.publish(&mut session, &client);
            assert!(!session.pending_diagnostics.scheduled);
            assert!(messages.is_empty());
        }
        Ok(())
    }
}
