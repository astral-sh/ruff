use std::fs;

use anyhow::{Context, Result};
use insta::{assert_json_snapshot, assert_snapshot};
use lsp_types::{
    FileChangeType, FileEvent, MessageType, PublishDiagnosticsNotification, ShowMessageNotification,
};
use serde_json::json;

use crate::{TestServer, TestServerBuilder};

const SOURCE: &str = "value= \"hello\"\n";

#[test]
fn selects_the_correct_workspace_settings_for_multi_root_workspaces() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_workspace("external/Y")?
        .with_file(
            "systemtests/pyproject.toml",
            r#"
[tool.ruff.lint]
ignore = ["F401"]
"#,
        )?
        .with_file("systemtests/tests/common/fakes/wus.py", "import os\n")?
        .with_file("external/Y/wus.py", "import os\n")?
        .build();

    server.open_text_document("systemtests/tests/common/fakes/wus.py", "import os\n", 1);
    server.open_text_document("external/Y/wus.py", "import os\n", 1);

    let diagnostics =
        server.document_diagnostic_request("systemtests/tests/common/fakes/wus.py", None);
    let external_diagnostics = server.document_diagnostic_request("external/Y/wus.py", None);

    assert_json_snapshot!(
        diagnostics,
        @r#"
    {
      "items": [],
      "kind": "full"
    }
    "#
    );

    assert_json_snapshot!(
        external_diagnostics,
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
          "code": "F401",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/unused-import"
          },
          "source": "Ruff",
          "message": "`os` imported but unused\n\nhelp: Remove unused import: `os`",
          "tags": [
            1
          ],
          "data": {
            "code": "F401",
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
              "newText": "  # noqa: F401\n",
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
fn nested_workspace_root_is_not_excluded_by_an_ancestor() -> Result<()> {
    let mut server = nested_workspace_server(&["sub"], WorkspaceExclusion::Exclude)?;

    assert_snapshot!(
        open_and_format(&mut server, "sub/test.py", SOURCE)
            .context("nested workspace should be formatted")?,
        @"value = 'hello'"
    );
    // Explicitly opening `sub` does not override its own exclusion of `foo`.
    assert!(open_and_format(&mut server, "sub/foo/test.py", SOURCE).is_none());

    Ok(())
}

#[test]
fn nested_workspace_root_is_not_excluded_by_an_ancestor_in_a_multi_root_workspace() -> Result<()> {
    const ISSUE_SOURCE: &str = r#"print("This line is long enough to wrap.")
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_workspace("sub")?
        .with_file(
            ".ruff.toml",
            r#"target-version = "py312"
line-length = 40

extend-exclude = [
    "sub",
]
"#,
        )?
        .with_file(
            "sub/.ruff.toml",
            r#"target-version = "py312"
line-length = 40

extend-exclude = [
    "foo",
]
"#,
        )?
        .with_file("test.py", ISSUE_SOURCE)?
        .with_file("sub/test.py", ISSUE_SOURCE)?
        .with_file("sub/foo/test.py", ISSUE_SOURCE)?
        .build();

    assert_snapshot!(
        open_and_format(&mut server, "test.py", ISSUE_SOURCE)
            .context("parent workspace should be formatted")?,
        @r#"
    print(
        "This line is long enough to wrap."
    )
    "#
    );
    assert_snapshot!(
        open_and_format(&mut server, "sub/test.py", ISSUE_SOURCE)
            .context("nested workspace should be formatted")?,
        @r#"
    print(
        "This line is long enough to wrap."
    )
    "#
    );
    assert!(open_and_format(&mut server, "sub/foo/test.py", ISSUE_SOURCE).is_none());

    Ok(())
}

#[test]
fn nested_workspace_remains_excluded_without_explicit_registration() -> Result<()> {
    let mut server = nested_workspace_server(&["."], WorkspaceExclusion::ExtendExclude)?;

    assert!(open_and_format(&mut server, "sub/test.py", SOURCE).is_none());
    assert!(open_and_format(&mut server, "sub/foo/test.py", SOURCE).is_none());

    Ok(())
}

#[test]
fn unrelated_file_outside_workspace_uses_fallback_configuration() -> Result<()> {
    let mut server = nested_workspace_server(&["sub"], WorkspaceExclusion::ExtendExclude)?;

    assert_snapshot!(
        open_and_format(&mut server, "unrelated/test.py", SOURCE)
            .context("unrelated file should use fallback formatting")?,
        @r#"value = "hello""#
    );

    Ok(())
}

#[test]
fn single_file_mode_does_not_index_nested_configuration() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_file("nested/.ruff.toml", "[format]\nquote-style = \"single\"\n")?
        .with_file("nested/test.py", SOURCE)?
        .with_file("unrelated/test.py", SOURCE)?
        .build();

    assert_snapshot!(
        open_and_format(&mut server, "nested/test.py", SOURCE)
            .context("nested file should use fallback formatting")?,
        @r#"value = "hello""#
    );
    assert_snapshot!(
        open_and_format(&mut server, "unrelated/test.py", SOURCE)
            .context("unrelated file should use fallback formatting")?,
        @r#"value = "hello""#
    );

    Ok(())
}

