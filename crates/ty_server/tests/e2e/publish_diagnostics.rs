use std::collections::BTreeMap;
use std::time::Duration;

use anyhow::{Context, Result};
use lsp_types::{
    DidOpenTextDocumentNotification, DidOpenTextDocumentParams, FileChangeType, FileEvent,
    LanguageKind, Message, Position, PublishDiagnosticsNotification, Range,
    TextDocumentContentChangePartial, TextDocumentContentChangeWholeDocument, TextDocumentItem,
    Uri,
};
use ruff_db::system::{SystemPath, SystemVirtualPath};
use ruff_python_trivia::textwrap::dedent;
use ty_server::ClientOptions;

use crate::notebook::NotebookBuilder;
use crate::{TestServer, TestServerBuilder};

#[test]
fn on_did_open() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn opening_another_document_preserves_both_diagnostic_reports() -> Result<()> {
    let foo = SystemPath::new("src/foo.py");
    let bar = SystemPath::new("src/bar.py");
    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new("src"), None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    // Opening bar can cancel the check for foo even though foo hasn't changed.
    server.open_text_document(foo, "x: str = 1", 1);
    server.open_text_document(bar, "y: str = 2", 3);

    let reports = collect_publish_diagnostic_notifications_with_versions(&mut server, 2);
    for (path, version) in [(foo, 1), (bar, 3)] {
        let report = &reports[&server.file_uri(path)];
        assert_eq!(report.version, Some(version));
        assert_eq!(report.diagnostics.len(), 1);
    }
    Ok(())
}

#[test]
fn rapid_edits_publish_the_latest_diagnostics_for_each_document() -> Result<()> {
    let foo = SystemPath::new("src/foo.py");
    let bar = SystemPath::new("src/bar.py");
    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new("src"), None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, "x: str = 1", 1);
    server.open_text_document(bar, "y: int = 2", 1);
    for (path, version, text) in [
        (foo, 2, "x: str = 2"),
        (bar, 2, "y: str = 2"),
        (foo, 3, "x: int = 2"),
    ] {
        let change = TextDocumentContentChangeWholeDocument { text: text.into() };
        server.change_text_document(path, vec![change.into()], version);
    }

    // Earlier versions may finish before the next edit reaches the server.
    let mut pending = BTreeMap::from([
        (server.file_uri(foo), (3, 0)),
        (server.file_uri(bar), (2, 1)),
    ]);
    while !pending.is_empty() {
        let report = server.await_notification::<PublishDiagnosticsNotification>();
        let (latest, count) = pending[&report.uri];
        let version = report.version.context("Expected versioned diagnostics")?;
        assert!(version <= latest);
        if version == latest {
            assert_eq!(report.diagnostics.len(), count);
            pending.remove(&report.uri);
        }
    }
    Ok(())
}

#[test]
fn reopening_with_the_same_version_publishes_new_diagnostics_after_clear() -> Result<()> {
    let foo = SystemPath::new("src/foo.py");
    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new("src"), None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, "x: str = 1", 1);
    server.close_text_document(foo);
    server.open_text_document(foo, "x: int = 1", 1);

    let mut cleared = server.await_notification::<PublishDiagnosticsNotification>();
    if cleared.version == Some(1) {
        assert_eq!(cleared.diagnostics.len(), 1);
        cleared = server.await_notification::<PublishDiagnosticsNotification>();
    }
    assert_eq!(cleared.version, None);
    assert!(cleared.diagnostics.is_empty());

    let reopened = server.await_notification::<PublishDiagnosticsNotification>();
    assert_eq!(reopened.version, Some(1));
    assert!(reopened.diagnostics.is_empty());
    Ok(())
}

#[test]
fn full_diagnostic_output() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .with_full_diagnostic_output()
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

/// Tests that we get diagnostics for a file that is NOT saved to
/// disk when using `OpenFilesOnly` diagnostic mode.
#[test]
fn on_did_open_non_existing_file_open_files_only() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(
            workspace_root,
            Some(
                ClientOptions::default()
                    .with_diagnostic_mode(ty_server::DiagnosticMode::OpenFilesOnly),
            ),
        )?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

