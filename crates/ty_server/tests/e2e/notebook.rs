use insta::assert_json_snapshot;
use lsp_types::{
    Message, NotebookCellKind, Position, Range, TextDocumentContentChangePartial,
    TextDocumentIdentifier,
};
use ruff_db::system::SystemPath;
use ruff_python_trivia::textwrap::dedent;
use ty_server::ClientOptions;

use crate::{TestServer, TestServerBuilder};

static FILTERS: &[(&str, &str)] = &[(r#""sortText": "[0-9 ]+""#, r#""sortText": "[RANKING]""#)];

#[test]
fn publish_diagnostics_open() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .enable_diagnostic_related_information(true)
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell(
        r#"from typing import Literal

type Style = Literal["italic", "bold", "underline"]"#,
    );

    builder.add_python_cell(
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

    builder.add_python_cell(
        r#"print(with_style("ty is a fast type checker for Python.", "fast", "underlined"))
"#,
    );

    builder.open(&mut server);

    let cell1_diagnostics =
        server.await_notification::<lsp_types::PublishDiagnosticsNotification>();
    let cell2_diagnostics =
        server.await_notification::<lsp_types::PublishDiagnosticsNotification>();
    let cell3_diagnostics =
        server.await_notification::<lsp_types::PublishDiagnosticsNotification>();

    assert_json_snapshot!([cell1_diagnostics, cell2_diagnostics, cell3_diagnostics]);

    Ok(())
}

#[test]
fn pull_diagnostics_for_notebook_cells() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .enable_pull_diagnostics(true)
        .build()
        .wait_until_workspaces_are_initialized();

    // VS Code includes the notebook type in the URI of an untitled notebook.
    let mut builder = NotebookBuilder {
        notebook_uri: "untitled:Untitled-1.ipynb?jupyter-notebook".parse()?,
        cells: Vec::new(),
    };
    let first_cell = builder.add_python_cell("value: str = 1\n");
    let second_cell = builder.add_python_cell("def example():\n    unused = 1\n    return 0\n");
    let third_cell = builder.add_python_cell("value.upper()\n%pwd\n");

    builder.open(&mut server);
    server.collect_publish_diagnostic_notifications(3);

    let diagnostics = [first_cell, second_cell, third_cell]
        .into_iter()
        .map(|uri| {
            let id = server.send_request::<lsp_types::DocumentDiagnosticRequest>(
                lsp_types::DocumentDiagnosticParams {
                    text_document: TextDocumentIdentifier { uri },
                    identifier: Some("ty".to_string()),
                    previous_result_id: None,
                    work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
                    partial_result_params: lsp_types::PartialResultParams::default(),
                },
            );

            match server.await_response::<lsp_types::DocumentDiagnosticRequest>(&id) {
                lsp_types::DocumentDiagnosticReport::RelatedFullDocumentDiagnosticReport(
                    report,
                ) => report.full_document_diagnostic_report.items,
                lsp_types::DocumentDiagnosticReport::RelatedUnchangedDocumentDiagnosticReport(
                    _,
                ) => {
                    panic!("Expected a full diagnostic report")
                }
            }
        })
        .collect::<Vec<_>>();

    assert_json_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn publish_unused_binding_diagnostics_open() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell(
        r#"def f():
    x = 1
    return 0
"#,
    );

    builder.open(&mut server);

    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_json_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn publish_unreachable_code_diagnostics_open() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell(
        r#"def f():
    return 0
    print("dead")
    print("still dead")
"#,
    );

    builder.open(&mut server);

    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_json_snapshot!(diagnostics);

    Ok(())
}

// The warning marks the first unreachable statement, while the editor hint
// covers all unreachable statements, including those in later cells.
#[test]
fn publish_unreachable_code_across_cells() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut notebook = NotebookBuilder::virtual_file("test.ipynb");
    notebook.add_python_cell("raise Exception\nx = 1");
    notebook.add_python_cell("");
    notebook.add_python_cell("y = 2");
    notebook.open(&mut server);

    let diagnostics = server.collect_publish_diagnostic_notifications(3);
    assert_json_snapshot!(diagnostics, @r#"
    {
      "vscode-notebook-cell://test.ipynb#0": [
        {
          "range": {
            "start": {
              "line": 1,
              "character": 0
            },
            "end": {
              "line": 1,
              "character": 5
            }
          },
          "severity": 2,
          "code": "unreachable-after-terminal-statement",
          "codeDescription": {
            "href": "https://ty.dev/rules#unreachable-after-terminal-statement"
          },
          "source": "ty",
          "message": "This statement is unreachable"
        },
        {
          "range": {
            "start": {
              "line": 1,
              "character": 0
            },
            "end": {
              "line": 1,
              "character": 5
            }
          },
          "severity": 4,
          "source": "ty",
          "message": "Code is always unreachable",
          "tags": [
            1
          ]
        }
      ],
      "vscode-notebook-cell://test.ipynb#1": [],
      "vscode-notebook-cell://test.ipynb#2": [
        {
          "range": {
            "start": {
              "line": 0,
              "character": 0
            },
            "end": {
              "line": 0,
              "character": 5
            }
          },
          "severity": 4,
          "source": "ty",
          "message": "Code is always unreachable",
          "tags": [
            1
          ]
        }
      ]
    }
    "#);
    Ok(())
}

#[test]
fn diagnostic_end_of_file() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell(
        r#"from typing import Literal

type Style = Literal["italic", "bold", "underline"]"#,
    );

    builder.add_python_cell(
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

    let cell_3 = builder.add_python_cell(
        r#"with_style("test", "word", "underline")

IOError"#,
    );

    let notebook_uri = builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(3);

    server.send_notification::<lsp_types::DidChangeNotebookDocumentNotification>(
        lsp_types::DidChangeNotebookDocumentParams {
            notebook_document: lsp_types::VersionedNotebookDocumentIdentifier {
                version: 0,
                uri: notebook_uri,
            },
            change: lsp_types::NotebookDocumentChangeEvent {
                metadata: None,
                cells: Some(lsp_types::NotebookDocumentCellChanges {
                    structure: None,
                    data: None,
                    text_content: Some(vec![lsp_types::NotebookDocumentCellContentChanges {
                        document: lsp_types::VersionedTextDocumentIdentifier {
                            text_document_identifier: TextDocumentIdentifier { uri: cell_3 },
                            version: 0,
                        },

                        changes: {
                            vec![lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangePartial (TextDocumentContentChangePartial{
                                range: Range::new(Position::new(0, 16), Position::new(0, 17)),
                                text: String::new(),
                                ..Default::default()
                            })]
                        },
                    }]),
                }),
            },
        },
    );

    let diagnostics = server.collect_publish_diagnostic_notifications(3);
    assert_json_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn semantic_tokens() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");
    let first_cell = builder.add_python_cell(
        r#"from typing import Literal

type Style = Literal["italic", "bold", "underline"]"#,
    );

    let second_cell = builder.add_python_cell(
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

    let third_cell = builder.add_python_cell(
        r#"print(with_style("ty is a fast type checker for Python.", "fast", "underlined"))
"#,
    );

    builder.open(&mut server);

    let cell1_tokens = semantic_tokens_full_for_cell(&mut server, &first_cell);
    let cell2_tokens = semantic_tokens_full_for_cell(&mut server, &second_cell);
    let cell3_tokens = semantic_tokens_full_for_cell(&mut server, &third_cell);

    assert_json_snapshot!([cell1_tokens, cell2_tokens, cell3_tokens]);

    server.collect_publish_diagnostic_notifications(3);

    Ok(())
}

#[test]
fn semantic_tokens_for_cell_do_not_leak_stringified_annotations() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    // Create a first cell that contains semantic tokens.
    builder.add_python_cell(
        r#"from typing import cast

x = cast("list[str]", [])"#,
    );

    // Create a second, empty cell that does not contain any semantic tokens.
    let second_cell = builder.add_python_cell("");

    builder.open(&mut server);

    // Assert that we didn't receive any semantic tokens for the empty cell.
    // This proves that none were leaked from the first cell.
    let response = semantic_tokens_full_for_cell(&mut server, &second_cell);
    if let Some(tokens) = response {
        assert!(tokens.data.is_empty());
    } else {
        panic!("Expected semantic tokens, but response was empty");
    }

    server.collect_publish_diagnostic_notifications(2);

    Ok(())
}

#[test]
fn swap_cells() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    let first_cell = builder.add_python_cell(
        r#"b = a
"#,
    );

    let second_cell = builder.add_python_cell(r#"a = 10"#);

    builder.add_python_cell(r#"c = b"#);

    let notebook = builder.open(&mut server);

    let diagnostics = server.collect_publish_diagnostic_notifications(3);
    assert_json_snapshot!(diagnostics, @r#"
    {
      "vscode-notebook-cell://src/test.ipynb#0": [
        {
          "range": {
            "start": {
              "line": 0,
              "character": 4
            },
            "end": {
              "line": 0,
              "character": 5
            }
          },
          "severity": 1,
          "code": "unresolved-reference",
          "codeDescription": {
            "href": "https://ty.dev/rules#unresolved-reference"
          },
          "source": "ty",
          "message": "Name `a` used when not defined"
        }
      ],
      "vscode-notebook-cell://src/test.ipynb#1": [],
      "vscode-notebook-cell://src/test.ipynb#2": []
    }
    "#);

    // Re-order the cells from `b`, `a`, `c` to `a`, `b`, `c` (swapping cell 1 and 2)
    server.send_notification::<lsp_types::DidChangeNotebookDocumentNotification>(
        lsp_types::DidChangeNotebookDocumentParams {
            notebook_document: lsp_types::VersionedNotebookDocumentIdentifier {
                version: 1,
                uri: notebook,
            },
            change: lsp_types::NotebookDocumentChangeEvent {
                metadata: None,
                cells: Some(lsp_types::NotebookDocumentCellChanges {
                    structure: Some(lsp_types::NotebookDocumentCellChangeStructure {
                        array: lsp_types::NotebookCellArrayChange {
                            start: 0,
                            delete_count: 2,
                            cells: Some(vec![
                                lsp_types::NotebookCell {
                                    kind: NotebookCellKind::Code,
                                    document: second_cell,
                                    metadata: None,
                                    execution_summary: None,
                                },
                                lsp_types::NotebookCell {
                                    kind: NotebookCellKind::Code,
                                    document: first_cell,
                                    metadata: None,
                                    execution_summary: None,
                                },
                            ]),
                        },
                        did_open: None,
                        did_close: None,
                    }),
                    data: None,
                    text_content: None,
                }),
            },
        },
    );

    let diagnostics = server.collect_publish_diagnostic_notifications(3);

    assert_json_snapshot!(diagnostics, @r#"
    {
      "vscode-notebook-cell://src/test.ipynb#0": [],
      "vscode-notebook-cell://src/test.ipynb#1": [],
      "vscode-notebook-cell://src/test.ipynb#2": []
    }
    "#);

    Ok(())
}

#[test]
fn auto_import() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(ClientOptions::default().with_auto_import(true)),
        )?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    builder.add_python_cell(
        r#"from typing import TYPE_CHECKING
"#,
    );

    let second_cell = builder.add_python_cell(
        r#"# leading comment
b: Litera
"#,
    );

    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(2);

    let completions = literal_completions(&mut server, &second_cell, Position::new(1, 9));

    insta::with_settings!({
        filters => FILTERS.iter().copied(),
    }, {
        assert_json_snapshot!(completions);
    });

    Ok(())
}

#[test]
fn auto_import_same_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(ClientOptions::default().with_auto_import(true)),
        )?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    let first_cell = builder.add_python_cell(
        r#"from typing import TYPE_CHECKING
b: Litera
"#,
    );

    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(1);

    let completions = literal_completions(&mut server, &first_cell, Position::new(1, 9));

    insta::with_settings!({
        filters => FILTERS.iter().copied(),
    }, {
        assert_json_snapshot!(completions);
    });

    Ok(())
}

