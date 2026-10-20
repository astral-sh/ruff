use lsp_types::{
    self as types, ClientCapabilities, CodeActionKind, CodeActionOptions, CompletionOptions,
    DiagnosticOptions, DiagnosticProvider, InlayHintOptions, MarkupKind, NotebookCellLanguage,
    NotebookDocumentFilterWithCells, NotebookSelector, RenameOptions, Save, SaveOptions,
    SemanticTokensLegend, SemanticTokensOptions, ServerCapabilities, SignatureHelpOptions,
    TextDocumentSyncKind, TextDocumentSyncOptions, WorkDoneProgressOptions,
};
use std::str::FromStr;
use std::sync::Arc;

use crate::PositionEncoding;

/// The client capabilities resolved during initialization.
#[derive(Debug, Clone, Default)]
pub(crate) struct ResolvedClientCapabilities {
    flags: ClientCapabilityFlags,
    allowed_html_tags: Arc<[String]>,
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct ClientCapabilityFlags: u32 {
        const WORKSPACE_DIAGNOSTIC_REFRESH = 1 << 0;
        const INLAY_HINT_REFRESH = 1 << 1;
        const PULL_DIAGNOSTICS = 1 << 2;
        const TYPE_DEFINITION_LINK_SUPPORT = 1 << 3;
        const DEFINITION_LINK_SUPPORT = 1 << 4;
        const DECLARATION_LINK_SUPPORT = 1 << 5;
        const PREFER_MARKDOWN_IN_HOVER = 1 << 6;
        const MULTILINE_SEMANTIC_TOKENS = 1 << 7;
        const SIGNATURE_LABEL_OFFSET_SUPPORT = 1 << 8;
        const SIGNATURE_ACTIVE_PARAMETER_SUPPORT = 1 << 9;
        const HIERARCHICAL_DOCUMENT_SYMBOL_SUPPORT = 1 << 10;
        const WORK_DONE_PROGRESS = 1 << 11;
        const FILE_WATCHER_SUPPORT = 1 << 12;
        const RELATIVE_FILE_WATCHER_SUPPORT = 1 << 13;
        const DIAGNOSTIC_DYNAMIC_REGISTRATION = 1 << 14;
        const WORKSPACE_CONFIGURATION = 1 << 15;
        const COMPLETION_ITEM_LABEL_DETAILS_SUPPORT = 1 << 16;
        const DIAGNOSTIC_RELATED_INFORMATION = 1 << 17;
        const PREFER_MARKDOWN_IN_COMPLETION = 1 << 18;
        const COMPLETION_ITEM_SNIPPET_SUPPORT = 1 << 19;
        const FULL_DIAGNOSTIC_OUTPUT = 1 << 20;
        const IMPLEMENTATION_LINK_SUPPORT = 1 << 21;
        const TRIGGER_SIGNATURE_HELP_COMMAND = 1 << 22;
        const SEMANTIC_TOKENS_REFRESH = 1 << 23;
        const PREFER_MARKDOWN_IN_SIGNATURE_HELP = 1 << 24;
    }
}

impl std::fmt::Display for ResolvedClientCapabilities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut f = f.debug_list();
        for (name, _) in self.flags.iter_names() {
            f.entry(&name);
        }
        f.finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SupportedCommand {
    Debug,
}

impl SupportedCommand {
    /// Returns the identifier of the command.
    const fn identifier(self) -> &'static str {
        match self {
            SupportedCommand::Debug => "ty.printDebugInformation",
        }
    }

    /// Returns all the commands that the server currently supports.
    const fn all() -> [SupportedCommand; 1] {
        [SupportedCommand::Debug]
    }
}

impl FromStr for SupportedCommand {
    type Err = anyhow::Error;

    fn from_str(name: &str) -> anyhow::Result<Self, Self::Err> {
        Ok(match name {
            "ty.printDebugInformation" => Self::Debug,
            _ => return Err(anyhow::anyhow!("Invalid command `{name}`")),
        })
    }
}

/// Returns the preferred markup kind, derived from preference list.
fn preferred_markup_kind(formats: &[MarkupKind]) -> Option<&MarkupKind> {
    formats
        .iter()
        .find(|markup_kind| matches!(markup_kind, MarkupKind::Markdown | MarkupKind::PlainText))
}

impl ResolvedClientCapabilities {
    /// Returns the HTML tags that the client allows in Markdown.
    pub(crate) fn allowed_html_tags(&self) -> &[String] {
        &self.allowed_html_tags
    }