/// Tests that we get diagnostics for a file that is NOT saved to disk when
/// using `Workspace` diagnostic mode.
///
/// Basically, ty currently doesn't know whether a `file://...` path refers
/// to a file that doesn't exist or not. To work around that, we always check
/// the open file set for whether we should "check" a file or not.
#[test]
fn on_did_open_non_existing_file_workspace_with_file_uri() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(
            workspace_root,
            Some(
                ClientOptions::default().with_diagnostic_mode(ty_server::DiagnosticMode::Workspace),
            ),
        )?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

/// Like `on_did_open_non_existing_file_workspace_with_file_uri`, but uses
/// a `untitled://...` URI instead of `file://...`.
///
/// Notably, this makes diagnostics for opened files that aren't saved to
/// disk yet work without needing to check the open file set explicitly. It's
/// because ty follows the LSP protocol convention that URIs to files that
/// _don't_ use the `file` scheme refer to documents that aren't saved to disk
/// yet. So ty correctly detects this as a virtual file and returns diagnostics
/// for it.
///
/// Ref: <https://github.com/astral-sh/ruff/issues/15392>
/// Ref: <https://github.com/neovim/neovim/issues/21276>
/// Ref: <https://github.com/microsoft/language-server-protocol/issues/1030>
#[test]
fn on_did_open_non_existing_file_workspace_with_untitled_uri() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemVirtualPath::new("untitled:foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(
            workspace_root,
            Some(
                ClientOptions::default().with_diagnostic_mode(ty_server::DiagnosticMode::Workspace),
            ),
        )?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_virtual_text_document(foo, foo_content, 1)?;
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn workspace_publishes_settings_diagnostics_without_pull_support() -> Result<()> {
    let manifest = SystemPath::new("src/pyproject.toml");
    let pyproject = dedent(
        r#"
        [tool.ty.rules]
        unknown-rule = "warn"
        "#,
    );
    let mut server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(
                ClientOptions::default().with_diagnostic_mode(ty_server::DiagnosticMode::Workspace),
            ),
        )?
        .with_file(manifest, pyproject)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    let initial = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_json_snapshot!(initial, @r#"
    {
      "uri": "file://<temp_dir>/src/pyproject.toml",
      "diagnostics": [
        {
          "range": {
            "start": {
              "line": 2,
              "character": 0
            },
            "end": {
              "line": 2,
              "character": 12
            }
          },
          "severity": 2,
          "code": "unknown-rule",
          "source": "ty",
          "message": "Unknown rule `unknown-rule`. Did you mean `unknown-argument`?"
        }
      ]
    }
    "#);

    // We used to push the unknown-rule warning at startup, then skip the notification
    // that clears it once workspace mode took effect.
    server.write_file(manifest, "[tool.ty.rules]")?;
    server.did_change_watched_file(manifest, FileChangeType::Changed);
    let cleared = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_json_snapshot!(cleared, @r#"
    {
      "uri": "file://<temp_dir>/src/pyproject.toml",
      "diagnostics": []
    }
    "#);

    Ok(())
}

#[test]
fn no_settings_diagnostics_at_startup_when_diagnostics_are_off() -> Result<()> {
    let pyproject = dedent(
        r#"
        [tool.ty.rules]
        unknown-rule = "warn"
        "#,
    );
    let server = TestServerBuilder::new()?
        .with_workspace(
            SystemPath::new("src"),
            Some(ClientOptions::default().with_diagnostic_mode(ty_server::DiagnosticMode::Off)),
        )?
        .with_file("src/pyproject.toml", pyproject)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    // We used to push the unknown-rule warning for pyproject.toml before applying
    // the diagnostic mode. Dropping the server checks for unexpected notifications.
    drop(server);

    Ok(())
}

#[test]
fn on_did_open_diagnostics_off() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(
            workspace_root,
            Some(ClientOptions::default().with_diagnostic_mode(ty_server::DiagnosticMode::Off)),
        )?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server
        .try_await_notification::<PublishDiagnosticsNotification>(Some(Duration::from_millis(100)));

    assert!(
        diagnostics.is_err(),
        "Server should not send a publish diagnostics notification when diagnostics are off"
    );

    Ok(())
}

