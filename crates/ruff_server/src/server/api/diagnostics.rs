use crate::{
    lint::DiagnosticsMap,
    session::{Client, DocumentQuery, DocumentSnapshot},
};

use super::LSPResult;

pub(super) fn generate_diagnostics(snapshot: &DocumentSnapshot) -> DiagnosticsMap {
    if snapshot.client_settings().lint() {
        let document = snapshot.query();
        crate::lint::check(
            document,
            snapshot.encoding(),
            snapshot.client_settings().show_syntax_errors(),
            snapshot
                .resolved_client_capabilities()
                .diagnostic_related_information,
        )
    } else {
        DiagnosticsMap::default()
    }
}

pub(super) fn publish_diagnostics_for_document(
    snapshot: &DocumentSnapshot,
    client: &Client,
) -> crate::server::Result<()> {
    #[expect(
        clippy::iter_over_hash_type,
        reason = "diagnostic notifications for distinct document URIs are independent"
    )]
    for (uri, diagnostics) in generate_diagnostics(snapshot) {
        client
            .send_notification::<lsp_types::PublishDiagnosticsNotification>(
                lsp_types::PublishDiagnosticsParams {
                    uri,
                    diagnostics,
                    version: Some(snapshot.query().version()),
                },
            )
            .with_failure_code(lsp_server::ErrorCode::InternalError)?;
    }

    Ok(())
}

/// Clears published diagnostics for a document.
///
/// For a full notebook query, this publishes an empty diagnostic list for every cell URI in the
/// notebook because notebook diagnostics are published per cell rather than on the notebook URI.
/// Notebook cell clears omit `version` because [`DocumentQuery::Notebook`] only tracks the
/// notebook version, not individual cell text document versions.
pub(super) fn clear_diagnostics_for_document(
    query: &DocumentQuery,
    client: &Client,
) -> crate::server::Result<()> {
    match query {
        DocumentQuery::Text {
            file_uri, document, ..
        } => clear_diagnostics_for_uri(file_uri.clone(), Some(document.version()), client),
        DocumentQuery::Notebook {
            cell_uri: Some(cell_uri),
            ..
        } => clear_diagnostics_for_uri(cell_uri.clone(), None, client),
        DocumentQuery::Notebook {
            cell_uri: None,
            notebook,
            ..
        } => {
            for uri in notebook.uris() {
                clear_diagnostics_for_uri(uri.clone(), None, client)?;
            }
            Ok(())
        }
    }
}

fn clear_diagnostics_for_uri(
    uri: lsp_types::Uri,
    version: Option<i32>,
    client: &Client,
) -> crate::server::Result<()> {
    client
        .send_notification::<lsp_types::PublishDiagnosticsNotification>(
            lsp_types::PublishDiagnosticsParams {
                uri,
                diagnostics: vec![],
                version,
            },
        )
        .with_failure_code(lsp_server::ErrorCode::InternalError)
}