const QUOTE_SOURCE: &str = "value= ['a',\"b\"]\n";
const SINGLE_QUOTES: &str = "value = ['a', 'b']";
const DOUBLE_QUOTES: &str = "value = [\"a\", \"b\"]";
const PRESERVE_QUOTES: &str = "value = ['a', \"b\"]";

#[test]
fn config_reload_keeps_last_valid_settings_until_recovery_or_deletion() -> Result<()> {
    let mut server = config_reload_builder()?
        .with_workspace(".")?
        .with_file(
            "pyproject.toml",
            "[tool.ruff.format]\nquote-style = 'single'\n",
        )?
        .build();
    server.open_text_document("test.py", QUOTE_SOURCE, 1);
    assert_config_reload(&mut server, "test.py", SINGLE_QUOTES, 0)?;

    save_config(
        &mut server,
        "pyproject.toml",
        "[tool.ruff",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "test.py", SINGLE_QUOTES, 1)?;

    save_config(
        &mut server,
        "pyproject.toml",
        "[tool.ruff.format",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "test.py", SINGLE_QUOTES, 0)?;

    save_config(
        &mut server,
        "pyproject.toml",
        "[tool.ruff.format]\nquote-style = 'preserve'\n",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "test.py", PRESERVE_QUOTES, 0)?;

    // This file parses but its configuration fails to resolve.
    save_config(
        &mut server,
        "pyproject.toml",
        "[tool.ruff]\nextend = 'missing.toml'\n",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "test.py", PRESERVE_QUOTES, 1)?;

    delete_config(&mut server, "pyproject.toml")?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 0)?;

    Ok(())
}

#[test]
fn config_reload_deduplicates_initial_error_until_deleted() -> Result<()> {
    let mut server = config_reload_builder()?
        .with_workspace(".")?
        .with_file("pyproject.toml", "[tool.ruff")?
        .build();
    server.open_text_document("test.py", QUOTE_SOURCE, 1);
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 1)?;

    save_config(
        &mut server,
        "pyproject.toml",
        "[tool.ruff.format",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 0)?;

    delete_config(&mut server, "pyproject.toml")?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 0)?;

    save_config(
        &mut server,
        "pyproject.toml",
        "[tool.ruff",
        FileChangeType::Created,
    )?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 1)?;

    Ok(())
}

#[test]
fn config_reload_updates_other_directories_while_a_child_is_invalid() -> Result<()> {
    let mut server = config_reload_builder()?
        .with_workspace(".")?
        .with_file("ruff.toml", "[format]\nquote-style = 'preserve'\n")?
        .with_file("child/ruff.toml", "[format]\nquote-style = 'single'\n")?
        .build();
    server.open_text_document("test.py", QUOTE_SOURCE, 1);
    server.open_text_document("child/test.py", QUOTE_SOURCE, 1);
    assert_config_reload(&mut server, "test.py", PRESERVE_QUOTES, 0)?;
    assert_config_reload(&mut server, "child/test.py", SINGLE_QUOTES, 0)?;

    save_config(
        &mut server,
        "child/ruff.toml",
        "[format",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "child/test.py", SINGLE_QUOTES, 1)?;
    assert_config_reload(&mut server, "test.py", PRESERVE_QUOTES, 0)?;

    save_config(
        &mut server,
        "ruff.toml",
        "[format]\nquote-style = 'double'\n",
        FileChangeType::Changed,
    )?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 0)?;
    assert_config_reload(&mut server, "child/test.py", SINGLE_QUOTES, 0)?;

    save_config(&mut server, "ruff.toml", "[format", FileChangeType::Changed)?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 1)?;
    assert_config_reload(&mut server, "child/test.py", SINGLE_QUOTES, 0)?;

    save_config(
        &mut server,
        "new-child/ruff.toml",
        "[format]\nquote-style = 'preserve'\n",
        FileChangeType::Created,
    )?;
    server.open_text_document("new-child/test.py", QUOTE_SOURCE, 1);
    assert_config_reload(&mut server, "new-child/test.py", PRESERVE_QUOTES, 0)?;

    // Deleting a valid child configuration exposes the retained parent settings.
    delete_config(&mut server, "new-child/ruff.toml")?;
    assert_config_reload(&mut server, "new-child/test.py", DOUBLE_QUOTES, 0)?;

    Ok(())
}

#[test]
fn config_reload_retains_ancestor_until_removed() -> Result<()> {
    let mut server = config_reload_builder()?
        .with_workspace("child")?
        .with_file("ruff.toml", "[format]\nquote-style = 'single'\n")?
        .build();
    server.open_text_document("child/test.py", QUOTE_SOURCE, 1);
    assert_config_reload(&mut server, "child/test.py", SINGLE_QUOTES, 0)?;

    save_config(&mut server, "ruff.toml", "[format", FileChangeType::Changed)?;
    assert_config_reload(&mut server, "child/test.py", SINGLE_QUOTES, 1)?;

    delete_config(&mut server, "ruff.toml")?;
    assert_config_reload(&mut server, "child/test.py", DOUBLE_QUOTES, 0)?;

    Ok(())
}