#[test]
fn auto_import_from_future() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(ClientOptions::default().with_auto_import(true)),
        )?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    builder.add_python_cell(r#"from typing import TYPE_CHECKING"#);

    let second_cell = builder.add_python_cell(
        r#"from __future__ import annotations
b: Litera
"#,
    );

    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(2);

    let completions = literal_completions(&mut server, &second_cell, Position::new(1, 9));

    insta::with_settings!({
        filters => FILTERS.iter().copied(),
    }, {
        assert_json_snapshot!(completions);
    });

    Ok(())
}

#[test]
fn auto_import_docstring() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(ClientOptions::default().with_auto_import(true)),
        )?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    builder.add_python_cell(
        r#"from typing import TYPE_CHECKING
"#,
    );

    let second_cell = builder.add_python_cell(
        r#""""A cell level docstring"""
b: Litera
"#,
    );

    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(2);

    let completions = literal_completions(&mut server, &second_cell, Position::new(1, 9));

    insta::with_settings!({
        filters => FILTERS.iter().copied(),
    }, {
        assert_json_snapshot!(completions);
    });

    Ok(())
}

/// Completions in an empty trailing cell must not panic when the requested position lies past
/// the end of the cell (for example, when the client sends a position from before the user
/// deleted the cell's only character).
///
/// Regression test for <https://github.com/astral-sh/ty/issues/4687>.
#[test]
fn completion_past_end_of_empty_last_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell("x = 1\n");
    let empty_cell = builder.add_python_cell("");
    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(2);

    for position in [
        Position::new(0, 0),
        Position::new(0, 1),
        Position::new(1, 0),
    ] {
        let completions = server.completion_request(&empty_cell, position);
        assert!(
            completions.iter().any(|item| item.label == "x"),
            "expected `x` in completions at {position:?}"
        );
    }

    Ok(())
}