#[test]
fn on_did_change() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let _ = server.await_notification::<PublishDiagnosticsNotification>();

    let changes = vec![
        lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
            TextDocumentContentChangeWholeDocument {
                text: "def foo() -> int: return 42".to_string(),
            },
        ),
    ];

    server.change_text_document(foo, changes, 2);

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    assert_eq!(diagnostics.version, Some(2));

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_open_invalid_script_reports_only_configuration_diagnostics() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let script = SystemPath::new("src/script.py");
    let content = r#"# /// script
# requires-python =
# ///

def function():
    unused = 1
    return missing
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(script, content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(script, content, 1);

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_change_invalid_script_metadata_restores_semantic_diagnostics() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let script = SystemPath::new("src/script.py");
    let invalid = r#"# /// script
# requires-python =
# ///

missing
"#;
    let valid = r#"# /// script
# requires-python = ">=3.12"
# ///

missing
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(script, invalid)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(script, invalid, 1);
    let initial = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(initial);

    server.change_text_document(
        script,
        vec![
            lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: valid.to_string(),
                },
            ),
        ],
        2,
    );

    let updated = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(updated);

    Ok(())
}

#[test]
fn on_did_change_script_python_requirement() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let script = SystemPath::new("src/script.py");
    let initial = r#"# /// script
# requires-python = ">=3.12"
# ///

PythonFinalizationError
"#;
    let updated = r#"# /// script
# requires-python = ">=3.13"
# ///

PythonFinalizationError
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(script, initial)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(script, initial, 1);
    let initial_diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(initial_diagnostics);

    server.change_text_document(
        script,
        vec![
            lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: updated.to_string(),
                },
            ),
        ],
        2,
    );

    let updated_diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(updated_diagnostics, @r#"
    PublishDiagnosticsParams {
        uri: Url {
            scheme: "file",
            cannot_be_a_base: false,
            username: "",
            password: None,
            host: None,
            port: None,
            path: "<temp_dir>/src/script.py",
            query: None,
            fragment: None,
        },
        version: Some(
            2,
        ),
        diagnostics: [],
    }
    "#);

    Ok(())
}

#[test]
fn on_did_open_virtual_script_reports_invalid_metadata() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let script = SystemVirtualPath::new("untitled:script.py");
    let content = r#"# /// script
# requires-python =
# ///

missing
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_virtual_text_document(script, content, 1)?;

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_open_virtual_script_uses_its_python_requirement() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let script = SystemVirtualPath::new("untitled:script.py");
    let content = r#"# /// script
# requires-python = ">=3.13"
# ///

PythonFinalizationError
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_virtual_text_document(script, content, 1)?;

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics, @r#"
    PublishDiagnosticsParams {
        uri: Url {
            scheme: "untitled",
            cannot_be_a_base: true,
            username: "",
            password: None,
            host: None,
            port: None,
            path: "script.py",
            query: None,
            fragment: None,
        },
        version: Some(
            1,
        ),
        diagnostics: [],
    }
    "#);

    Ok(())
}

#[test]
fn on_did_open_virtual_script_reports_inline_configuration_diagnostics() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let script = SystemVirtualPath::new("untitled:script.py");
    let content = r#"# /// script
# [tool.ty.rules]
# unknown-rule = "warn"
# ///
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_virtual_text_document(script, content, 1)?;

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_save_publishes_open_file_documents() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let lib = SystemPath::new("src/lib.py");
    let main = SystemPath::new("src/main.py");

    let lib_content = "x: str = ''\n";
    let main_content = "\
from typing import assert_type
from lib import x

