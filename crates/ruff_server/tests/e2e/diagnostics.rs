use anyhow::Result;
use insta::assert_json_snapshot;
use lsp_types::{
    DocumentDiagnosticReport, TextDocumentContentChangeEvent,
    TextDocumentContentChangeWholeDocument,
};
use ruff_python_trivia::textwrap::dedent;

use crate::{TestServer, TestServerBuilder};

#[test]
fn text_document_close_clears_diagnostics() -> Result<()> {
    text_document_close_clears_diagnostics_with_pull_diagnostics(true)
}

#[test]
fn text_document_close_clears_diagnostics_without_pull_diagnostics() -> Result<()> {
    text_document_close_clears_diagnostics_with_pull_diagnostics(false)
}

fn text_document_close_clears_diagnostics_with_pull_diagnostics(
    pull_diagnostics: bool,
) -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", "[tool.ruff.lint]\nselect = [\"F401\"]\n")?
        .enable_pull_diagnostics(pull_diagnostics)
        .build();

    server.open_text_document("test.py", "import os\n", 1);

    if !pull_diagnostics {
        let diagnostics = server.collect_publish_diagnostic_notifications(1);
        assert_eq!(diagnostics[&server.file_uri("test.py")].len(), 1);
    }

    server.close_text_document("test.py");

    let cleared = server.collect_publish_diagnostic_notifications(1);
    assert!(
        cleared
            .get(&server.file_uri("test.py"))
            .expect("closed document should receive a diagnostics notification")
            .is_empty(),
        "diagnostics should be cleared when a text document is closed"
    );

    Ok(())
}

#[test]
fn invalid_script_configuration_blocks_edits() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_server_preview(true)
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # tool.ruff.line-length = 'wide'
            # ///
            import os
            x= 1
            ",
        ),
        1,
    );
    let diagnostics = server.document_diagnostic_request("script.py", None);
    assert_json_snapshot!(diagnostics, @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 2,
              "character": 26
            },
            "end": {
              "line": 2,
              "character": 32
            }
          },
          "severity": 1,
          "code": "invalid-script-metadata",
          "source": "Ruff",
          "message": "invalid type: string \"wide\", expected i64",
          "tags": []
        }
      ],
      "kind": "full"
    }
    "#);
    assert_json_snapshot!(server.code_action_request("script.py", vec![]), @"[]");
    assert_json_snapshot!(server.format_request("script.py"), @"null");
    Ok(())
}

#[test]
fn inline_script_preserves_project_exclusions() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_server_preview(true)
        .with_file("ruff.toml", "exclude = ['script.py']")?
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # [tool.ruff]
            # ///
            import os
            ",
        ),
        1,
    );
    assert_json_snapshot!(server.document_diagnostic_request("script.py", None), @r#"
    {
      "items": [],
      "kind": "full"
    }
    "#);
    Ok(())
}

#[test]
fn inline_script_configuration_in_open_document() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("ruff.toml", "lint.ignore = ['F401']")?
        .with_server_preview(true)
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # [tool.ruff]
            # ///
            import os
            ",
        ),
        1,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @r#"
    [
      "unused-import"
    ]
    "#);

    server.change_text_document(
        "script.py",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "import os".into(),
                },
            ),
        ],
        2,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @"[]");
    Ok(())
}

#[test]
fn script_diagnostic_names_use_project_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("ruff.toml", "preview = true")?
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # [tool.ruff]
            # ///
            import os
            ",
        ),
        1,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @r#"
    [
      "unused-import"
    ]
    "#);
    Ok(())
}

#[test]
fn script_requires_python_in_open_document() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file(
            "ruff.toml",
            dedent(
                r"
                preview = true
                per-file-target-version = { 'script.py' = 'py39' }
                lint.select = ['UP045']
                ",
            ),
        )?
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # requires-python = '>=3.10'
            # ///
            from typing import Optional
            x: Optional[int]
            ",
        ),
        1,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @r#"
    [
      "non-pep604-annotation-optional"
    ]
    "#);
    Ok(())
}