/// A position past the end of a cell resolves to the end of that cell, not to the start of the
/// next cell.
#[test]
fn hover_past_end_of_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    let empty_cell = builder.add_python_cell("");
    builder.add_python_cell("x = 1\n");
    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(2);

    for position in [Position::new(0, 1), Position::new(1, 0)] {
        let id = server.send_request::<lsp_types::HoverRequest>(lsp_types::HoverParams {
            text_document_position_params: lsp_types::TextDocumentPositionParams {
                text_document: TextDocumentIdentifier {
                    uri: empty_cell.clone(),
                },
                position,
            },
            work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
        });
        let hover = server.await_response::<lsp_types::HoverRequest>(&id);
        assert_eq!(hover, None, "expected no hover at {position:?}");
    }

    Ok(())
}

#[test]
fn document_highlights_are_limited_to_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut notebook = NotebookBuilder::virtual_file("test.ipynb");
    let cell = notebook.add_python_cell(&dedent(
        r"
        value = 1
        value
        ",
    ));
    notebook.add_python_cell("value");
    notebook.open(&mut server);
    server.collect_publish_diagnostic_notifications(2);

    let highlights = server.document_highlights_request(&cell, Position::new(1, 0));
    assert_json_snapshot!(highlights, @r#"
    [
      {
        "range": {
          "start": {
            "line": 1,
            "character": 0
          },
          "end": {
            "line": 1,
            "character": 5
          }
        },
        "kind": 3
      },
      {
        "range": {
          "start": {
            "line": 2,
            "character": 0
          },
          "end": {
            "line": 2,
            "character": 5
          }
        },
        "kind": 2
      }
    ]
    "#);
    Ok(())
}