assert_type(x, str)
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(lib, lib_content)?
        .with_file(main, main_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(lib, lib_content, 1);
    server.await_notification::<PublishDiagnosticsNotification>();

    server.open_text_document(main, main_content, 1);
    server.await_notification::<PublishDiagnosticsNotification>();

    let mut notebook = NotebookBuilder::virtual_file("src/notebook.ipynb");
    let notebook_import = notebook.add_python_cell("from lib import x\n");
    let notebook_main_content = "\
from typing import assert_type

assert_type(x, str)
";
    let notebook_main = notebook.add_python_cell_with_version(notebook_main_content, 1);
    notebook.open(&mut server);
    // Opening the notebook publishes diagnostics for both notebook cells:
    // `src/notebook.ipynb#0` and `src/notebook.ipynb#1`.
    server.collect_publish_diagnostic_notifications(2);

    server.change_text_document(
        lib,
        vec![
            lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "x: int = 1\n".to_string(),
                },
            ),
        ],
        2,
    );
    // Drain the diagnostics for `src/lib.py` triggered by `textDocument/didChange`
    // before asserting on the diagnostics triggered by `textDocument/didSave`.
    server.await_notification::<PublishDiagnosticsNotification>();

    server.save_text_document(lib);

    // Saving `src/lib.py` publishes four diagnostic notifications:
    // - one for `src/lib.py`,
    // - one for `src/main.py`, and
    // - two for `src/notebook.ipynb`, one per notebook cell (`#0` and `#1`).
    let diagnostics = collect_publish_diagnostic_notifications_with_versions(&mut server, 4);
    assert_eq!(diagnostics[&notebook_import].version, Some(0));
    assert_eq!(diagnostics[&notebook_main].version, Some(1));
    let diagnostics = diagnostics
        .into_iter()
        .map(|(uri, diagnostics)| (uri, diagnostics.diagnostics))
        .collect::<BTreeMap<_, _>>();
    insta::assert_json_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_change_invalid_tuple_assignment_target_does_not_panic() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
something, somethingelse = (1, 2)
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let _ = server.await_notification::<PublishDiagnosticsNotification>();

    server.change_text_document(
        foo,
        vec![
            lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangePartial(
                TextDocumentContentChangePartial {
                    range: Range::new(Position::new(0, 11), Position::new(0, 24)),
                    text: "not".to_string(),
                    ..Default::default()
                },
            ),
        ],
        2,
    );

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    assert_eq!(diagnostics.version, Some(2));

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_change_nested_invalid_tuple_assignment_target_does_not_panic() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
something, somethingelse = (1, 2)
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let _ = server.await_notification::<PublishDiagnosticsNotification>();

    server.change_text_document(
        foo,
        vec![
            lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangePartial(
                TextDocumentContentChangePartial {
                    range: Range::new(Position::new(0, 11), Position::new(0, 24)),
                    text: "not x".to_string(),
                    ..Default::default()
                },
            ),
        ],
        2,
    );

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    assert_eq!(diagnostics.version, Some(2));

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_change_diagnostics_off() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(
            workspace_root,
            Some(ClientOptions::default().with_diagnostic_mode(ty_server::DiagnosticMode::Off)),
        )?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);

    let changes = vec![
        lsp_types::TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
            TextDocumentContentChangeWholeDocument {
                text: "def foo() -> int: return 42".to_string(),
            },
        ),
    ];

    server.change_text_document(foo, changes, 2);

    let diagnostics = server
        .try_await_notification::<PublishDiagnosticsNotification>(Some(Duration::from_millis(100)));

    assert!(
        diagnostics.is_err(),
        "Server should not send a publish diagnostics notification when diagnostics are off"
    );

    Ok(())
}

#[test]
fn message_without_related_information_support() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = r#"
from typing import assert_type

assert_type("test", list[str])
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn message_with_related_information_support() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = r#"
from typing import assert_type

