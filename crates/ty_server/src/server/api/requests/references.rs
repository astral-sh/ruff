use std::borrow::Cow;

use lsp_types::ReferencesRequest;
use lsp_types::{Location, ReferenceParams, Uri};
use ty_ide::{ReferenceSearchScope, find_references};
use ty_project::{ProjectDatabase, SemanticDb as _};

use crate::document::{PositionExt, ToLink};
use crate::server::api::traits::{
    BackgroundDocumentRequestHandler, RequestHandler, RetriableRequestHandler,
};
use crate::session::client::Client;
use crate::session::index::DocumentError;
use crate::session::{DocumentSnapshot, Session};

pub(crate) struct ReferencesRequestHandler;

impl RequestHandler for ReferencesRequestHandler {
    type RequestType = ReferencesRequest;
}

impl BackgroundDocumentRequestHandler for ReferencesRequestHandler {
    fn document_uri(params: &ReferenceParams) -> Cow<'_, Uri> {
        Cow::Borrowed(&params.text_document_position_params.text_document.uri)
    }

    fn snapshot_document(session: &Session, uri: &Uri) -> Result<DocumentSnapshot, DocumentError> {
        session
            .snapshot_document_with_open_files(uri, |_, is_default_workspace| is_default_workspace)
    }

    fn run_with_snapshot(
        db: &ProjectDatabase,
        snapshot: &DocumentSnapshot,
        _client: &Client,
        params: ReferenceParams,
    ) -> crate::server::Result<Option<Vec<Location>>> {
        if snapshot
            .workspace_settings()
            .is_language_services_disabled()
        {
            return Ok(None);
        }

        let Some(file) = snapshot.document().to_notebook_or_file(db) else {
            return Ok(None);
        };

        let Some(offset) = params.text_document_position_params.position.to_text_size(
            db,
            file,
            snapshot.document().uri(),
            snapshot.encoding(),
        ) else {
            return Ok(None);
        };

        let include_declaration = params.context.include_declaration;
        let scope = snapshot
            .open_files()
            .map(ReferenceSearchScope::OpenFiles)
            .unwrap_or(ReferenceSearchScope::Project);

        let Some(references_result) = find_references(
            db,
            db.program_file(file),
            offset,
            include_declaration,
            scope,
        ) else {
            return Ok(None);
        };

        let locations: Vec<_> = references_result
            .into_iter()
            .filter_map(|target| target.to_location(db, snapshot.encoding()))
            .collect();

        Ok(Some(locations))
    }
}

impl RetriableRequestHandler for ReferencesRequestHandler {}
