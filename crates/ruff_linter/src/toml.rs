use std::borrow::Cow;
use std::path::Path;

use toml::de::DeTable;

use ruff_db::Db;
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::File;
use ruff_db::source::source_text;
use ruff_python_ast::TomlSourceType;
use ruff_python_ast::script::ScriptTag;

use crate::Locator;
use crate::checkers::ast::LintContext;
use crate::fix::{FixResult, fix_file};
use crate::linter::{FixTable, MAX_ITERATIONS, report_failed_to_converge_error};
use crate::registry::Rule;
use crate::rules::ruff::rules::invalid_pyproject_toml;
use crate::settings::LinterSettings;
use crate::settings::types::UnsafeFixes;

mod rule_selectors;

pub struct TomlFixerResult<'a> {
    pub diagnostics: Vec<Diagnostic>,
    pub transformed: Cow<'a, str>,
    pub fixed: FixTable,
}

pub fn lint_toml(
    path: &Path,
    contents: &str,
    settings: &LinterSettings,
    source_type: TomlSourceType,
) -> Vec<Diagnostic> {
    lint_toml_impl(path, contents, settings, source_type, None)
}

pub fn lint_toml_file(
    db: &dyn Db,
    file: File,
    settings: &LinterSettings,
    source_type: TomlSourceType,
) -> Vec<Diagnostic> {
    let source = source_text(db, file);
    lint_toml_impl(
        Path::new(file.path(db).as_str()),
        source.as_str(),
        settings,
        source_type,
        Some(file),
    )
}

fn lint_toml_impl(
    path: &Path,
    contents: &str,
    settings: &LinterSettings,
    source_type: TomlSourceType,
    file: Option<File>,
) -> Vec<Diagnostic> {
    let context = LintContext::new(path, contents, settings, file);

    let document = DeTable::parse(contents);

    if context.any_rule_enabled(&[Rule::RuleCodesInSelectors, Rule::RenamedRule])
        && let Ok(document) = &document
    {
        rule_selectors::check_rule_selectors(
            &context,
            document.get_ref(),
            source_type,
            rule_selectors::SelectorSource::Toml(contents),
        );
    }

    if source_type.is_pyproject() && context.is_rule_enabled(Rule::InvalidPyprojectToml) {
        invalid_pyproject_toml(&context, document);
    }

    context.into_diagnostics()
}

pub(crate) fn lint_script_metadata(context: &LintContext, contents: &str) {
    if let Some(tag) = ScriptTag::parse(contents)
        && let Ok(document) = DeTable::parse(tag.metadata())
    {
        rule_selectors::check_rule_selectors(
            context,
            document.get_ref(),
            TomlSourceType::Pyproject,
            rule_selectors::SelectorSource::Script(&tag),
        );
    }
}

/// Generate [`Diagnostic`]s for a TOML configuration file, iteratively fixing until stable.
pub fn lint_fix_toml<'a>(
    path: &Path,
    source: &'a str,
    settings: &LinterSettings,
    source_type: TomlSourceType,
    unsafe_fixes: UnsafeFixes,
) -> TomlFixerResult<'a> {
    let mut diagnostics = lint_toml(path, source, settings, source_type);
    let mut transformed = Cow::Borrowed(source);
    let mut fixed = FixTable::default();
    let mut iterations = 0;

    loop {
        let locator = Locator::new(transformed.as_ref());
        let Some(FixResult { code, fixes, .. }) = fix_file(&diagnostics, &locator, unsafe_fixes)
        else {
            return TomlFixerResult {
                diagnostics,
                transformed,
                fixed,
            };
        };

        if iterations >= MAX_ITERATIONS {
            report_failed_to_converge_error(path, transformed.as_ref(), &diagnostics);
            return TomlFixerResult {
                diagnostics,
                transformed,
                fixed,
            };
        }

        for (id, code, count) in fixes.iter() {
            *fixed.entry(id).or_default(code) += count;
        }

        transformed = Cow::Owned(code);
        iterations += 1;

        diagnostics = lint_toml(path, transformed.as_ref(), settings, source_type);
    }
}
