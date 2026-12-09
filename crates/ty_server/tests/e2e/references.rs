use lsp_types::{
    Location, PartialResultParams, Position, Range, ReferenceContext, ReferenceParams,
    ReferencesRequest, TextDocumentIdentifier, TextDocumentPositionParams, WorkDoneProgressParams,
};

use crate::{TestServer, TestServerBuilder};

#[test]
fn folderless_references_find_open_uses_and_the_closed_declaration() -> anyhow::Result<()> {
    let reader = "import defs
defs.value
";
    let mut server = TestServerBuilder::new()?
        .with_files([
            (
                "ty.toml",
                "[src]
exclude = ['generated/']
",
            ),
            (
                "defs.py",
                "value: int
value = 1
print(value)
",
            ),
            ("first.py", reader),
            ("generated/second.py", ""),
            ("closed.py", reader),
        ])?
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document("first.py", reader, 1);
    server.open_text_document("generated/second.py", reader, 1);

    let read_range = Range::new(Position::new(1, 5), Position::new(1, 10));
    let uses = [
        Location::new(server.file_uri("first.py"), read_range),
        Location::new(server.file_uri("generated/second.py"), read_range),
    ];
    assert_eq!(references(&mut server, false), uses);
    assert_eq!(
        references(&mut server, true),
        [
            Location::new(
                server.file_uri("defs.py"),
                Range::new(Position::new(0, 0), Position::new(0, 5)),
            ),
            uses[0].clone(),
            uses[1].clone(),
        ]
    );
    Ok(())
}

fn references(server: &mut TestServer, include_declaration: bool) -> Vec<Location> {
    let mut locations = server
        .send_request_await::<ReferencesRequest>(ReferenceParams {
            text_document_position_params: TextDocumentPositionParams::new(
                TextDocumentIdentifier::new(server.file_uri("first.py")),
                Position::new(1, 6),
            ),
            work_done_progress_params: WorkDoneProgressParams::default(),
            partial_result_params: PartialResultParams::default(),
            context: ReferenceContext {
                include_declaration,
            },
        })
        .unwrap_or_default();
    locations.sort_by(|left, right| left.uri.as_str().cmp(right.uri.as_str()));
    locations
}