    /// Returns `true` if the client supports workspace diagnostic refresh.
    pub(crate) const fn supports_workspace_diagnostic_refresh(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::WORKSPACE_DIAGNOSTIC_REFRESH)
    }

    /// Returns `true` if the client supports workspace configuration.
    pub(crate) const fn supports_workspace_configuration(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::WORKSPACE_CONFIGURATION)
    }

    /// Returns `true` if the client supports inlay hint refresh.
    pub(crate) const fn supports_inlay_hint_refresh(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::INLAY_HINT_REFRESH)
    }

    /// Returns `true` if the client supports refreshing semantic tokens.
    pub(crate) const fn supports_semantic_tokens_refresh(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::SEMANTIC_TOKENS_REFRESH)
    }

    /// Returns `true` if the client supports pull diagnostics.
    pub(crate) const fn supports_pull_diagnostics(&self) -> bool {
        self.flags.contains(ClientCapabilityFlags::PULL_DIAGNOSTICS)
    }

    /// Returns `true` if the client supports definition links in goto type definition.
    pub(crate) const fn supports_type_definition_link(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::TYPE_DEFINITION_LINK_SUPPORT)
    }

    /// Returns `true` if the client supports definition links in goto definition.
    pub(crate) const fn supports_definition_link(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::DEFINITION_LINK_SUPPORT)
    }

    /// Returns `true` if the client supports definition links in goto declaration.
    pub(crate) const fn supports_declaration_link(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::DECLARATION_LINK_SUPPORT)
    }

    /// Returns `true` if the client supports location links in goto implementation.
    pub(crate) const fn supports_implementation_link(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::IMPLEMENTATION_LINK_SUPPORT)
    }

    /// Returns `true` if the client prefers markdown in hover responses.
    pub(crate) const fn prefers_markdown_in_hover(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::PREFER_MARKDOWN_IN_HOVER)
    }

    /// Returns `true` if the client supports multiline semantic tokens.
    pub(crate) const fn supports_multiline_semantic_tokens(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::MULTILINE_SEMANTIC_TOKENS)
    }

    /// Returns `true` if the client supports signature label offsets in signature help.
    pub(crate) const fn supports_signature_label_offset(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::SIGNATURE_LABEL_OFFSET_SUPPORT)
    }

    /// Returns `true` if the client supports per-signature active parameter in signature help.
    pub(crate) const fn supports_signature_active_parameter(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::SIGNATURE_ACTIVE_PARAMETER_SUPPORT)
    }

    /// Returns `true` if the client prefers Markdown in signature help documentation.
    pub(crate) const fn prefers_markdown_in_signature_help(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::PREFER_MARKDOWN_IN_SIGNATURE_HELP)
    }

    /// Returns `true` if the client supports hierarchical document symbols.
    pub(crate) const fn supports_hierarchical_document_symbols(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::HIERARCHICAL_DOCUMENT_SYMBOL_SUPPORT)
    }

    /// Returns `true` if the client supports work done progress.
    pub(crate) const fn supports_work_done_progress(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::WORK_DONE_PROGRESS)
    }

    /// Returns `true` if the client supports file watcher capabilities.
    pub(crate) const fn supports_file_watcher(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::FILE_WATCHER_SUPPORT)
    }

    /// Returns `true` if the client supports relative file watcher capabilities.
    ///
    /// This permits specifying a "base uri" that a glob is interpreted
    /// relative to.
    pub(crate) const fn supports_relative_file_watcher(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::RELATIVE_FILE_WATCHER_SUPPORT)
    }

    /// Returns `true` if the client supports dynamic registration for diagnostic capabilities.
    pub(crate) const fn supports_diagnostic_dynamic_registration(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::DIAGNOSTIC_DYNAMIC_REGISTRATION)
    }

    /// Returns `true` if the client has related information support for diagnostics.
    pub(crate) const fn supports_diagnostic_related_information(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::DIAGNOSTIC_RELATED_INFORMATION)
    }

    /// Returns `true` if the client supports opening fully rendered diagnostics.
    pub(crate) const fn supports_full_diagnostic_output(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::FULL_DIAGNOSTIC_OUTPUT)
    }

    /// Returns `true` if the client supports "label details" in completion items.
    pub(crate) const fn supports_completion_item_label_details(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::COMPLETION_ITEM_LABEL_DETAILS_SUPPORT)
    }

    /// Returns `true` if the client supports snippets in completion items.
    pub(crate) const fn supports_completion_item_snippets(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::COMPLETION_ITEM_SNIPPET_SUPPORT)
    }

    /// Returns `true` if the client prefers Markdown over plain text in completion items.
    pub(crate) const fn prefers_markdown_in_completion(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::PREFER_MARKDOWN_IN_COMPLETION)
    }

    /// Returns `true` if the client supports the `ty.triggerParameterHints` completion command.
    pub(crate) const fn supports_trigger_parameter_hints_command(&self) -> bool {
        self.flags
            .contains(ClientCapabilityFlags::TRIGGER_SIGNATURE_HELP_COMMAND)
    }

    pub(super) fn new(client_capabilities: &ClientCapabilities) -> Self {
        let mut flags = ClientCapabilityFlags::empty();

        let workspace = client_capabilities.workspace.as_ref();
        let text_document = client_capabilities.text_document.as_ref();

        if workspace
            .and_then(|workspace| workspace.diagnostics.as_ref()?.refresh_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::WORKSPACE_DIAGNOSTIC_REFRESH;
        }

        if workspace
            .and_then(|workspace| workspace.configuration)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::WORKSPACE_CONFIGURATION;
        }

        if workspace
            .and_then(|workspace| workspace.inlay_hint.as_ref()?.refresh_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::INLAY_HINT_REFRESH;
        }

        if workspace
            .and_then(|workspace| workspace.semantic_tokens.as_ref()?.refresh_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::SEMANTIC_TOKENS_REFRESH;
        }

        if let Some(capabilities) =
            workspace.and_then(|workspace| workspace.did_change_watched_files.as_ref())
        {
            if capabilities.dynamic_registration == Some(true) {
                flags |= ClientCapabilityFlags::FILE_WATCHER_SUPPORT;
            }
            if capabilities.relative_pattern_support == Some(true) {
                flags |= ClientCapabilityFlags::RELATIVE_FILE_WATCHER_SUPPORT;
            }
        }

        if let Some(diagnostic) =
            text_document.and_then(|text_document| text_document.diagnostic.as_ref())
        {
            flags |= ClientCapabilityFlags::PULL_DIAGNOSTICS;

            if diagnostic.dynamic_registration == Some(true) {
                flags |= ClientCapabilityFlags::DIAGNOSTIC_DYNAMIC_REGISTRATION;
            }
        }

        if let Some(publish_diagnostics) =
            text_document.and_then(|text_document| text_document.publish_diagnostics.as_ref())
        {
            if publish_diagnostics
                .diagnostics_capabilities
                .related_information
                == Some(true)
            {
                flags |= ClientCapabilityFlags::DIAGNOSTIC_RELATED_INFORMATION;
            }
        }

        if client_capabilities
            .experimental
            .as_ref()
            // Protocol: https://docs.astral.sh/ty/features/language-server/#full-diagnostic-output
            .and_then(|experimental| experimental.get("fullDiagnosticOutput"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::FULL_DIAGNOSTIC_OUTPUT;
        }

        if client_capabilities
            .experimental
            .as_ref()
            .and_then(|experimental| experimental.get("commands")?.get("commands")?.as_array())
            .is_some_and(|commands| {
                commands
                    .iter()
                    .any(|command| command.as_str() == Some("ty.triggerParameterHints"))
            })
        {
            flags |= ClientCapabilityFlags::TRIGGER_SIGNATURE_HELP_COMMAND;
        }

        if text_document
            .and_then(|text_document| text_document.type_definition?.link_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::TYPE_DEFINITION_LINK_SUPPORT;
        }

        if text_document
            .and_then(|text_document| text_document.definition?.link_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::DEFINITION_LINK_SUPPORT;
        }

        if text_document
            .and_then(|text_document| text_document.declaration?.link_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::DECLARATION_LINK_SUPPORT;
        }

        if text_document
            .and_then(|text_document| text_document.implementation?.link_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::IMPLEMENTATION_LINK_SUPPORT;
        }

        if text_document
            .and_then(|document| document.hover.as_ref())
            .and_then(|hover| preferred_markup_kind(hover.content_format.as_deref()?))
            == Some(&MarkupKind::Markdown)
        {
            flags |= ClientCapabilityFlags::PREFER_MARKDOWN_IN_HOVER;
        }

        if text_document
            .and_then(|document| document.completion.as_ref())
            .and_then(|completion| completion.completion_item.as_ref())
            .and_then(|completion_item| {
                preferred_markup_kind(completion_item.documentation_format.as_deref()?)
            })
            == Some(&MarkupKind::Markdown)
        {
            flags |= ClientCapabilityFlags::PREFER_MARKDOWN_IN_COMPLETION;
        }

        if text_document
            .and_then(|document| document.signature_help.as_ref())
            .and_then(|signature_help| signature_help.signature_information.as_ref())
            .and_then(|signature| preferred_markup_kind(signature.documentation_format.as_deref()?))
            == Some(&MarkupKind::Markdown)
        {
            flags |= ClientCapabilityFlags::PREFER_MARKDOWN_IN_SIGNATURE_HELP;
        }

        if text_document
            .and_then(|text_document| {
                text_document
                    .semantic_tokens
                    .as_ref()?
                    .multiline_token_support
            })
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::MULTILINE_SEMANTIC_TOKENS;
        }

        if text_document
            .and_then(|text_document| {
                text_document
                    .signature_help
                    .as_ref()?
                    .signature_information
                    .as_ref()?
                    .parameter_information
                    .as_ref()?
                    .label_offset_support
            })
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::SIGNATURE_LABEL_OFFSET_SUPPORT;
        }

        if text_document
            .and_then(|text_document| {
                text_document
                    .signature_help
                    .as_ref()?
                    .signature_information
                    .as_ref()?
                    .active_parameter_support
            })
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::SIGNATURE_ACTIVE_PARAMETER_SUPPORT;
        }

        if text_document
            .and_then(|text_document| {
                text_document
                    .document_symbol
                    .as_ref()?
                    .hierarchical_document_symbol_support
            })
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::HIERARCHICAL_DOCUMENT_SYMBOL_SUPPORT;
        }

        if client_capabilities
            .window
            .as_ref()
            .and_then(|window| window.work_done_progress)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::WORK_DONE_PROGRESS;
        }

        if text_document
            .and_then(|text_document| text_document.completion.as_ref())
            .and_then(|completion| completion.completion_item.as_ref())
            .and_then(|completion_item| completion_item.label_details_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::COMPLETION_ITEM_LABEL_DETAILS_SUPPORT;
        }

        if text_document
            .and_then(|text_document| text_document.completion.as_ref())
            .and_then(|completion| completion.completion_item.as_ref())
            .and_then(|completion_item| completion_item.snippet_support)
            .unwrap_or_default()
        {
            flags |= ClientCapabilityFlags::COMPLETION_ITEM_SNIPPET_SUPPORT;
        }

        let allowed_html_tags = client_capabilities
            .general
            .as_ref()
            .and_then(|general| general.markdown.as_ref())
            .and_then(|markdown| markdown.allowed_tags.as_ref())
            .cloned()
            .unwrap_or_default()
            .into();

        Self {
            flags,
            allowed_html_tags,
        }
    }
}

