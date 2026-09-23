use crate::TestServerBuilder;
use crate::notebook::NotebookBuilder;
use insta::assert_json_snapshot;
use lsp_types::{
    Definition, DefinitionResponse, Position, Range, RenameParams, RenameRequest,
    TextDocumentIdentifier, TextDocumentPositionParams, TextEdit, WorkDoneProgressParams,
};
use ruff_db::system::SystemPath;

#[test]
fn text_document() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_file("foo.py", "")?
        .with_workspace(SystemPath::new(""), None)?
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(
        "foo.py",
        r#"def test(): ...

test()
"#,
        1,
    );

    let edits = server
        .rename(
            &server.file_uri("foo.py"),
            lsp_types::Position {
                line: 0,
                character: 5,
            },
            "new_name",
        )
        .expect("Can rename `test` function");

    assert_json_snapshot!(edits);

    Ok(())
}

#[test]
fn notebook() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_file("test.ipynb", "")?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell(
        r#"from typing import Literal

type Style = Literal["italic", "bold", "underline"]"#,
    );

    let cell2 = builder.add_python_cell(
        r#"def with_style(line: str, word, style: Style) -> str:
    if style == "italic":
        return line.replace(word, f"*{word}*")
    elif style == "bold":
        return line.replace(word, f"__{word}__")

    position = line.find(word)
    output = line + "\n"
    output += " " * position
    output += "-" * len(word)
"#,
    );

    builder.open(&mut server);

    let edits = server
        .rename(
            &cell2,
            lsp_types::Position {
                line: 0,
                character: 16,
            },
            "text",
        )
        .expect("Can rename `line` parameter");

    assert_json_snapshot!(edits);

    server.collect_publish_diagnostic_notifications(2);
    Ok(())
}

#[test]
fn folderless_rename_updates_function_local_bindings() -> anyhow::Result<()> {
    let contents =
        "def outer(value, /):\n    def inner(): return value\n    inner = inner\n    return inner";
    let mut server = TestServerBuilder::new()?
        .with_file("example.py", contents)?
        .build()
        .wait_until_workspaces_are_initialized();
    server.open_text_document("example.py", contents, 1);

    let uri = server.file_uri("example.py");
    for (position, expected_count) in [(Position::new(0, 10), 2), (Position::new(1, 8), 4)] {
        let edit = server
            .rename(&uri, position, "updated")
            .map_err(|()| anyhow::anyhow!("Cannot rename local name at {position:?}"))?
            .ok_or_else(|| anyhow::anyhow!("Missing rename edits at {position:?}"))?;
        let changes = edit.changes.unwrap_or_default();
        assert_eq!(changes[&uri].len(), expected_count, "{position:?}");
    }
    Ok(())
}

#[test]
fn rename_in_excluded_file_updates_open_importer() -> anyhow::Result<()> {
    let definition = "a = 1\nprint(a)";
    let importer = "def read(flag: bool):
    from defs import a
    if flag:
        a = 2
    return a";
    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new(""), None)?
        .with_files([
            (
                "ty.toml",
                "[src]\nexclude = ['defs.py', 'caller.py', 'closed.py']",
            ),
            ("defs.py", definition),
            ("caller.py", importer),
            ("closed.py", importer),
        ])?
        .build()
        .wait_until_workspaces_are_initialized();
    server.open_text_document("defs.py", definition, 1);
    server.open_text_document("caller.py", importer, 1);

    let uri = server.file_uri("defs.py");
    let caller = server.file_uri("caller.py");
    let edit = server
        .rename(&uri, Position::new(0, 0), "value")
        .expect("Can rename the top-level name")
        .expect("Expected edits to the declaration and its open importer");
    assert_eq!(edit.change_annotations, None);
    let changes = edit.changes.unwrap_or_default();
    assert_eq!(changes.len(), 2);
    for (file, positions) in [
        (&uri, &[(0, 0), (1, 6)][..]),
        (&caller, &[(1, 21), (3, 8), (4, 11)][..]),
    ] {
        let expected: Vec<_> = positions
            .iter()
            .map(|&(line, column)| {
                let range =
                    Range::new(Position::new(line, column), Position::new(line, column + 1));
                TextEdit::new(range, "value".to_string())
            })
            .collect();
        assert_eq!(changes[file], expected);
    }

    let imported = Position::new(1, 21);
    let Some(DefinitionResponse::Definition(Definition::LocationList(locations))) =
        server.goto_definition_request("caller.py", imported)
    else {
        anyhow::bail!("Expected the import to resolve to defs.py");
    };
    assert_eq!(locations[0].uri, uri);
    assert!(server.rename(&caller, imported, "value").is_err());
    let direct_rename = server.send_request_await::<RenameRequest>(RenameParams {
        text_document_position_params: TextDocumentPositionParams::new(
            TextDocumentIdentifier::new(caller),
            imported,
        ),
        new_name: "value".to_string(),
        work_done_progress_params: WorkDoneProgressParams::default(),
    });
    assert_eq!(direct_rename, None);
    Ok(())
}