#[test]
fn hierarchical_document_symbols_are_limited_to_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .enable_hierarchical_document_symbols(true)
        .build()
        .wait_until_workspaces_are_initialized();

    let mut notebook = NotebookBuilder::virtual_file("test.ipynb");
    notebook.add_python_cell("def before(): ...");
    let cell = notebook.add_python_cell(&dedent(
        r"
        class Current:
            def method(self): ...
        ",
    ));
    notebook.add_python_cell("def after(): ...");
    notebook.open(&mut server);
    server.collect_publish_diagnostic_notifications(3);

    let symbols = server.document_symbols_request(&cell);
    assert_json_snapshot!(symbols, @r#"
    [
      {
        "name": "Current",
        "kind": 5,
        "range": {
          "start": {
            "line": 1,
            "character": 0
          },
          "end": {
            "line": 2,
            "character": 25
          }
        },
        "selectionRange": {
          "start": {
            "line": 1,
            "character": 6
          },
          "end": {
            "line": 1,
            "character": 13
          }
        },
        "children": [
          {
            "name": "method",
            "kind": 6,
            "range": {
              "start": {
                "line": 2,
                "character": 4
              },
              "end": {
                "line": 2,
                "character": 25
              }
            },
            "selectionRange": {
              "start": {
                "line": 2,
                "character": 8
              },
              "end": {
                "line": 2,
                "character": 14
              }
            },
            "children": []
          }
        ]
      }
    ]
    "#);
    Ok(())
}