/// Creates the server capabilities based on the resolved client capabilities and resolved global
/// settings from the initialization options.
pub(crate) fn server_capabilities(
    position_encoding: PositionEncoding,
    resolved_client_capabilities: &ResolvedClientCapabilities,
) -> ServerCapabilities {
    let diagnostic_provider =
        if resolved_client_capabilities.supports_diagnostic_dynamic_registration() {
            // If the client supports dynamic registration, we will register the diagnostic
            // capabilities dynamically based on the `ty.diagnosticMode` setting.
            None
        } else {
            // Otherwise, we always advertise support for workspace and pull diagnostics.
            Some(DiagnosticProvider::DiagnosticOptions(
                server_diagnostic_options(true),
            ))
        };

    ServerCapabilities {
        position_encoding: Some(position_encoding.into()),
        code_action_provider: Some(
            CodeActionOptions {
                code_action_kinds: Some(vec![CodeActionKind::QuickFix]),
                ..CodeActionOptions::default()
            }
            .into(),
        ),

        execute_command_provider: Some(types::ExecuteCommandOptions {
            commands: SupportedCommand::all()
                .map(|command| command.identifier().to_string())
                .to_vec(),
            work_done_progress_options: WorkDoneProgressOptions {
                work_done_progress: Some(false),
            },
        }),

        diagnostic_provider,
        text_document_sync: Some(
            TextDocumentSyncOptions {
                open_close: Some(true),
                change: Some(TextDocumentSyncKind::Incremental),
                save: Some(Save::SaveOptions(SaveOptions {
                    include_text: Some(false),
                })),
                ..Default::default()
            }
            .into(),
        ),
        type_definition_provider: Some(true.into()),
        definition_provider: Some(true.into()),
        declaration_provider: Some(true.into()),
        implementation_provider: Some(true.into()),
        references_provider: Some(true.into()),
        rename_provider: Some(server_rename_options().into()),
        document_highlight_provider: Some(true.into()),
        hover_provider: Some(true.into()),
        signature_help_provider: Some(SignatureHelpOptions {
            trigger_characters: Some(vec!["(".to_string(), ",".to_string()]),
            retrigger_characters: Some(vec![")".to_string()]),
            work_done_progress_options: WorkDoneProgressOptions::default(),
        }),
        inlay_hint_provider: Some(InlayHintOptions::default().into()),
        semantic_tokens_provider: Some(
            SemanticTokensOptions {
                work_done_progress_options: WorkDoneProgressOptions::default(),
                legend: SemanticTokensLegend {
                    token_types: ty_ide::SemanticTokenType::all()
                        .iter()
                        .map(|token_type| token_type.as_lsp_concept().into())
                        .collect(),
                    token_modifiers: ty_ide::SemanticTokenModifier::all_names()
                        .iter()
                        .map(|&s| s.into())
                        .collect(),
                },
                range: Some(true.into()),
                full: Some(true.into()),
            }
            .into(),
        ),
        completion_provider: Some(CompletionOptions {
            trigger_characters: Some(vec!['.'.to_string(), '"'.to_string(), '\''.to_string()]),
            ..Default::default()
        }),
        selection_range_provider: Some(true.into()),
        folding_range_provider: Some(true.into()),
        document_symbol_provider: Some(true.into()),
        workspace_symbol_provider: Some(true.into()),
        notebook_document_sync: Some(
            lsp_types::NotebookDocumentSyncOptions {
                save: Some(false),
                notebook_selector: [NotebookSelector::NotebookDocumentFilterWithCells(
                    NotebookDocumentFilterWithCells {
                        notebook: None,
                        cells: vec![NotebookCellLanguage {
                            language: "python".to_string(),
                        }],
                    },
                )]
                .to_vec(),
            }
            .into(),
        ),
        workspace: Some(lsp_types::WorkspaceOptions {
            workspace_folders: Some(lsp_types::WorkspaceFoldersServerCapabilities {
                // N.B. It seems this is purely informational:
                // https://github.com/microsoft/language-server-protocol/issues/1720#issuecomment-1514732305
                supported: Some(true),
                change_notifications: Some(true.into()),
            }),
            file_operations: Some(types::FileOperationOptions {
                will_rename: Some(types::FileOperationRegistrationOptions::new(vec![
                    types::FileOperationFilter::new(
                        Some("file".to_string()),
                        types::FileOperationPattern::new(
                            "**/*.{py,pyi}".to_string(),
                            Some(types::FileOperationPatternKind::File),
                            None,
                        ),
                    ),
                    types::FileOperationFilter::new(
                        Some("file".to_string()),
                        types::FileOperationPattern::new(
                            "**/*".to_string(),
                            Some(types::FileOperationPatternKind::Folder),
                            None,
                        ),
                    ),
                ])),
                ..types::FileOperationOptions::default()
            }),
            ..Default::default()
        }),
        type_hierarchy_provider: Some(true.into()),
        call_hierarchy_provider: Some(true.into()),
        ..Default::default()
    }
}