#[test]
fn config_reload_drops_deleted_settings_when_a_replacement_is_invalid() -> Result<()> {
    let mut server = config_reload_builder()?
        .with_workspace(".")?
        .with_file("ruff.toml", "[format]\nquote-style = 'single'\n")?
        .build();
    server.open_text_document("test.py", QUOTE_SOURCE, 1);
    assert_config_reload(&mut server, "test.py", SINGLE_QUOTES, 0)?;

    server.write_file(".ruff.toml", "[format")?;
    server.did_change_watched_files(vec![
        FileEvent {
            uri: "untitled:pyproject.toml".parse()?,
            kind: FileChangeType::Changed,
        },
        FileEvent {
            uri: server.file_uri(".ruff.toml"),
            kind: FileChangeType::Created,
        },
    ]);
    assert_config_reload(&mut server, "test.py", SINGLE_QUOTES, 1)?;

    delete_config(&mut server, "ruff.toml")?;
    assert_config_reload(&mut server, "test.py", DOUBLE_QUOTES, 0)?;

    Ok(())
}

fn config_reload_builder() -> Result<TestServerBuilder> {
    // Pin the fallback quote style and keep reload diagnostics empty.
    Ok(
        TestServerBuilder::new()?.with_initialization_options(json!({
            "configuration": {"format": {"quote-style": "double"}},
            "configurationPreference": "filesystemFirst",
            "lint": {"enable": false},
        })),
    )
}

fn save_config(
    server: &mut TestServer,
    path: &str,
    contents: &str,
    kind: FileChangeType,
) -> Result<()> {
    server.write_file(path, contents)?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri(path),
        kind,
    }]);
    Ok(())
}

fn delete_config(server: &mut TestServer, path: &str) -> Result<()> {
    fs::remove_file(server.file_path(path))?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri(path),
        kind: FileChangeType::Deleted,
    }]);
    Ok(())
}

#[track_caller]
fn assert_config_reload(
    server: &mut TestServer,
    path: &str,
    expected: &str,
    errors: usize,
) -> Result<()> {
    // The formatting response arrives after the synchronous reload and any popup from it.
    let edits = server
        .format_request(path)
        .context("Expected formatting edits")?;
    assert_eq!(edits.len(), 1, "{path}");
    while let Some(params) = server.take_notification::<PublishDiagnosticsNotification>()? {
        assert!(params.diagnostics.is_empty());
    }
    let mut messages = Vec::new();
    while let Some(message) = server.take_notification::<ShowMessageNotification>()? {
        assert_eq!(message.kind, MessageType::Error);
        assert!(
            message
                .message
                .starts_with("Error while resolving settings")
        );
        messages.push(message);
    }
    assert_eq!(messages.len(), errors, "{messages:?}");
    assert_eq!(edits[0].new_text.trim_end(), expected, "{path}");
    Ok(())
}

#[derive(Clone, Copy)]
enum WorkspaceExclusion {
    Exclude,
    ExtendExclude,
}

/// Creates a test server for the following temporary workspace:
///
/// ```text
/// <temp_dir>/
/// ├── .ruff.toml              # exclude or extend-exclude = ["sub"]
/// ├── test.py
/// ├── sub/
/// │   ├── .ruff.toml          # extend-exclude = ["foo"]
/// │   │                       # format.quote-style = "single"
/// │   ├── test.py
/// │   └── foo/
/// │       └── test.py
/// └── unrelated/
///     └── test.py
/// ```
fn nested_workspace_server(
    workspaces: &[&str],
    exclusion: WorkspaceExclusion,
) -> Result<TestServer> {
    let mut builder = TestServerBuilder::new()?;
    for workspace in workspaces {
        builder = builder.with_workspace(workspace)?;
    }

    let server = builder
        .with_file(
            ".ruff.toml",
            match exclusion {
                WorkspaceExclusion::Exclude => "exclude = [\"sub\"]\n",
                WorkspaceExclusion::ExtendExclude => "extend-exclude = [\"sub\"]\n",
            },
        )?
        .with_file(
            "sub/.ruff.toml",
            "extend-exclude = [\"foo\"]\n[format]\nquote-style = \"single\"\n",
        )?
        .with_file("test.py", SOURCE)?
        .with_file("sub/test.py", SOURCE)?
        .with_file("sub/foo/test.py", SOURCE)?
        .with_file("unrelated/test.py", SOURCE)?
        .build();

    Ok(server)
}

fn open_and_format(server: &mut TestServer, path: &str, source: &str) -> Option<String> {
    server.open_text_document(path, source, 1);
    server
        .format_request(path)
        .and_then(|edits| edits.into_iter().next())
        .map(|edit| edit.new_text)
}

#[test]
fn unavailable_document_diagnostic_returns_empty_response() -> Result<()> {
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    let diagnostics = server.document_diagnostic_request("not-open.py", None);

    assert_json_snapshot!(
        diagnostics,
        @r#"
    {
      "items": [],
      "kind": "full"
    }
    "#
    );

    Ok(())
}