#[test]
fn flat_document_symbols_are_limited_to_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut notebook = NotebookBuilder::virtual_file("test.ipynb");
    notebook.add_python_cell("first = 1");
    let cell = notebook.add_python_cell("\nsecond = 2");
    notebook.open(&mut server);
    server.collect_publish_diagnostic_notifications(2);

    let symbols = server.document_symbols_request(&cell);
    assert_json_snapshot!(symbols, @r#"
    [
      {
        "location": {
          "uri": "vscode-notebook-cell://test.ipynb#1",
          "range": {
            "start": {
              "line": 1,
              "character": 0
            },
            "end": {
              "line": 1,
              "character": 10
            }
          }
        },
        "name": "second",
        "kind": 13
      }
    ]
    "#);
    Ok(())
}

#[test]
fn document_symbols_for_cell_magic_are_empty() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut notebook = NotebookBuilder::virtual_file("test.ipynb");
    notebook.add_python_cell("value = 1");
    let magic = notebook.add_python_cell("%%bash\necho hello");
    notebook.open(&mut server);
    server.collect_publish_diagnostic_notifications(2);

    assert!(server.document_symbols_request(&magic).is_none());
    Ok(())
}

#[test]
fn selection_expands_to_cell_contents() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell("x = 0");
    let cell = builder.add_python_cell("\na = 1 + 1");
    builder.add_python_cell("");
    builder.open(&mut server);
    server.collect_publish_diagnostic_notifications(3);

    let cell_end = Position::new(1, 9);
    let selections = server
        .send_request_await::<lsp_types::SelectionRangeRequest>(lsp_types::SelectionRangeParams {
            text_document: TextDocumentIdentifier { uri: cell },
            positions: vec![cell_end],
            work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
            partial_result_params: lsp_types::PartialResultParams::default(),
        })
        .unwrap();

    // The final `1`
    let literal = &selections[0];
    assert_eq!(literal.range, Range::new(Position::new(1, 8), cell_end));

    // `1 + 1`
    let sum = literal.parent.as_ref().unwrap();
    assert_eq!(sum.range, Range::new(Position::new(1, 4), cell_end));

    // `a = 1 + 1`
    let assignment = sum.parent.as_ref().unwrap();
    assert_eq!(assignment.range, Range::new(Position::new(1, 0), cell_end));

    // `\na = 1 + 1`
    let whole_cell = assignment.parent.as_ref().unwrap();
    assert_eq!(whole_cell.range, Range::new(Position::new(0, 0), cell_end));
    assert!(whole_cell.parent.is_none());

    Ok(())
}