/// Creates the default [`DiagnosticOptions`] for the server.
pub(crate) fn server_diagnostic_options(workspace_diagnostics: bool) -> DiagnosticOptions {
    DiagnosticOptions {
        identifier: Some(crate::DIAGNOSTIC_NAME.to_string()),
        inter_file_dependencies: true,
        workspace_diagnostics,
        work_done_progress_options: WorkDoneProgressOptions {
            // Currently, the server only supports reporting work done progress for "workspace"
            // diagnostic mode.
            work_done_progress: Some(workspace_diagnostics),
        },
    }
}

fn server_rename_options() -> RenameOptions {
    RenameOptions {
        prepare_provider: Some(true),
        work_done_progress_options: WorkDoneProgressOptions::default(),
    }
}

#[cfg(test)]
mod tests {
    use lsp_types::ClientCapabilities;
    use serde_json::{Value, json};

    use super::ResolvedClientCapabilities;

    #[test]
    fn resolves_allowed_html_tags() -> Result<(), serde_json::Error> {
        assert!(
            resolve_capabilities(json!({}))?
                .allowed_html_tags()
                .is_empty()
        );

        assert!(
            resolve_capabilities(json!({"general": {"markdown": {"parser": "test"}}}))?
                .allowed_html_tags()
                .is_empty()
        );

        let resolved = resolve_capabilities(json!({
            "general": {"markdown": {"parser": "test", "allowedTags": ["p", "code"]}}
        }))?;
        assert_eq!(resolved.allowed_html_tags(), ["p", "code"]);
        Ok(())
    }

    fn resolve_capabilities(value: Value) -> Result<ResolvedClientCapabilities, serde_json::Error> {
        let client: ClientCapabilities = serde_json::from_value(value)?;
        Ok(ResolvedClientCapabilities::new(&client))
    }
}
