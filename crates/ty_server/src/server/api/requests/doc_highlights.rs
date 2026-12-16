use std::borrow::Cow;

use lsp_types::DocumentHighlightRequest;
use lsp_types::{DocumentHighlight, DocumentHighlightKind, DocumentHighlightParams, Uri};
use ty_ide::{ReferenceKind, document_highlights};
use ty_project::{ProjectDatabase, SemanticDb as _};

use crate::document::{PositionExt, RangeConverter, cell_content_range};
use crate::server::api::traits::{
    BackgroundDocumentRequestHandler, RequestHandler, RetriableRequestHandler,
};
use crate::session::DocumentSnapshot;
use crate::session::client::Client;

pub(crate) struct DocumentHighlightRequestHandler;

impl RequestHandler for DocumentHighlightRequestHandler {
    type RequestType = DocumentHighlightRequest;
}

impl BackgroundDocumentRequestHandler for DocumentHighlightRequestHandler {
    fn document_uri(params: &DocumentHighlightParams) -> Cow<'_, Uri> {
        Cow::Borrowed(&params.text_document_position_params.text_document.uri)
    }

    fn run_with_snapshot(
        db: &ProjectDatabase,
        snapshot: &DocumentSnapshot,
        _client: &Client,
        params: DocumentHighlightParams,
    ) -> crate::server::Result<Option<Vec<DocumentHighlight>>> {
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

        let Some(highlights_result) = document_highlights(db, db.program_file(file), offset) else {
            return Ok(None);
        };

        let ranges = RangeConverter::new(db, file, snapshot.encoding());
        let cell_range = cell_content_range(db, file, snapshot.document().uri());
        let highlights: Vec<_> = highlights_result
            .into_iter()
            .filter(|target| cell_range.is_none_or(|cell| cell.contains_range(target.range())))
            .filter_map(|target| {
                let range = ranges.to_local_range(target.range())?;

                let kind = match target.kind() {
                    ReferenceKind::Read => Some(DocumentHighlightKind::Read),
                    ReferenceKind::Write => Some(DocumentHighlightKind::Write),
                    ReferenceKind::Other => Some(DocumentHighlightKind::Text),
                };

                Some(DocumentHighlight { range, kind })
            })
            .collect();

        Ok(Some(highlights))
    }
}

impl RetriableRequestHandler for DocumentHighlightRequestHandler {}