/// A range that ends past the end of a cell covers only that cell, so a request for the first
/// cell's inlay hints doesn't return the hints from the second cell.
#[test]
fn inlay_hints_range_past_end_of_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .enable_inlay_hints(true)
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    let first_cell = builder.add_python_cell("x = 1\n");
    let second_cell = builder.add_python_cell("def f(a: int) -> int:\n    return a\n\ny = f(1)\n");
    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(2);

    let range = Range::new(Position::new(0, 0), Position::new(10, 0));

    // The second cell has hints of its own.
    let second_cell_hints = inlay_hints_for_cell(&mut server, &second_cell, range);
    assert!(!second_cell_hints.is_empty());

    let first_cell_hints = inlay_hints_for_cell(&mut server, &first_cell, range);
    assert_eq!(first_cell_hints, vec![]);

    Ok(())
}

/// Cells that use a cell magic, such as `%%bash`, aren't Python code, so they aren't part of the
/// notebook's Python source. Requests for the cells after them still resolve to the right cell,
/// and requests for the magic cell itself return no Python results.
#[test]
fn cells_after_cell_magic() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder.add_python_cell("y = 'a'\n");
    let magic_cell = builder.add_python_cell("%%bash\necho hi\n");
    let x_cell = builder.add_python_cell("x = 1\n");
    builder.add_python_cell("z = \"zz\"\n");
    builder.open(&mut server);

    server.collect_publish_diagnostic_notifications(4);

    let id = server.send_request::<lsp_types::HoverRequest>(lsp_types::HoverParams {
        text_document_position_params: lsp_types::TextDocumentPositionParams {
            text_document: TextDocumentIdentifier {
                uri: x_cell.clone(),
            },
            position: Position::new(0, 0),
        },
        work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
    });
    let hover = server.await_response::<lsp_types::HoverRequest>(&id);
    assert_json_snapshot!("cells_after_cell_magic_hover", hover);

    let x_cell_tokens = semantic_tokens_full_for_cell(&mut server, &x_cell);
    assert_json_snapshot!("cells_after_cell_magic_tokens", x_cell_tokens);

    let magic_cell_tokens = semantic_tokens_full_for_cell(&mut server, &magic_cell)
        .map_or_default(|tokens| tokens.data);
    assert_eq!(magic_cell_tokens, vec![]);

    Ok(())
}

#[test]
fn undefined_reveal_fix_stays_in_cell() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .build()
        .wait_until_workspaces_are_initialized();

    let mut builder = NotebookBuilder::virtual_file("test.ipynb");
    builder
        .add_python_cell("from __future__ import annotations\nfrom typing import TYPE_CHECKING\n");
    builder.add_python_cell("\"\"\"A cell docstring.\"\"\"\nreveal_type(1)\n");
    builder.open(&mut server);

    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_json_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn invalid_syntax_with_syntax_errors_disabled() -> anyhow::Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(ClientOptions::default().with_show_syntax_errors(false)),
        )?
        .build()
        .wait_until_workspaces_are_initialized();

    server.initialization_result().unwrap();

    let mut builder = NotebookBuilder::virtual_file("src/test.ipynb");

    builder.add_python_cell(
        r#"def foo(
"#,
    );

    builder.add_python_cell(
        r#"x = 1 +
"#,
    );

    builder.open(&mut server);

    let diagnostics = server.collect_publish_diagnostic_notifications(2);

    // We still publish unused-bindings for both cells, even when syntax-error reporting is disabled.
    assert_eq!(diagnostics.len(), 2);
    assert!(
        diagnostics
            .values()
            .flatten()
            .all(|diagnostic| diagnostic.message
                != Message::String("unexpected EOF while parsing".into()))
    );

    Ok(())
}

