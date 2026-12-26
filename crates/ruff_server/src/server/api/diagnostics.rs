use crate::{
    edit::{DocumentKey, DocumentVersion},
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

pub(super) fn clear_diagnostics_for_document(
    query: &DocumentQuery,
    client: &Client,
) -> crate::server::Result<()> {
    // Notebook diagnostics are published against cell URIs, including for clients that
    // otherwise use pull diagnostics. Clearing the notebook URI would leave those cell
    // diagnostics in the editor.
    if matches!(query.make_key(), DocumentKey::Notebook(_))
        && let Some(notebook) = query.as_notebook()
    {
        for uri in notebook.uris() {
            publish_empty_diagnostics(uri.clone(), query.version(), client)?;
        }
        return Ok(());
    }

    publish_empty_diagnostics(query.make_key().into_uri(), query.version(), client)
}

fn publish_empty_diagnostics(
    uri: lsp_types::Uri,
    version: DocumentVersion,
    client: &Client,
) -> crate::server::Result<()> {
    client
        .send_notification::<lsp_types::PublishDiagnosticsNotification>(
            lsp_types::PublishDiagnosticsParams {
                uri,
                diagnostics: vec![],
                version: Some(version),
            },
        )
        .with_failure_code(lsp_server::ErrorCode::InternalError)?;

    Ok(())
}