assert_type("test", list[str])
"#;

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, foo_content)?
        .enable_diagnostic_related_information(true)
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_change_watched_files() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    print(a)
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, "")?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    let foo = server.file_path(foo);
    let foo_uri = server.file_uri(&foo);

    server.open_text_document(&foo, "", 1);

    let _open_diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    let mut notebook = NotebookBuilder::virtual_file("src/notebook.ipynb");
    let first_cell = notebook.add_python_cell("x = 1\n");
    let second_cell = notebook.add_python_cell("x\n");
    notebook.open(&mut server);
    server.collect_publish_diagnostic_notifications(2);

    std::fs::write(&foo, foo_content)?;

    server.did_change_watched_files(vec![FileEvent {
        uri: foo_uri.clone(),
        kind: FileChangeType::Changed,
    }]);

    let mut diagnostics = collect_publish_diagnostic_notifications_with_versions(&mut server, 3);
    assert_eq!(diagnostics[&first_cell].version, Some(0));
    assert_eq!(diagnostics[&second_cell].version, Some(0));

    let extra_diagnostics = server
        .try_await_notification::<PublishDiagnosticsNotification>(Some(Duration::from_millis(100)));
    assert!(
        extra_diagnostics.is_err(),
        "Server should publish diagnostics once per open document"
    );

    let diagnostics = diagnostics
        .remove(&foo_uri)
        .with_context(|| format!("Expected diagnostics for {foo_uri}"))?;

    // Note how ty reports no diagnostics here. This is because
    // the contents received by didOpen/didChange take precedence over the file
    // content on disk. Or, more specifically, because the revision
    // of the file is not bumped, because it still uses the version
    // from the `didOpen` notification but we don't have any notification
    // that we can use here.
    insta::assert_json_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn on_did_change_watched_files_pull_diagnostics() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo() -> str:
    print(a)
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(workspace_root, None)?
        .with_file(foo, "")?
        .enable_pull_diagnostics(true)
        .build()
        .wait_until_workspaces_are_initialized();

    let foo = server.file_path(foo);

    server.open_text_document(&foo, "", 1);

    std::fs::write(&foo, foo_content)?;

    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri(foo),
        kind: FileChangeType::Changed,
    }]);

    let diagnostics = server
        .try_await_notification::<PublishDiagnosticsNotification>(Some(Duration::from_millis(100)));

    assert!(
        diagnostics.is_err(),
        "Server should not send a publish diagnostic notification if the client supports pull diagnostics"
    );

    Ok(())
}

#[test]
fn on_did_open_file_without_extension_but_python_language() -> Result<()> {
    let foo = SystemPath::new("src/foo");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new("src"), None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

/// `JupyterLab` presents notebook virtual documents to language servers as simple text files:
/// <https://github.com/jupyterlab/jupyterlab/blob/f51404192bf6d0ff79187c884f21e1f91b928146/packages/lsp/src/virtual/document.ts#L308-L314>
#[test]
fn on_did_open_ipynb_file_with_python_language() -> Result<()> {
    let foo = SystemPath::new("src/foo.ipynb");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new("src"), None)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    let [diagnostic] = diagnostics.diagnostics.as_slice() else {
        panic!("expected one diagnostic, got {diagnostics:#?}");
    };
    let Message::String(message) = &diagnostic.message else {
        panic!(
            "expected string-type diagnostic message, got {:#?}",
            diagnostic.message
        );
    };

    insta::assert_snapshot!(
        message,
        @"Return type does not match returned value: expected `str`, found `Literal[42]`"
    );

    Ok(())
}