fn inlay_hints_for_cell(
    server: &mut TestServer,
    cell_uri: &lsp_types::Uri,
    range: Range,
) -> Vec<lsp_types::InlayHint> {
    server
        .send_request_await::<lsp_types::InlayHintRequest>(lsp_types::InlayHintParams {
            text_document: TextDocumentIdentifier {
                uri: cell_uri.clone(),
            },
            range,
            work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
        })
        .unwrap_or_default()
}

fn semantic_tokens_full_for_cell(
    server: &mut TestServer,
    cell_uri: &lsp_types::Uri,
) -> Option<lsp_types::SemanticTokens> {
    let cell1_tokens_req_id =
        server.send_request::<lsp_types::SemanticTokensRequest>(lsp_types::SemanticTokensParams {
            work_done_progress_params: lsp_types::WorkDoneProgressParams::default(),
            partial_result_params: lsp_types::PartialResultParams::default(),
            text_document: lsp_types::TextDocumentIdentifier {
                uri: cell_uri.clone(),
            },
        });

    server.await_response::<lsp_types::SemanticTokensRequest>(&cell1_tokens_req_id)
}

#[derive(Debug)]
pub(crate) struct NotebookBuilder {
    notebook_uri: lsp_types::Uri,
    // The cells: (cell_metadata, content, language_id, version)
    cells: Vec<(lsp_types::NotebookCell, String, String, i32)>,
}

impl NotebookBuilder {
    pub(crate) fn virtual_file(name: &str) -> Self {
        let uri: lsp_types::Uri = format!("vs-code:/{name}").parse().unwrap();
        Self {
            notebook_uri: uri,
            cells: Vec::new(),
        }
    }

    pub(crate) fn add_python_cell(&mut self, content: &str) -> lsp_types::Uri {
        self.add_python_cell_with_version(content, 0)
    }

    pub(crate) fn add_python_cell_with_version(
        &mut self,
        content: &str,
        version: i32,
    ) -> lsp_types::Uri {
        let index = self.cells.len();
        let id = format!(
            "vscode-notebook-cell:/{}#{}",
            self.notebook_uri.path(),
            index
        );

        let uri: lsp_types::Uri = id.parse().unwrap();

        self.cells.push((
            lsp_types::NotebookCell {
                kind: NotebookCellKind::Code,
                document: uri.clone(),
                metadata: None,
                execution_summary: None,
            },
            content.to_string(),
            "python".to_string(),
            version,
        ));

        uri
    }

    pub(crate) fn open(self, server: &mut TestServer) -> lsp_types::Uri {
        server.send_notification::<lsp_types::DidOpenNotebookDocumentNotification>(
            lsp_types::DidOpenNotebookDocumentParams {
                notebook_document: lsp_types::NotebookDocument {
                    uri: self.notebook_uri.clone(),
                    notebook_type: "jupyter-notebook".to_string(),
                    version: 0,
                    metadata: None,
                    cells: self
                        .cells
                        .iter()
                        .map(|(cell, _, _, _)| cell.clone())
                        .collect(),
                },
                cell_text_documents: self
                    .cells
                    .iter()
                    .map(
                        |(cell, content, language_id, version)| lsp_types::TextDocumentItem {
                            uri: cell.document.clone(),
                            language_id: language_id.clone().into(),
                            version: *version,
                            text: content.clone(),
                        },
                    )
                    .collect(),
            },
        );

        self.notebook_uri
    }
}

fn literal_completions(
    server: &mut TestServer,
    cell: &lsp_types::Uri,
    position: Position,
) -> Vec<lsp_types::CompletionItem> {
    let mut items = server.completion_request(cell, position);
    // There are a ton of imports we don't care about in here...
    // The import bit is that an edit is always restricted to the current cell. That means,
    // we can't add `Literal` to the `from typing import TYPE_CHECKING` import in cell 1
    items.retain(|item| item.label.starts_with("Litera"));
    items
}