fn script_diagnostic_codes(server: &mut TestServer) -> Result<Vec<Option<lsp_types::Code>>> {
    let DocumentDiagnosticReport::RelatedFullDocumentDiagnosticReport(report) =
        server.document_diagnostic_request("script.py", None)
    else {
        anyhow::bail!("expected a full diagnostic report");
    };
    Ok(report
        .full_document_diagnostic_report
        .items
        .into_iter()
        .map(|diagnostic| diagnostic.code)
        .collect())
}

#[test]
fn uses_human_readable_names_in_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", "tool.ruff.preview = true")?
        .build();

    server.open_text_document("test.py", "import os\n", 1);

    let diagnostics = server.document_diagnostic_request("test.py", None);

    assert_json_snapshot!(
        diagnostics,
        @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 0,
              "character": 7
            },
            "end": {
              "line": 0,
              "character": 9
            }
          },
          "severity": 2,
          "code": "unused-import",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/unused-import"
          },
          "source": "Ruff",
          "message": "`os` imported but unused\n\nhelp: Remove unused import: `os`",
          "tags": [
            1
          ],
          "data": {
            "code": "unused-import",
            "edits": [
              {
                "newText": "",
                "range": {
                  "end": {
                    "character": 0,
                    "line": 1
                  },
                  "start": {
                    "character": 0,
                    "line": 0
                  }
                }
              }
            ],
            "is_preferred": true,
            "noqa_edit": {
              "newText": "  # ruff: ignore[unused-import]\n",
              "range": {
                "end": {
                  "character": 0,
                  "line": 1
                },
                "start": {
                  "character": 9,
                  "line": 0
                }
              }
            },
            "title": "Remove unused import: `os`"
          }
        }
      ],
      "kind": "full"
    }
    "#
    );

    Ok(())
}

#[test]
fn toml_diagnostics() -> Result<()> {
    let source = r#"
[lint]
preview = true
select = ["rule-codes-in-selectors"]
extend-select = ["F401"]
"#;
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("ruff.toml", source)?
        .build();

    server.open_text_document_with_language_id("ruff.toml", "toml", source, 1);

    let diagnostics = server.document_diagnostic_request("ruff.toml", None);

    assert_json_snapshot!(diagnostics, @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 4,
              "character": 18
            },
            "end": {
              "line": 4,
              "character": 22
            }
          },
          "severity": 2,
          "code": "rule-codes-in-selectors",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/rule-codes-in-selectors"
          },
          "source": "Ruff",
          "message": "Rule code used instead of name in `lint.extend-select`\n\nhelp: Replace rule code with `unused-import`",
          "tags": [],
          "data": {
            "code": "rule-codes-in-selectors",
            "edits": [
              {
                "newText": "unused-import",
                "range": {
                  "end": {
                    "character": 22,
                    "line": 4
                  },
                  "start": {
                    "character": 18,
                    "line": 4
                  }
                }
              }
            ],
            "is_preferred": true,
            "noqa_edit": null,
            "title": "Replace rule code with `unused-import`"
          }
        }
      ],
      "kind": "full"
    }
    "#);

    Ok(())
}

#[test]
fn invalid_pyproject_toml_diagnostic() -> Result<()> {
    let source = "[project]\nname = 1\n";
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    server.open_text_document_with_language_id("pyproject.toml", "toml", source, 1);

    let diagnostics = server.document_diagnostic_request("pyproject.toml", None);

    assert_json_snapshot!(diagnostics, @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 1,
              "character": 7
            },
            "end": {
              "line": 1,
              "character": 8
            }
          },
          "severity": 2,
          "code": "RUF200",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/invalid-pyproject-toml"
          },
          "source": "Ruff",
          "message": "Failed to parse pyproject.toml: invalid type: integer `1`, expected a string",
          "tags": []
        }
      ],
      "kind": "full"
    }
    "#);

    Ok(())
}