#[test]
fn changing_language_of_file_without_extension() -> Result<()> {
    let foo = SystemPath::new("src/foo");
    let foo_content = "\
def foo() -> str:
    return 42
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(SystemPath::new("src"), None)?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    server.close_text_document(foo);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
    insta::assert_debug_snapshot!(diagnostics);

    let params = DidOpenTextDocumentParams {
        text_document: TextDocumentItem {
            uri: server.file_uri(foo),
            language_id: LanguageKind::new("text"),
            version: 1,
            text: foo_content.to_string(),
        },
    };
    server.send_notification::<DidOpenTextDocumentNotification>(params);
    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

#[test]
fn invalid_syntax_with_syntax_errors_disabled() -> Result<()> {
    let workspace_root = SystemPath::new("src");
    let foo = SystemPath::new("src/foo.py");
    let foo_content = "\
def foo(
";

    let mut server = TestServerBuilder::new()?
        .with_workspace(
            workspace_root,
            Some(ClientOptions::default().with_show_syntax_errors(false)),
        )?
        .with_file(foo, foo_content)?
        .enable_pull_diagnostics(false)
        .build()
        .wait_until_workspaces_are_initialized();

    server.open_text_document(foo, foo_content, 1);

    let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();

    insta::assert_debug_snapshot!(diagnostics);

    Ok(())
}

fn collect_publish_diagnostic_notifications_with_versions(
    server: &mut TestServer,
    count: usize,
) -> BTreeMap<Uri, lsp_types::PublishDiagnosticsParams> {
    let mut results = BTreeMap::new();

    for _ in 0..count {
        let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
        let uri = diagnostics.uri.clone();

        assert!(
            results.insert(uri.clone(), diagnostics).is_none(),
            "Received multiple publish diagnostic notifications for {uri}"
        );
    }

    results
}

mod uv_metadata {
    #[cfg(feature = "test-uv")]
    use std::process::Command;

    use anyhow::Result;
    #[cfg(feature = "test-uv")]
    use lsp_types::Message;
    use lsp_types::{Code, PublishDiagnosticsNotification};
    use ruff_db::diagnostic::DiagnosticId;
    use ruff_db::system::SystemPath;
    use ruff_python_trivia::textwrap::dedent;
    use serde_json::json;
    use ty_project::UseUv;
    #[cfg(feature = "test-uv")]
    use ty_project::uv_test_env_vars;
    #[cfg(feature = "test-uv")]
    use ty_server::{ClientOptions, DiagnosticMode};

    use crate::TestServerBuilder;

    #[cfg(feature = "test-uv")]
    #[test]
    fn uv_error_includes_summary_and_details() -> Result<()> {
        let script = SystemPath::new("src/script.py");
        let source = dedent(
            "
            # /// script
            # dependencies = ['not a valid requirement ???']
            #
            # [tool.ty]
            # project-manager.script = 'uv'
            # ///

            value = 1
        ",
        );
        let mut server = TestServerBuilder::new()?
            .with_workspace(
                SystemPath::new("src"),
                Some(ClientOptions::default().with_diagnostic_mode(DiagnosticMode::Workspace)),
            )?
            .with_file(script, &source)?
            .with_real_uv()?
            .enable_work_done_progress(true)
            .enable_diagnostic_related_information(true)
            .enable_pull_diagnostics(false)
            .build()
            .wait_until_workspaces_are_initialized();

        server.assert_work_done_progress("Synchronizing scripts")?;
        server.open_text_document(script, source, 1);
        let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
        let [diagnostic] = diagnostics.diagnostics.as_slice() else {
            anyhow::bail!("expected the uv diagnostic: {diagnostics:?}");
        };
        let Message::String(message) = &diagnostic.message else {
            anyhow::bail!("expected a plain-text diagnostic: {diagnostic:?}");
        };
        insta::assert_snapshot!(message, @"
        Setting up the Python environment with uv failed

        error: TOML parse error at line 1, column 17
          |
        1 | dependencies = ['not a valid requirement ???']
          |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        Expected one of `@`, `(`, `<`, `=`, `>`, `~`, `!`, `;`, found `a`
        not a valid requirement ???
            ^
        error: `uv workspace metadata` exited with status 2
        ");
        Ok(())
    }

    #[cfg(feature = "test-uv")]
    #[test]
    fn project_refresh_reports_progress_and_clears_errors() -> Result<()> {
        let manifest = r#"
[project]
name = "example"
version = "0.1.0"
requires-python = ">=3.8"
"#;
        let mut server = TestServerBuilder::new()?
            .with_workspace(SystemPath::new("src"), None)?
            .with_file(
                "src/pyproject.toml",
                format!(
                    r#"{manifest}
[tool.uv]
package = "invalid"
"#
                ),
            )?
            .with_real_uv()?
            .with_env_var("TY_UV", "1")
            .enable_work_done_progress(true)
            .build()
            .wait_until_workspaces_are_initialized();
        let event = lsp_types::FileEvent {
            uri: server.file_uri("src/pyproject.toml"),
            kind: lsp_types::FileChangeType::Changed,
        };
        let diagnostics = server.collect_publish_diagnostic_notifications(1);
        assert_eq!(diagnostics[&event.uri].len(), 1);
        assert_eq!(
            diagnostics[&event.uri][0].code,
            Some(Code::String(DiagnosticId::ProjectManager.as_str().into()))
        );

        server.write_file("src/pyproject.toml", manifest)?;
        let output = Command::new("uv")
            .env_clear()
            .envs(uv_test_env_vars())
            .current_dir(server.file_path("src"))
            .args(["sync", "--offline"])
            .output()?;
        anyhow::ensure!(
            output.status.success(),
            "uv sync failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        server.did_change_watched_files(vec![event.clone()]);

        server.assert_work_done_progress("Refreshing example metadata")?;

        // The existing warning is republished while the refresh is pending, then cleared.
        assert_eq!(
            server.collect_publish_diagnostic_notifications(1),
            diagnostics
        );
        assert!(server.collect_publish_diagnostic_notifications(1)[&event.uri].is_empty());
        Ok(())
    }

    #[test]
    fn untrusted_workspace_keeps_semantic_diagnostics() -> Result<()> {
        let workspace_root = SystemPath::new("src");
        let script = SystemPath::new("src/script.py");
        let source = dedent(
            "
            # /// script
            # dependencies = []
            # ///
            missing
            ",
        );

        let mut server = TestServerBuilder::new()?
            .with_workspace(workspace_root, None)?
            .with_file(script, &source)?
            .with_raw_initialization_options(json!({"untrustedWorkspace": true}))
            .with_use_uv(UseUv::On)
            .with_env_var("TY_UV", "true")
            .with_env_var("UV", "missing-ty-script-uv-executable")
            .enable_pull_diagnostics(false)
            .build()
            .wait_until_workspaces_are_initialized();

        server.open_text_document(script, source, 1);

        // An attempted synchronization would replace this with a `project-manager` error.
        let diagnostics = server.await_notification::<PublishDiagnosticsNotification>();
        assert_eq!(diagnostics.uri, server.file_uri(script));
        assert_eq!(
            diagnostics
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code.as_ref())
                .collect::<Vec<_>>(),
            [Some(&Code::String("unresolved-reference".to_string()))],
        );

        Ok(())
    }

    #[test]
    fn pushes_empty_diagnostics_while_the_initial_environment_is_pending() -> Result<()> {
        let workspace_root = SystemPath::new("src");
        let script = SystemPath::new("src/script.py");
        let source = dedent(
            "
            # /// script
            # dependencies = []
            #
            # [tool.ty]
            # project-manager.script = 'uv'
            # ///

            missing
            ",
        );

        let mut server = TestServerBuilder::new()?
            .with_workspace(workspace_root, None)?
            .with_file(script, &source)?
            // Exclude the script from discovery so `didOpen` starts its first sync.
            // `didOpen` publishes before the main loop can apply the sync result.
            .with_file(
                "src/ty.toml",
                r"
                [src]
                exclude-scripts = true
                ",
            )?
            .with_env_var("UV", "missing-ty-script-uv-executable")
            .enable_pull_diagnostics(false)
            .build()
            .wait_until_workspaces_are_initialized();

        server.open_text_document(script, source, 1);

        let pending = server.await_notification::<PublishDiagnosticsNotification>();
        assert_eq!(pending.uri, server.file_uri(script));
        assert!(pending.diagnostics.is_empty());

        let synchronized = server.await_notification::<PublishDiagnosticsNotification>();
        assert!(synchronized.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == Some(Code::String(DiagnosticId::ProjectManager.as_str().into()))
        }));
        assert!(!synchronized.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == Some(Code::String("unresolved-reference".to_string()))
        }));

        Ok(())
    }
}
