use compact_str::CompactString;
use core::fmt;
use itertools::Itertools;
use ruff_db::diagnostic::Diagnostic;
use ruff_diagnostics::{Applicability, Edit, Fix};
use ruff_python_ast::token::{Token, TokenKind, Tokens};
use ruff_python_index::Indexer;
use ruff_source_file::LineRanges;
use rustc_hash::FxHashSet;
use std::cell::Cell;
use std::{error::Error, fmt::Formatter};
use thiserror::Error;

use ruff_python_trivia::{Cursor, indentation_at_offset};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize, TextSlice};
use smallvec::{SmallVec, smallvec};

use crate::checkers::ast::{DiagnosticGuard, LintContext};
use crate::codes::Rule;
use crate::comments::shebang::leading_shebang_range;
use crate::fix::edits::delete_comment;
use crate::preview::{is_human_readable_names_enabled, is_redirected_suppression_code_enabled};
use crate::rule_redirects::{get_redirect, get_redirect_target};
use crate::rules::ruff::rules::{
    InvalidSuppressionComment, InvalidSuppressionCommentKind, RenamedRuleInSuppressionComment,
    RuleCodesInSuppressionComments, UnknownRuleCommentKind, UnknownRuleInSuppressionComment,
    UnmatchedSuppressionComment, UnusedRules, UnusedSuppressionComment, UnusedSuppressionKind,
    code_is_valid,
};
use crate::settings::LinterSettings;
use crate::settings::types::PreviewMode;
use crate::{Locator, Violation};

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
enum SuppressionAction {
    /// # ruff: file-ignore[...] file level suppression
    FileIgnore,
    /// # ruff: disable[...] start of a block suppression
    Disable,
    /// # ruff: enable[...] end of a block suppression
    Enable,
    /// # ruff: ignore[...] ignore a single line or multi-line statement
    Ignore,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SuppressionComment {
    /// Range containing the entire suppression comment.
    ///
    /// For example:
    ///
    /// ```py
    /// import math  # start # ruff: ignore[F401] reason # end
    ///                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    range: TextRange,

    /// Range of the entire comment token.
    ///
    /// For example:
    ///
    /// ```py
    /// import math  # start # ruff: ignore[F401] reason # end
    ///              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    token_range: TextRange,

    /// The action directive
    action: SuppressionAction,

    /// Ranges containing the lint codes being suppressed
    codes: SmallVec<[TextRange; 2]>,

    /// Range containing the reason for the suppression
    reason: TextRange,
}

impl SuppressionComment {
    /// Return the suppressed codes as strings
    pub(crate) fn codes_as_str<'src>(&self, source: &'src str) -> impl Iterator<Item = &'src str> {
        self.codes.iter().map(|range| source.slice(range))
    }

    /// Return whether the comment is nested within a wider comment token.
    fn is_nested(&self) -> bool {
        self.token_range != self.range
    }
}

impl Ranged for SuppressionComment {
    fn range(&self) -> TextRange {
        self.range
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PendingSuppressionComment<'a> {
    /// How indented an own-line comment is, or None for trailing comments
    indent: &'a str,

    /// The suppression comment
    comment: SuppressionComment,
}

impl PendingSuppressionComment<'_> {
    /// Whether the comment "matches" another comment, based on indentation and suppressed codes.
    ///
    /// Expects a "forward search" for matches, ie, will only match if the current comment is a
    /// "disable" comment and other is the matching "enable" comment.
    fn matches(&self, other: &PendingSuppressionComment, source: &str) -> bool {
        self.comment.action == SuppressionAction::Disable
            && other.comment.action == SuppressionAction::Enable
            && self.indent == other.indent
            && self
                .comment
                .codes_as_str(source)
                .eq(other.comment.codes_as_str(source))
    }
}

#[derive(Debug)]
pub(crate) struct Suppression {
    /// The lint code being suppressed
    code: CompactString,

    /// Range for which the suppression applies
    range: TextRange,

    /// Whether this suppression actually suppressed a diagnostic
    used: Cell<bool>,

    comments: SuppressionComments,
}

impl Suppression {
    fn codes(&self) -> &[TextRange] {
        &self.comments.first().codes
    }

    /// Returns whether or not the suppression is a standalone `ruff: ignore` comment.
    fn is_ignore(&self) -> bool {
        matches!(
            self.comments,
            SuppressionComments::Single(SuppressionComment {
                action: SuppressionAction::Ignore,
                ..
            })
        )
    }

    /// Returns whether the suppression's range applies to a diagnostic.
    ///
    /// `ruff: ignore` comments only need to contain the start of the diagnostic range (or its
    /// parent), while range suppression comments must contain the entire diagnostic range.
    fn applies_to_diagnostic(&self, range: TextRange, parent: Option<TextSize>) -> bool {
        if self.is_ignore() {
            self.range.contains(range.start())
                || range.is_empty() && self.range.end() == range.start()
                || parent.is_some_and(|parent| self.range.contains(parent))
        } else {
            self.range.contains_range(range)
        }
    }

    /// Return the [`Rule`] associated with this suppression.
    fn rule(&self, preview: PreviewMode) -> Option<Rule> {
        let selector = get_redirect_target(&self.code).unwrap_or(&self.code);
        if let Ok(rule) = Rule::from_code(selector) {
            return Some(rule);
        }

        if is_human_readable_names_enabled(preview) {
            return Rule::from_name(selector).ok();
        }

        None
    }
}

#[derive(Debug)]
pub(crate) enum SuppressionComments {
    /// A # ruff: ignore comment, or # ruff: disable without a matching # ruff: enable
    Single(SuppressionComment),
    /// A matching pair of # ruff: disable and # ruff: enable comments.
    DisableEnable(SuppressionComment, SuppressionComment),
}

impl SuppressionComments {
    fn first(&self) -> &SuppressionComment {
        match self {
            SuppressionComments::Single(comment) => comment,
            SuppressionComments::DisableEnable(comment, _) => comment,
        }
    }
    fn second(&self) -> Option<&SuppressionComment> {
        match self {
            SuppressionComments::Single(_) => None,
            SuppressionComments::DisableEnable(_, comment) => Some(comment),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub(crate) enum InvalidSuppressionKind {
    /// Trailing suppression not supported
    Trailing,

    /// No matching enable or disable suppression found
    Unmatched,

    /// Suppression does not match surrounding indentation
    Indentation,

    /// Suppression must be at global module scope
    NotModuleScope,
}

#[derive(Clone, Debug)]
pub(crate) struct InvalidSuppression {
    kind: InvalidSuppressionKind,
    comment: SuppressionComment,
}

#[derive(Debug, Default)]
pub struct Suppressions {
    /// Valid suppression ranges with associated comments
    valid: Vec<Suppression>,

    /// Invalid suppression comments
    invalid: Vec<InvalidSuppression>,

    /// Parse errors from suppression comments
    errors: Vec<ParseError>,

    preview: PreviewMode,
}

#[derive(Debug)]
struct SuppressionDiagnostic<'a> {
    suppression: &'a Suppression,
    invalid_codes: Vec<&'a str>,
    duplicated_codes: Vec<&'a str>,
    disabled_codes: Vec<&'a str>,
    unused_codes: Vec<&'a str>,

    /// Whether one of the invalid codes was a rule name with preview disabled.
    has_stable_rule_name: bool,
}

impl<'a> SuppressionDiagnostic<'a> {
    fn new(suppression: &'a Suppression) -> Self {
        Self {
            suppression,
            invalid_codes: Vec::new(),
            duplicated_codes: Vec::new(),
            disabled_codes: Vec::new(),
            unused_codes: Vec::new(),
            has_stable_rule_name: false,
        }
    }

    fn any_invalid(&self) -> bool {
        !self.invalid_codes.is_empty()
    }

    fn any_unused(&self) -> bool {
        !self.disabled_codes.is_empty()
            || !self.duplicated_codes.is_empty()
            || !self.unused_codes.is_empty()
    }
}

impl Suppressions {
    pub fn from_tokens(
        source: &str,
        tokens: &Tokens,
        indexer: &Indexer,
        settings: &LinterSettings,
    ) -> Suppressions {
        let builder = SuppressionsBuilder::new(source, settings);
        builder.load_from_tokens(tokens, indexer)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.valid.is_empty() && self.invalid.is_empty() && self.errors.is_empty()
    }

    pub(crate) fn find_applicable_ignore(
        &self,
        diagnostic: &Diagnostic,
    ) -> Option<&SuppressionComment> {
        let range = diagnostic.primary_span()?.range()?;

        self.valid
            .iter()
            .find(|suppression| {
                suppression.is_ignore()
                    && suppression.applies_to_diagnostic(range, diagnostic.parent())
            })
            .map(|suppression| suppression.comments.first())
    }

    /// Check if a diagnostic is suppressed by any known range suppressions.
    ///
    /// A suppression applies for the given diagnostic if it fully contains the diagnostic's range.
    /// For example, noting that the `RUF015` diagnostic spans from the opening `[` to the end of
    /// the subscript expression:
    ///
    /// ```py
    /// # ruff: disable[RUF015]
    /// value = [
    ///     *range(10)
    /// ][0]
    /// # ruff: enable[RUF015]
    /// ```
    ///
    /// is suppressed, but
    ///
    /// ```py
    /// # ruff: disable[RUF015]
    /// value = [
    /// # ruff: enable[RUF015]
    ///     *range(10)
    /// ][0]
    /// ```
    ///
    /// is not. For `ruff: ignore`, this rule is augmented to check whether the diagnostic's start
    /// offset is contained instead, meaning that this _will_ be suppressed:
    ///
    /// ```python
    /// suppressed = [  # ruff: ignore[RUF015]
    ///     *range(10)
    /// ][0]
    /// ```
    pub(crate) fn check_diagnostic(&self, diagnostic: &Diagnostic) -> bool {
        if self.valid.is_empty() {
            return false;
        }

        let Some(span) = diagnostic.primary_span() else {
            return false;
        };
        let Some(range) = span.range() else {
            return false;
        };

        self.check_suppression(
            diagnostic.secondary_code(),
            diagnostic.name(),
            range,
            diagnostic.parent(),
        )
    }

    /// Check whether a rule is suppressed at the given range and mark the suppression as used.
    pub(crate) fn check_rule(
        &self,
        rule: Rule,
        range: TextRange,
        parent: Option<TextSize>,
    ) -> bool {
        self.check_suppression(
            rule.noqa_code().as_ref(),
            rule.name().as_str(),
            range,
            parent,
        )
    }

    /// Check whether the given rule code or name corresponds to a valid suppression comment at
    /// `range` itself or the `parent` offset.
    fn check_suppression<C>(
        &self,
        code: Option<&C>,
        name: &str,
        range: TextRange,
        parent: Option<TextSize>,
    ) -> bool
    where
        C: for<'a> PartialEq<&'a str>,
    {
        for suppression in &self.valid {
            let suppression_code =
                get_redirect_target(suppression.code.as_str()).unwrap_or(suppression.code.as_str());

            let code_matches = code.is_some_and(|code| code == &suppression_code);
            let name_matches =
                is_human_readable_names_enabled(self.preview) && name == suppression_code;

            if !code_matches && !name_matches {
                continue;
            }

            if suppression.applies_to_diagnostic(range, parent) {
                suppression.used.set(true);
                return true;
            }
        }
        false
    }

    /// Whether `suppression` can suppress [`Rule::UnmatchedSuppressionComment`].
    ///
    /// Unmatched `disable` comments cannot suppress [`Rule::UnmatchedSuppressionComment`], but
    /// `ignore`, `file-ignore`, and matching `disable`/`enable` pairs can. The rule code or,
    /// in preview mode, the rule name must match `RUF104`.
    fn is_unmatched_suppression_candidate(&self, suppression: &Suppression) -> bool {
        // Unmatched `disable` comments cannot suppress `UnmatchedSuppressionComment`.
        if matches!(
            suppression.comments,
            SuppressionComments::Single(SuppressionComment {
                action: SuppressionAction::Disable,
                ..
            })
        ) {
            return false;
        }

        let suppression_code =
            get_redirect_target(suppression.code.as_str()).unwrap_or(suppression.code.as_str());

        let code_matches = Rule::UnmatchedSuppressionComment
            .noqa_code()
            .is_some_and(|code| code == suppression_code);
        let name_matches = is_human_readable_names_enabled(self.preview)
            && Rule::UnmatchedSuppressionComment.name() == suppression_code;

        code_matches || name_matches
    }

    /// Check whether [`Rule::UnmatchedSuppressionComment`] is suppressed at `range`.
    ///
    /// `candidates` are the suppressions for which
    /// [`Self::is_unmatched_suppression_candidate`] returned true, in source order. The first
    /// candidate that applies to `range` is marked as used.
    fn check_unmatched_suppressed(candidates: &[&Suppression], range: TextRange) -> bool {
        for suppression in candidates {
            if suppression.applies_to_diagnostic(range, None) {
                suppression.used.set(true);
                return true;
            }
        }
        false
    }

    /// Check for rule codes and redirected names in valid suppression comments.
    pub(crate) fn check_rule_codes(&self, context: &LintContext, locator: &Locator) {
        let check_names = context.is_rule_enabled(Rule::RuleCodesInSuppressionComments);
        let check_redirects = context.is_rule_enabled(Rule::RenamedRuleInSuppressionComment)
            && is_redirected_suppression_code_enabled(context.settings());
        if !check_names && !check_redirects {
            return;
        }

        // Each comment or matched pair produces one valid suppression per code, all sharing the
        // same first comment range.
        let mut seen_comments = FxHashSet::default();

        for suppression in &self.valid {
            let first_comment = suppression.comments.first();
            if !seen_comments.insert(first_comment.range) {
                continue;
            }

            let second_comment = suppression.comments.second();
            for (index, range) in first_comment.codes.iter().enumerate() {
                let original = locator.slice(range);
                let redirect = get_redirect(original);
                let second_range = second_comment.and_then(|comment| comment.codes.get(index));

                if check_redirects && let Some((original, target)) = redirect {
                    let mut diagnostic = context.report_diagnostic(
                        RenamedRuleInSuppressionComment { original, target },
                        *range,
                    );
                    let edit = Edit::range_replacement(target.to_string(), *range);
                    // Conservatively mark any fixes involving a `ruff: disable` comment unsafe
                    // because the fix could make the `disable` match a previously unmatched, nested
                    // `enable` comment.
                    let fix = if let Some(second_range) = second_range {
                        diagnostic.secondary_annotation_without_message(*second_range);
                        Fix::unsafe_edits(
                            edit,
                            [Edit::range_replacement(target.to_string(), *second_range)],
                        )
                    } else if first_comment.action == SuppressionAction::Disable {
                        Fix::unsafe_edit(edit)
                    } else {
                        Fix::safe_edit(edit)
                    };
                    diagnostic.set_fix(fix);
                }

                if !check_names {
                    continue;
                }
                let code = redirect.map_or(original, |(_, target)| target);
                let Ok(rule) = Rule::from_code(code) else {
                    continue;
                };

                let mut diagnostic =
                    context.report_diagnostic(RuleCodesInSuppressionComments, *range);
                let name = rule.name().to_string();
                let fix = if let Some(second_range) = second_range {
                    diagnostic.secondary_annotation_without_message(*second_range);
                    Fix::safe_edits(
                        Edit::range_replacement(name.clone(), *range),
                        [Edit::range_replacement(name, *second_range)],
                    )
                } else {
                    Fix::safe_edit(Edit::range_replacement(name, *range))
                };
                diagnostic.set_fix(fix);
            }
        }
    }

    pub(crate) fn check_suppressions(
        &self,
        context: &LintContext,
        locator: &Locator,
        check_unused: bool,
    ) {
        fn process_pending_diagnostics(
            key: Option<TextRange>,
            grouped_diagnostic: Option<&(TextRange, SuppressionDiagnostic)>,
            context: &LintContext,
            locator: &Locator,
        ) -> bool {
            let Some((group_key, group)) = grouped_diagnostic else {
                return false;
            };

            if key.is_some_and(|key| key == *group_key) {
                return false;
            }

            if group.any_invalid() {
                if let Some(mut diagnostic) = Suppressions::report_suppression_codes(
                    context,
                    locator,
                    group.suppression,
                    &group.invalid_codes,
                    true,
                    UnknownRuleInSuppressionComment {
                        rule: group.invalid_codes.iter().join(", "),
                        kind: UnknownRuleCommentKind::Suppression,
                        whole_comment: group.suppression.codes().len() == group.invalid_codes.len(),
                    },
                ) {
                    if group.has_stable_rule_name {
                        diagnostic.help("Enable `lint.preview` to use rule names");
                    }
                }
            }

            if group.any_unused() {
                let mut codes = group.disabled_codes.clone();
                codes.extend(group.unused_codes.clone());
                Suppressions::report_suppression_codes(
                    context,
                    locator,
                    group.suppression,
                    &codes,
                    false,
                    UnusedSuppressionComment {
                        rules: Some(UnusedRules {
                            disabled: &group.disabled_codes,
                            duplicated: &group.duplicated_codes,
                            unmatched: &group.unused_codes,
                        }),
                        kind: UnusedSuppressionKind::Suppression,
                    },
                );
            }

            true
        }

        let mut grouped_diagnostic: Option<(TextRange, SuppressionDiagnostic)> = None;
        let mut unmatched_ranges = FxHashSet::default();
        let mut suppressed_unmatched_ranges = FxHashSet::default();

        // Check if any unmatched suppression comments are suppressed by a valid suppression
        // comment (e.g., `file-ignore`, `disable`/`enable` pair, or `ignore`).
        // We do this before checking for unused suppressions so that any suppression that
        // suppresses RUF104 is marked as used and not reported as RUF100.
        if context.is_rule_enabled(Rule::UnmatchedSuppressionComment) {
            // Index the suppressions that can suppress `RUF104` once, before scanning ranges.
            // Files with many unmatched `disable` comments but no such suppression then skip
            // the per-range scan entirely instead of rescanning every valid suppression for
            // each range; files with candidates only scan the candidates, in source order.
            let ruf104_candidates: Vec<&Suppression> = self
                .valid
                .iter()
                .filter(|suppression| self.is_unmatched_suppression_candidate(suppression))
                .collect();

            if !ruf104_candidates.is_empty() {
                for suppression in &self.valid {
                    if suppression.used.get()
                        && let SuppressionComments::Single(SuppressionComment {
                            action: SuppressionAction::Disable,
                            range,
                            ..
                        }) = &suppression.comments
                    {
                        if !suppressed_unmatched_ranges.contains(range)
                            && Self::check_unmatched_suppressed(&ruf104_candidates, *range)
                        {
                            suppressed_unmatched_ranges.insert(*range);
                        }
                    }
                }
            }
        }

        for suppression in &self.valid {
            let first_comment = suppression.comments.first();
            let key = first_comment.range;

            if process_pending_diagnostics(Some(key), grouped_diagnostic.as_ref(), context, locator)
            {
                grouped_diagnostic = None;
            }

            let code_str = suppression.code.as_str();

            let code_is_valid = code_is_valid(&suppression.code, &context.settings().external);
            let name_is_known =
                Rule::from_name(get_redirect_target(code_str).unwrap_or(code_str)).is_ok();
            let name_is_valid = is_human_readable_names_enabled(self.preview) && name_is_known;

            if !code_is_valid && !name_is_valid {
                // UnknownRuleInSuppressionComment
                let (_key, group) = grouped_diagnostic
                    .get_or_insert_with(|| (key, SuppressionDiagnostic::new(suppression)));
                group.invalid_codes.push(code_str);
                group.has_stable_rule_name |= name_is_known;
            } else if !suppression.used.get() {
                // UnusedSuppressionComment
                if !check_unused {
                    continue;
                }
                let Some(rule) = suppression.rule(self.preview) else {
                    continue; // "external" lint code, don't treat it as unused
                };

                let (_key, group) = grouped_diagnostic
                    .get_or_insert_with(|| (key, SuppressionDiagnostic::new(suppression)));

                if context.is_rule_enabled(rule) {
                    if first_comment
                        .codes_as_str(locator.contents())
                        .filter(|code| *code == code_str)
                        .count()
                        > 1
                    {
                        group.duplicated_codes.push(code_str);
                    } else {
                        group.unused_codes.push(code_str);
                    }
                } else {
                    group.disabled_codes.push(code_str);
                }
            } else if let SuppressionComments::Single(SuppressionComment {
                action: SuppressionAction::Disable,
                range,
                ..
            }) = &suppression.comments
            {
                // UnmatchedSuppressionComment
                if !suppressed_unmatched_ranges.contains(range) && unmatched_ranges.insert(range) {
                    context.report_diagnostic_if_enabled(UnmatchedSuppressionComment {}, *range);
                }
            }
        }

        process_pending_diagnostics(None, grouped_diagnostic.as_ref(), context, locator);

        if context.is_rule_enabled(Rule::InvalidSuppressionComment) {
            for error in &self.errors {
                context
                    .report_diagnostic(
                        InvalidSuppressionComment {
                            kind: InvalidSuppressionCommentKind::Error(error.kind),
                        },
                        error.range,
                    )
                    .set_fix(Fix::unsafe_edit(delete_comment(error.range, locator)));
            }
        }

        if context.is_rule_enabled(Rule::InvalidSuppressionComment) {
            for invalid in &self.invalid {
                context
                    .report_diagnostic(
                        InvalidSuppressionComment {
                            kind: InvalidSuppressionCommentKind::Invalid(invalid.kind),
                        },
                        invalid.comment.range,
                    )
                    .set_fix(Fix::unsafe_edit(delete_comment(
                        invalid.comment.range,
                        locator,
                    )));
            }
        }
    }

    fn report_suppression_codes<'a, 'b, T: Violation>(
        context: &'a LintContext<'b>,
        locator: &Locator,
        suppression: &Suppression,
        remove_codes: &[&str],
        highlight_only_code: bool,
        kind: T,
    ) -> Option<DiagnosticGuard<'a, 'b>> {
        if !context.is_rule_enabled(T::rule()) {
            return None;
        }

        let first_comment = suppression.comments.first();
        let (range, edit) = Suppressions::delete_codes_or_comment(
            locator,
            first_comment,
            remove_codes,
            highlight_only_code,
        );

        // It's unsafe to remove an entire nested comment but okay to remove a subset of its codes.
        let applicability =
            if first_comment.is_nested() && edit.range().contains_range(first_comment.range) {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };

        let mut diagnostic = context.report_custom_diagnostic(kind, range);

        let fix = if let Some(second_comment) = suppression.comments.second() {
            let (second_range, second_edit) = Suppressions::delete_codes_or_comment(
                locator,
                second_comment,
                remove_codes,
                highlight_only_code,
            );
            diagnostic.secondary_annotation_without_message(second_range);
            let applicability = if applicability.is_unsafe()
                || second_comment.is_nested()
                    && second_edit.range().contains_range(second_comment.range)
            {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };
            Fix::applicable_edits(edit, [second_edit], applicability)
        } else {
            Fix::applicable_edit(edit, applicability)
        };
        diagnostic.set_fix(fix);

        Some(diagnostic)
    }

    fn delete_codes_or_comment(
        locator: &Locator<'_>,
        comment: &SuppressionComment,
        remove_codes: &[&str],
        highlight_only_code: bool,
    ) -> (TextRange, Edit) {
        let mut range = comment.range;
        let edit = if let [code] = comment.codes.as_slice() {
            if highlight_only_code {
                range = *code;
            }
            delete_comment(comment.range, locator)
        } else if let [remove_code] = remove_codes {
            let code_index = comment
                .codes
                .iter()
                .position(|range| locator.slice(range) == *remove_code)
                .unwrap();
            if highlight_only_code {
                range = comment.codes[code_index];
            }
            let code_range = if code_index < (comment.codes.len() - 1) {
                TextRange::new(
                    comment.codes[code_index].start(),
                    comment.codes[code_index + 1].start(),
                )
            } else {
                TextRange::new(
                    comment.codes[code_index - 1].end(),
                    comment.codes[code_index].end(),
                )
            };
            Edit::range_deletion(code_range)
        } else {
            let [first, .., last] = comment.codes.as_slice() else {
                unreachable!("suppression comment without codes");
            };
            let code_range = TextRange::new(first.start(), last.end());
            let remaining = comment
                .codes_as_str(locator.contents())
                .filter(|code| !remove_codes.contains(code))
                .dedup()
                .join(", ");

            if remaining.is_empty() {
                delete_comment(comment.range, locator)
            } else {
                Edit::range_replacement(remaining, code_range)
            }
        };
        (range, edit)
    }
}

struct SuppressionsBuilder<'a> {
    source: &'a str,
    settings: &'a LinterSettings,

    valid: Vec<Suppression>,
    invalid: Vec<InvalidSuppression>,

    pending: Vec<PendingSuppressionComment<'a>>,
}

impl<'a> SuppressionsBuilder<'a> {
    fn new(source: &'a str, settings: &'a LinterSettings) -> Self {
        Self {
            source,
            settings,
            valid: Vec::new(),
            invalid: Vec::new(),
            pending: Vec::new(),
        }
    }

    fn load_from_tokens(mut self, tokens: &Tokens, indexer: &Indexer) -> Suppressions {
        let mut indents: Vec<&str> = vec![];
        let mut errors = Vec::new();

        let mut suppressions = indexer
            .comment_ranges()
            .iter()
            .copied()
            .flat_map(|comment_range| SuppressionParser::new(self.source, comment_range))
            .filter_map(|comment| match comment {
                Ok(comment) => Some(comment),
                Err(ParseError {
                    kind: ParseErrorKind::NotASuppression,
                    ..
                }) => None,
                Err(error) => {
                    errors.push(error);
                    None
                }
            })
            .peekable();

        'comments: while let Some(suppression) = suppressions.peek() {
            indents.clear();

            // Standalone suppression comments
            if self.register_standalone_suppression(suppression, tokens) {
                suppressions.next();
                continue;
            }

            // Matched suppression comments
            let (before, after) = tokens.split_at(suppression.token_range.start());

            let mut count = 0;
            let last_indent = before
                .iter()
                .rfind(|token| {
                    // look for the last indent not matched by a dedent
                    count += match token.kind() {
                        TokenKind::Dedent => 1,
                        TokenKind::Indent => -1,
                        _ => return false,
                    };
                    token.kind() == TokenKind::Indent && count < 0
                })
                .map_or_default(|token| self.source.slice(token));

            indents.push(last_indent);

            // Iterate through tokens, tracking indentation, filtering trailing comments, and then
            // looking for matching comments from the previous block when reaching a dedent token.
            for (token_index, token) in after.iter().enumerate() {
                let current_indent = indents.last().copied().unwrap_or_default();
                match token.kind() {
                    TokenKind::Indent => {
                        indents.push(self.source.slice(token));
                    }
                    TokenKind::Dedent => {
                        self.match_comments(current_indent, token.range());

                        indents.pop();

                        if indents.is_empty() || self.pending.is_empty() {
                            continue 'comments;
                        }
                    }
                    TokenKind::Comment => {
                        while let Some(suppression) = suppressions
                            .next_if(|suppression| suppression.token_range == token.range())
                        {
                            if self.register_standalone_suppression(&suppression, tokens) {
                                continue;
                            }

                            let Some(indent) =
                                indentation_at_offset(suppression.range.start(), self.source)
                            else {
                                // trailing suppressions are not supported
                                self.invalid.push(InvalidSuppression {
                                    kind: InvalidSuppressionKind::Trailing,
                                    comment: suppression,
                                });
                                continue;
                            };

                            // comment matches current block's indentation, or precedes an indent/dedent token
                            if indent == current_indent
                                || after[token_index..]
                                    .iter()
                                    .find(|t| !t.kind().is_trivia())
                                    .is_some_and(|t| {
                                        matches!(t.kind(), TokenKind::Dedent | TokenKind::Indent)
                                    })
                            {
                                self.pending.push(PendingSuppressionComment {
                                    indent,
                                    comment: suppression,
                                });
                            } else {
                                // weirdly indented? ¯\_(ツ)_/¯
                                self.invalid.push(InvalidSuppression {
                                    kind: InvalidSuppressionKind::Indentation,
                                    comment: suppression,
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        self.match_comments("", TextRange::up_to(self.source.text_len()));

        self.valid.sort_unstable_by(|a, b| {
            (
                a.comments.first().action,
                a.comments.first().range.start(),
                &a.code,
            )
                .cmp(&(
                    b.comments.first().action,
                    b.comments.first().range.start(),
                    &b.code,
                ))
        });

        Suppressions {
            valid: self.valid,
            invalid: self.invalid,
            errors,
            preview: self.settings.preview,
        }
    }

    /// Handles a single-comment suppression like `ruff: ignore` or `ruff: file-ignore` and returns
    /// `true` if such a comment was found.
    fn register_standalone_suppression(
        &mut self,
        suppression: &SuppressionComment,
        tokens: &Tokens,
    ) -> bool {
        match suppression.action {
            SuppressionAction::Ignore => {
                let (before, after) = tokens.split_at(suppression.token_range.start());
                let range =
                    if indentation_at_offset(suppression.range.start(), self.source).is_some() {
                        // own-line ignore
                        let mut range =
                            Self::standalone_comment_range(suppression.range, before, after);

                        // Allow an ignore to suppress diagnostics on a leading shebang.
                        if let Some(shebang) = leading_shebang_range(self.source, tokens)
                            && shebang.end() == self.source.line_start(suppression.range.start())
                        {
                            range = shebang.cover(range);
                        }

                        range
                    } else {
                        // trailing ignore
                        self.trailing_comment_range(suppression.token_range, before)
                    };
                for code in suppression.codes_as_str(self.source) {
                    self.valid.push(Suppression {
                        code: code.into(),
                        range,
                        used: false.into(),
                        comments: SuppressionComments::Single(suppression.clone()),
                    });
                }
                true
            }
            SuppressionAction::FileIgnore => {
                match indentation_at_offset(suppression.range.start(), self.source) {
                    // Module scope
                    Some("") => {
                        let range = TextRange::up_to(self.source.text_len());
                        for code in suppression.codes_as_str(self.source) {
                            self.valid.push(Suppression {
                                code: code.into(),
                                range,
                                used: false.into(),
                                comments: SuppressionComments::Single(suppression.clone()),
                            });
                        }
                    }
                    // Indented/inside block
                    Some(_) => {
                        self.invalid.push(InvalidSuppression {
                            kind: InvalidSuppressionKind::NotModuleScope,
                            comment: suppression.clone(),
                        });
                    }
                    // Trailing
                    None => {
                        self.invalid.push(InvalidSuppression {
                            kind: InvalidSuppressionKind::Trailing,
                            comment: suppression.clone(),
                        });
                    }
                }
                true
            }
            SuppressionAction::Disable | SuppressionAction::Enable => false,
        }
    }

    fn match_comments(&mut self, current_indent: &str, dedent_range: TextRange) {
        let mut comment_index = 0;

        // for each pending comment, search for matching comments at the same indentation level,
        // generate range suppressions for any matches, and then discard any unmatched comments
        // from the outgoing indentation block
        while comment_index < self.pending.len() {
            let comment = &self.pending[comment_index];

            // skip comments from an outer indentation level
            if comment.indent.text_len() < current_indent.text_len() {
                comment_index += 1;
                continue;
            }

            // find the first matching comment
            if let Some(other_index) = self.pending[comment_index + 1..]
                .iter()
                .position(|other| comment.matches(other, self.source))
            {
                // offset from current candidate
                let other_index = comment_index + 1 + other_index;
                let other = &self.pending[other_index];

                // record a combined range suppression from the matching comments
                let combined_range =
                    TextRange::new(comment.comment.range.start(), other.comment.range.end());
                for code in comment.comment.codes_as_str(self.source) {
                    self.valid.push(Suppression {
                        code: code.into(),
                        range: combined_range,
                        comments: SuppressionComments::DisableEnable(
                            comment.comment.clone(),
                            other.comment.clone(),
                        ),
                        used: false.into(),
                    });
                }

                // remove both comments from further consideration
                self.pending.remove(other_index);
                self.pending.remove(comment_index);
            } else if matches!(comment.comment.action, SuppressionAction::Disable) {
                // treat "disable" comments without a matching "enable" as *implicitly* matched
                // to the end of the current indentation level
                let implicit_range =
                    TextRange::new(comment.comment.range.start(), dedent_range.end());
                for code in comment.comment.codes_as_str(self.source) {
                    self.valid.push(Suppression {
                        code: code.into(),
                        range: implicit_range,
                        comments: SuppressionComments::Single(comment.comment.clone()),
                        used: false.into(),
                    });
                }
                self.pending.remove(comment_index);
            } else {
                self.invalid.push(InvalidSuppression {
                    kind: InvalidSuppressionKind::Unmatched,
                    comment: self.pending.remove(comment_index).comment,
                });
            }
        }
    }

    /// Find the relevant range to cover for own-line suppression comments
    ///
    /// When placed above a "logical line", either a single- or multi-line statement or
    /// suite header, this should return the range from the start of the comment to the end
    /// of the entire logical line:
    ///
    /// ```py
    ///
    /// # V--- from here
    /// # ruff: ignore[code]
    /// foo = [
    ///     1,
    ///     2,
    /// ]
    /// # ^--- to here
    ///
    /// # V--- from here
    /// # ruff: ignore[code]
    /// def foo(
    ///     arg1,
    ///     arg2,
    /// ):
    /// # ^--- to here
    ///     pass
    ///
    /// ```
    ///
    /// When placed "inside" of a logical line, ie, above any line within a multi-line statement
    /// or suite header, this should return only the range from the start of the comment to the
    /// end of the next "physical" (non-comment) line:
    ///
    /// ```py
    ///
    /// foo = [
    ///     # V--- from here
    ///     # ruff: ignore[code]
    ///     1,
    ///     # ^--- to here
    ///     2,
    /// ]
    ///
    /// ```
    fn standalone_comment_range(range: TextRange, before: &[Token], after: &[Token]) -> TextRange {
        let mut end = range.end();
        let mut is_inner_comment = false;

        // Look backwards. If the next non-trivia token is a Newline, then this is above the logical
        // line, otherwise this is "inside" of a multi-line statement or header.
        for prev_token in before.iter().rev() {
            match prev_token.kind() {
                TokenKind::Newline => {
                    break;
                }
                TokenKind::NonLogicalNewline | TokenKind::Comment => {}
                _ => {
                    is_inner_comment = true;
                    break;
                }
            }
        }

        // Look forward. If this is an "inner" comment, then find the end of the next line that
        // isn't a comment (nb: the tokens start with the suppression comment, which potentially
        // gets its own NonLogicalNewline). Otherwise, find the end of the statement or header
        // by stopping at the next Newline token.
        let mut is_blank_or_comment_only = true;
        let mut seen_nonlogical_newline = false;
        for next_token in after {
            match next_token.kind() {
                TokenKind::Newline => {
                    end = next_token.start();
                    break;
                }
                TokenKind::Comment => {}
                TokenKind::NonLogicalNewline if is_inner_comment => {
                    end = next_token.start();
                    if seen_nonlogical_newline && !is_blank_or_comment_only {
                        break;
                    }
                    seen_nonlogical_newline = true;
                    is_blank_or_comment_only = true;
                }
                _ => {
                    is_blank_or_comment_only = false;
                    end = next_token.end();
                }
            }
        }

        TextRange::new(range.start(), end)
    }

    /// Find the relevant range to cover for trailing end-of-line suppression comments
    ///
    /// When placed on a single line statement, or "inside" of a logical line, ie, at the end of
    /// any line within a multi-line statement or suite header, this should return only the range
    /// of that same line, including any trailing comments:
    ///
    /// ```py
    /// # V-- from here
    /// foo = 1  # ruff: ignore[code]
    /// # to here ------------------^
    ///
    /// foo = [
    ///     # V--- from here
    ///     1,  # ruff: ignore[code]
    ///     # to here -------------^
    /// ]
    /// ```
    ///
    /// When placed at the end of a multi-line string, this should return the entire range of the
    /// logical line, including any trailing comments:
    ///
    /// ```py
    ///
    /// # V--- from here
    /// value = """
    ///     some text
    /// """  # ruff: ignore[code]
    /// # to here --------------^
    ///
    /// ```
    ///
    fn trailing_comment_range(&self, range: TextRange, before: &[Token]) -> TextRange {
        let mut start = range.start();

        // Look backward to find the previous newline.
        for prev_token in before.iter().rev() {
            match prev_token.kind() {
                TokenKind::Newline | TokenKind::NonLogicalNewline => {
                    break;
                }
                _ => {
                    start = prev_token.start();
                }
            }
        }

        // Until the end of the line.
        let end = self.source.line_end(range.end());

        TextRange::new(start, end)
    }
}

#[derive(Copy, Clone, Debug, Eq, Error, PartialEq)]
pub(crate) enum ParseErrorKind {
    #[error("not a suppression comment")]
    NotASuppression,

    #[error("comment doesn't start with `#`")]
    CommentWithoutHash,

    #[error("unknown ruff directive")]
    UnknownAction,

    #[error("missing suppression codes like `[E501, ...]`")]
    MissingCodes,

    #[error("missing closing bracket")]
    MissingBracket,

    #[error("missing comma between codes")]
    MissingComma,

    #[error("invalid error code")]
    InvalidCode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ParseError {
    kind: ParseErrorKind,
    range: TextRange,
}

impl ParseError {
    fn new(kind: ParseErrorKind, range: TextRange) -> Self {
        Self { kind, range }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.kind.fmt(f)
    }
}

impl Error for ParseError {}

struct SuppressionParser<'src> {
    cursor: Cursor<'src>,
    range: TextRange,
}

impl<'src> SuppressionParser<'src> {
    fn new(source: &'src str, range: TextRange) -> Self {
        let cursor = Cursor::new(&source[range]);
        Self { cursor, range }
    }

    fn parse_comment(&mut self) -> Result<SuppressionComment, ParseError> {
        let comment_start = self.offset();

        match self.parse_comment_inner(comment_start) {
            Ok(comment) => Ok(comment),
            Err(kind) => {
                self.cursor.eat_while(|c| c != '#');
                Err(ParseError::new(
                    kind,
                    TextRange::new(comment_start, self.offset()),
                ))
            }
        }
    }

    fn parse_comment_inner(
        &mut self,
        comment_start: TextSize,
    ) -> Result<SuppressionComment, ParseErrorKind> {
        self.cursor.start_token();

        if !self.cursor.eat_char('#') {
            return Err(ParseErrorKind::CommentWithoutHash);
        }

        self.eat_whitespace();

        let action = self.eat_action()?;
        let codes = self.eat_codes()?;
        if codes.is_empty() {
            return Err(ParseErrorKind::MissingCodes);
        }

        self.eat_whitespace();

        let reason_start = self.offset();

        // Consume the comment until its end or until the next "sub-comment" starts.
        self.cursor.eat_while(|c| c != '#');

        let reason = TextRange::new(reason_start, self.offset());

        Ok(SuppressionComment {
            range: TextRange::new(comment_start, self.offset()),
            token_range: self.range,
            action,
            codes,
            reason,
        })
    }

    fn eat_action(&mut self) -> Result<SuppressionAction, ParseErrorKind> {
        if !self.cursor.as_str().starts_with("ruff") {
            return Err(ParseErrorKind::NotASuppression);
        }

        self.cursor.skip_bytes("ruff".len());
        self.eat_whitespace();

        if !self.cursor.eat_char(':') {
            return Err(ParseErrorKind::NotASuppression);
        }
        self.eat_whitespace();

        if self.cursor.as_str().starts_with("disable") {
            self.cursor.skip_bytes("disable".len());
            Ok(SuppressionAction::Disable)
        } else if self.cursor.as_str().starts_with("enable") {
            self.cursor.skip_bytes("enable".len());
            Ok(SuppressionAction::Enable)
        } else if self.cursor.as_str().starts_with("file-ignore") {
            self.cursor.skip_bytes("file-ignore".len());
            Ok(SuppressionAction::FileIgnore)
        } else if self.cursor.as_str().starts_with("ignore") {
            self.cursor.skip_bytes("ignore".len());
            Ok(SuppressionAction::Ignore)
        } else if self.cursor.as_str().starts_with("noqa")
            || self.cursor.as_str().starts_with("isort")
        {
            // alternate suppression variants, ignore for now
            Err(ParseErrorKind::NotASuppression)
        } else {
            Err(ParseErrorKind::UnknownAction)
        }
    }

    fn eat_codes(&mut self) -> Result<SmallVec<[TextRange; 2]>, ParseErrorKind> {
        self.eat_whitespace();
        if !self.cursor.eat_char('[') {
            return Err(ParseErrorKind::MissingCodes);
        }

        let mut codes: SmallVec<[TextRange; 2]> = smallvec![];

        loop {
            if self.cursor.is_eof() {
                return Err(ParseErrorKind::MissingBracket);
            }

            self.eat_whitespace();

            if self.cursor.eat_char(']') {
                break Ok(codes);
            }

            let code_start = self.offset();
            if !self.eat_word() {
                return Err(ParseErrorKind::InvalidCode);
            }

            codes.push(TextRange::new(code_start, self.offset()));

            self.eat_whitespace();
            if !self.cursor.eat_char(',') {
                if self.cursor.eat_char(']') {
                    break Ok(codes);
                }

                return if self.cursor.is_eof() {
                    Err(ParseErrorKind::MissingBracket)
                } else {
                    Err(ParseErrorKind::MissingComma)
                };
            }
        }
    }

    fn eat_whitespace(&mut self) -> bool {
        if self.cursor.eat_if(char::is_whitespace) {
            self.cursor.eat_while(char::is_whitespace);
            true
        } else {
            false
        }
    }

    fn eat_word(&mut self) -> bool {
        if self.cursor.eat_if(char::is_alphabetic) {
            // Allow `:` for better error recovery when someone uses `lint:code` instead of just `code`.
            self.cursor
                .eat_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ':'));
            true
        } else {
            false
        }
    }

    fn offset(&self) -> TextSize {
        self.range.start() + self.range.len() - self.cursor.text_len()
    }
}

impl Iterator for SuppressionParser<'_> {
    type Item = Result<SuppressionComment, ParseError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor.is_eof() {
            return None;
        }

        Some(self.parse_comment())
    }
}

/// Returns the range of the rule identifier at `offset` within a `noqa` or Ruff suppression
/// comment.
pub fn rule_identifier_range_at_offset(
    source: &str,
    comment_range: TextRange,
    offset: TextSize,
) -> Option<TextRange> {
    crate::noqa::rule_identifier_range_at_offset(source, comment_range, offset).or_else(|| {
        SuppressionParser::new(source, comment_range)
            .filter_map(Result::ok)
            .flat_map(|comment| comment.codes)
            .find(|range| range.contains(offset))
    })
}

#[cfg(test)]
mod tests {
    use std::fmt::{self, Formatter};

    use insta::assert_debug_snapshot;
    use itertools::Itertools;
    use ruff_python_index::Indexer;
    use ruff_python_parser::{Mode, ParseOptions, parse};
    use ruff_text_size::{TextLen, TextRange, TextSize};
    use similar::DiffableStr;

    use crate::{
        settings::LinterSettings,
        suppression::{
            InvalidSuppression, ParseError, Suppression, SuppressionAction, SuppressionComment,
            SuppressionParser, Suppressions,
        },
    };

    #[test]
    fn no_suppression() {
        let source = "
# this is a comment
print('hello')
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @"
        Suppressions {
            valid: [],
            invalid: [],
            errors: [],
        }
        ",
        );
    }

    #[test]
    fn file_level_suppression() {
        let source = "
# ruff: noqa F401
print('hello')
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @"
        Suppressions {
            valid: [],
            invalid: [],
            errors: [],
        }
        ",
        );
    }

    #[test]
    fn single_range_suppression() {
        let source = "
# ruff: disable[foo]
print('hello')
# ruff: enable[foo]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo]\nprint('hello')\n# ruff: enable[foo]",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo]",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo]",
                        action: Enable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn single_range_suppression_after_dedent() {
        let source = "
def outer():
    def inner():
        pass

    # ruff: disable[foo]
    print('hello')
    # ruff: enable[foo]

# ruff: disable[bar]
print('hello')
# ruff: enable[bar]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo]\n    print('hello')\n    # ruff: enable[foo]",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo]",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo]",
                        action: Enable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[bar]\nprint('hello')\n# ruff: enable[bar]",
                    code: "bar",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[bar]",
                        action: Disable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[bar]",
                        action: Enable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn single_range_suppression_implicit_match() {
        let source = "
# ruff: disable[foo]
print('hello')

def foo():
    # ruff: disable[bar]
    print('hello')

";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo]\nprint('hello')\n\ndef foo():\n    # ruff: disable[bar]\n    print('hello')\n\n",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo]",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "# ruff: disable[bar]\n    print('hello')\n\n",
                    code: "bar",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[bar]",
                        action: Disable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn nested_range_suppressions() {
        let source = "
class Foo:
    # ruff: disable[foo]
    def bar(self):
        # ruff: disable[bar]
        print('hello')
        # ruff: enable[bar]
    # ruff: enable[foo]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo]\n    def bar(self):\n        # ruff: disable[bar]\n        print('hello')\n        # ruff: enable[bar]\n    # ruff: enable[foo]",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo]",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo]",
                        action: Enable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[bar]\n        print('hello')\n        # ruff: enable[bar]",
                    code: "bar",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[bar]",
                        action: Disable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[bar]",
                        action: Enable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn interleaved_range_suppressions() {
        let source = "
def foo():
    # ruff: disable[foo]
    print('hello')
    # ruff: disable[bar]
    print('hello')
    # ruff: enable[foo]
    print('hello')
    # ruff: enable[bar]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo]\n    print('hello')\n    # ruff: disable[bar]\n    print('hello')\n    # ruff: enable[foo]",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo]",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo]",
                        action: Enable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[bar]\n    print('hello')\n    # ruff: enable[foo]\n    print('hello')\n    # ruff: enable[bar]",
                    code: "bar",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[bar]",
                        action: Disable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[bar]",
                        action: Enable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn range_suppression_two_codes() {
        let source = "
# ruff: disable[foo, bar]
print('hello')
# ruff: enable[foo, bar]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo, bar]\nprint('hello')\n# ruff: enable[foo, bar]",
                    code: "bar",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo, bar]",
                        action: Disable,
                        codes: [
                            "foo",
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo, bar]",
                        action: Enable,
                        codes: [
                            "foo",
                            "bar",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[foo, bar]\nprint('hello')\n# ruff: enable[foo, bar]",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo, bar]",
                        action: Disable,
                        codes: [
                            "foo",
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo, bar]",
                        action: Enable,
                        codes: [
                            "foo",
                            "bar",
                        ],
                        reason: "",
                    },
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn range_suppression_unmatched() {
        let source = "
# ruff: disable[foo]
print('hello')
# ruff: enable[bar]
print('world')
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo]\nprint('hello')\n# ruff: enable[bar]\nprint('world')\n",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo]",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [
                InvalidSuppression {
                    kind: Unmatched,
                    comment: SuppressionComment {
                        text: "# ruff: enable[bar]",
                        action: Enable,
                        codes: [
                            "bar",
                        ],
                        reason: "",
                    },
                },
            ],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn range_suppression_unordered() {
        let source = "
# ruff: disable[foo, bar]
print('hello')
# ruff: enable[bar, foo]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo, bar]\nprint('hello')\n# ruff: enable[bar, foo]\n",
                    code: "bar",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo, bar]",
                        action: Disable,
                        codes: [
                            "foo",
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "# ruff: disable[foo, bar]\nprint('hello')\n# ruff: enable[bar, foo]\n",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo, bar]",
                        action: Disable,
                        codes: [
                            "foo",
                            "bar",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [
                InvalidSuppression {
                    kind: Unmatched,
                    comment: SuppressionComment {
                        text: "# ruff: enable[bar, foo]",
                        action: Enable,
                        codes: [
                            "bar",
                            "foo",
                        ],
                        reason: "",
                    },
                },
            ],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn range_suppression_extra_disable() {
        let source = "
# ruff: disable[foo] first
print('hello')
# ruff: disable[foo] second
print('hello')
# ruff: enable[foo]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[foo] first\nprint('hello')\n# ruff: disable[foo] second\nprint('hello')\n# ruff: enable[foo]",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo] first",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "first",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[foo]",
                        action: Enable,
                        codes: [
                            "foo",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[foo] second\nprint('hello')\n# ruff: enable[foo]\n",
                    code: "foo",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[foo] second",
                        action: Disable,
                        codes: [
                            "foo",
                        ],
                        reason: "second",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn combined_range_suppressions() {
        let source = "
# ruff: noqa  # ignored

# comment here
print('hello')  # ruff: disable[phi] trailing

# ruff: disable[alpha]
def foo():
    # ruff: disable[beta,gamma]
    if True:
        # ruff: disable[delta] unmatched
        pass
    # ruff: enable[beta,gamma]
# ruff: enable[alpha]

# ruff: disable  # parse error!
def bar():
    # ruff: disable[zeta] unmatched
    pass
# ruff: enable[zeta] underindented
    pass
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: disable[alpha]\ndef foo():\n    # ruff: disable[beta,gamma]\n    if True:\n        # ruff: disable[delta] unmatched\n        pass\n    # ruff: enable[beta,gamma]\n# ruff: enable[alpha]",
                    code: "alpha",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[alpha]",
                        action: Disable,
                        codes: [
                            "alpha",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[alpha]",
                        action: Enable,
                        codes: [
                            "alpha",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[beta,gamma]\n    if True:\n        # ruff: disable[delta] unmatched\n        pass\n    # ruff: enable[beta,gamma]",
                    code: "beta",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[beta,gamma]",
                        action: Disable,
                        codes: [
                            "beta",
                            "gamma",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[beta,gamma]",
                        action: Enable,
                        codes: [
                            "beta",
                            "gamma",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[beta,gamma]\n    if True:\n        # ruff: disable[delta] unmatched\n        pass\n    # ruff: enable[beta,gamma]",
                    code: "gamma",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[beta,gamma]",
                        action: Disable,
                        codes: [
                            "beta",
                            "gamma",
                        ],
                        reason: "",
                    },
                    enable_comment: SuppressionComment {
                        text: "# ruff: enable[beta,gamma]",
                        action: Enable,
                        codes: [
                            "beta",
                            "gamma",
                        ],
                        reason: "",
                    },
                },
                Suppression {
                    covered_source: "# ruff: disable[delta] unmatched\n        pass\n    # ruff: enable[beta,gamma]\n# ruff: enable[alpha]\n\n# ruff: disable  # parse error!\n",
                    code: "delta",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[delta] unmatched",
                        action: Disable,
                        codes: [
                            "delta",
                        ],
                        reason: "unmatched",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "# ruff: disable[zeta] unmatched\n    pass\n# ruff: enable[zeta] underindented\n    pass\n",
                    code: "zeta",
                    disable_comment: SuppressionComment {
                        text: "# ruff: disable[zeta] unmatched",
                        action: Disable,
                        codes: [
                            "zeta",
                        ],
                        reason: "unmatched",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [
                InvalidSuppression {
                    kind: Trailing,
                    comment: SuppressionComment {
                        text: "# ruff: disable[phi] trailing",
                        action: Disable,
                        codes: [
                            "phi",
                        ],
                        reason: "trailing",
                    },
                },
                InvalidSuppression {
                    kind: Indentation,
                    comment: SuppressionComment {
                        text: "# ruff: enable[zeta] underindented",
                        action: Enable,
                        codes: [
                            "zeta",
                        ],
                        reason: "underindented",
                    },
                },
            ],
            errors: [
                ParseError {
                    text: "# ruff: disable  ",
                    kind: MissingCodes,
                },
            ],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_trailing_one_line() {
        let source = "
print('hello')  # ruff:ignore[code]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "print('hello')  # ruff:ignore[code]",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_trailing_first_line() {
        let source = "
print(  # ruff:ignore[code]
    'hello'
)
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "print(  # ruff:ignore[code]",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_trailing_inner_line() {
        let source = "
print(
    'hello'  # ruff:ignore[code]
)
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "'hello'  # ruff:ignore[code]",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_trailing_last_line() {
        let source = "
print(
    'hello'
)  # ruff:ignore[code]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: ")  # ruff:ignore[code]",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_standalone_single_line() {
        let source = "
# ruff:ignore[code]
print('hello')
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff:ignore[code]\nprint('hello')",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_standalone_stacked() {
        let source = "
# ruff:ignore[code]
# intermediate comment
# ruff:ignore[something]
# another comment
print('hello')
print('goodbye')
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff:ignore[code]\n# intermediate comment\n# ruff:ignore[something]\n# another comment\nprint('hello')",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "# ruff:ignore[something]\n# another comment\nprint('hello')",
                    code: "something",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[something]",
                        action: Ignore,
                        codes: [
                            "something",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_standalone_multiline_top() {
        let source = "
# ruff:ignore[code]
print(
    'hello'
)
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff:ignore[code]\nprint(\n    'hello'\n)",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_standalone_multiline_inner() {
        let source = "
print(
    # ruff:ignore[code]
    'hello'
)
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff:ignore[code]\n    'hello'",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[code]",
                        action: Ignore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn ignore_suppression_combined() {
        let source = "
print('hello')  # ruff:ignore[alpha]

# ruff:ignore[beta]
def foo(
    arg1,
    # ruff:ignore[gamma]
    # stacked
    arg2,
):
    print(  # ruff:ignore[delta]
        'hello'
    )

bar = [
    1,
]  # ruff:ignore[epsilon]
";
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "print('hello')  # ruff:ignore[alpha]",
                    code: "alpha",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[alpha]",
                        action: Ignore,
                        codes: [
                            "alpha",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "# ruff:ignore[beta]\ndef foo(\n    arg1,\n    # ruff:ignore[gamma]\n    # stacked\n    arg2,\n):",
                    code: "beta",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[beta]",
                        action: Ignore,
                        codes: [
                            "beta",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "# ruff:ignore[gamma]\n    # stacked\n    arg2,",
                    code: "gamma",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[gamma]",
                        action: Ignore,
                        codes: [
                            "gamma",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "    print(  # ruff:ignore[delta]",
                    code: "delta",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[delta]",
                        action: Ignore,
                        codes: [
                            "delta",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "]  # ruff:ignore[epsilon]",
                    code: "epsilon",
                    disable_comment: SuppressionComment {
                        text: "# ruff:ignore[epsilon]",
                        action: Ignore,
                        codes: [
                            "epsilon",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn file_ignore_suppression_single() {
        let source = r#"
print("start")
# ruff:file-ignore[code]
print("end")
        "#;
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "\nprint(\"start\")\n# ruff:file-ignore[code]\nprint(\"end\")\n        ",
                    code: "code",
                    disable_comment: SuppressionComment {
                        text: "# ruff:file-ignore[code]",
                        action: FileIgnore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn file_ignore_suppression_multiple() {
        let source = r#"
print("start")
# ruff:file-ignore[alpha, beta]
# ruff:file-ignore[gamma]
print("end")
        "#;
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "\nprint(\"start\")\n# ruff:file-ignore[alpha, beta]\n# ruff:file-ignore[gamma]\nprint(\"end\")\n        ",
                    code: "alpha",
                    disable_comment: SuppressionComment {
                        text: "# ruff:file-ignore[alpha, beta]",
                        action: FileIgnore,
                        codes: [
                            "alpha",
                            "beta",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "\nprint(\"start\")\n# ruff:file-ignore[alpha, beta]\n# ruff:file-ignore[gamma]\nprint(\"end\")\n        ",
                    code: "beta",
                    disable_comment: SuppressionComment {
                        text: "# ruff:file-ignore[alpha, beta]",
                        action: FileIgnore,
                        codes: [
                            "alpha",
                            "beta",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
                Suppression {
                    covered_source: "\nprint(\"start\")\n# ruff:file-ignore[alpha, beta]\n# ruff:file-ignore[gamma]\nprint(\"end\")\n        ",
                    code: "gamma",
                    disable_comment: SuppressionComment {
                        text: "# ruff:file-ignore[gamma]",
                        action: FileIgnore,
                        codes: [
                            "gamma",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn file_ignore_suppression_trailing() {
        let source = r#"
print("hello")  # ruff:file-ignore[code]
        "#;
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [],
            invalid: [
                InvalidSuppression {
                    kind: Trailing,
                    comment: SuppressionComment {
                        text: "# ruff:file-ignore[code]",
                        action: FileIgnore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                },
            ],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn file_ignore_suppression_indented() {
        let source = r#"
def foo():
    # ruff:file-ignore[code]
    pass
        "#;
        assert_debug_snapshot!(
            Suppressions::debug(source),
            @r##"
        Suppressions {
            valid: [],
            invalid: [
                InvalidSuppression {
                    kind: NotModuleScope,
                    comment: SuppressionComment {
                        text: "# ruff:file-ignore[code]",
                        action: FileIgnore,
                        codes: [
                            "code",
                        ],
                        reason: "",
                    },
                },
            ],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn parse_unrelated_comment() {
        assert_debug_snapshot!(
            parse_suppression_comment("# hello world"),
            @"
        Err(
            ParseError {
                kind: NotASuppression,
                range: 0..13,
            },
        )
        ",
        );
    }

    #[test]
    fn parse_invalid_action() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: lol[hi]"),
            @"
        Err(
            ParseError {
                kind: UnknownAction,
                range: 0..15,
            },
        )
        ",
        );
    }

    #[test]
    fn parse_missing_codes() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable"),
            @"
        Err(
            ParseError {
                kind: MissingCodes,
                range: 0..15,
            },
        )
        ",
        );
    }

    #[test]
    fn parse_empty_codes() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable[]"),
            @"
        Err(
            ParseError {
                kind: MissingCodes,
                range: 0..17,
            },
        )
        ",
        );
    }

    #[test]
    fn parse_missing_bracket() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable[foo"),
            @"
        Err(
            ParseError {
                kind: MissingBracket,
                range: 0..19,
            },
        )
        ",
        );
    }

    #[test]
    fn parse_missing_comma() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable[foo bar]"),
            @"
        Err(
            ParseError {
                kind: MissingComma,
                range: 0..24,
            },
        )
        ",
        );
    }

    #[test]
    fn disable_single_code() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable[foo]"),
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: disable[foo]",
                action: Disable,
                codes: [
                    "foo",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn disable_single_code_with_reason() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable[foo] I like bar better"),
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: disable[foo] I like bar better",
                action: Disable,
                codes: [
                    "foo",
                ],
                reason: "I like bar better",
            },
        )
        "##,
        );
    }

    #[test]
    fn disable_multiple_codes() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: disable[foo, bar]"),
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: disable[foo, bar]",
                action: Disable,
                codes: [
                    "foo",
                    "bar",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn enable_single_code() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: enable[some-thing]"),
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: enable[some-thing]",
                action: Enable,
                codes: [
                    "some-thing",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn ignore_single_code() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: ignore[code]"),
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: ignore[code]",
                action: Ignore,
                codes: [
                    "code",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn file_ignore_single_code() {
        assert_debug_snapshot!(
            parse_suppression_comment("# ruff: file-ignore[code]"),
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: file-ignore[code]",
                action: FileIgnore,
                codes: [
                    "code",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn trailing_comment() {
        let source = "print('hello world')  # ruff: enable[some-thing]";
        let comment = parse_suppression_comment(source);
        assert_debug_snapshot!(
            comment,
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: enable[some-thing]",
                action: Enable,
                codes: [
                    "some-thing",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn indented_comment() {
        let source = "    # ruff: enable[some-thing]";
        let comment = parse_suppression_comment(source);
        assert_debug_snapshot!(
            comment,
            @r##"
        Ok(
            SuppressionComment {
                text: "# ruff: enable[some-thing]",
                action: Enable,
                codes: [
                    "some-thing",
                ],
                reason: "",
            },
        )
        "##,
        );
    }

    #[test]
    fn trailing_comment_own_line_ignore() {
        let source = "# ruff: ignore[some-thing]
x = 1 # trailing";
        let comment = Suppressions::debug(source);
        assert_debug_snapshot!(
            comment,
            @r##"
        Suppressions {
            valid: [
                Suppression {
                    covered_source: "# ruff: ignore[some-thing]\nx = 1 # trailing",
                    code: "some-thing",
                    disable_comment: SuppressionComment {
                        text: "# ruff: ignore[some-thing]",
                        action: Ignore,
                        codes: [
                            "some-thing",
                        ],
                        reason: "",
                    },
                    enable_comment: None,
                },
            ],
            invalid: [],
            errors: [],
        }
        "##,
        );
    }

    #[test]
    fn comment_attributes() {
        let source = "# ruff: disable[foo, bar] hello world";
        let mut parser =
            SuppressionParser::new(source, TextRange::new(0.into(), source.text_len()));
        let comment = parser.parse_comment().unwrap();
        assert_eq!(comment.action, SuppressionAction::Disable);
        assert_eq!(
            comment
                .codes
                .into_iter()
                .map(|range| { source.slice(range.into()) })
                .collect::<Vec<_>>(),
            ["foo", "bar"]
        );
        assert_eq!(source.slice(comment.reason.into()), "hello world");
    }

    /// Parse a single suppression comment for testing
    fn parse_suppression_comment(
        source: &'_ str,
    ) -> Result<DebugSuppressionComment<'_>, ParseError> {
        let offset = TextSize::new(source.find('#').unwrap_or(0).try_into().unwrap());
        let mut parser = SuppressionParser::new(source, TextRange::new(offset, source.text_len()));
        match parser.parse_comment() {
            Ok(comment) => Ok(DebugSuppressionComment {
                source,
                comment: Some(comment),
            }),
            Err(error) => Err(error),
        }
    }

    impl Suppressions {
        /// Parse all suppressions and errors in a module for testing
        fn debug(source: &'_ str) -> DebugSuppressions<'_> {
            let parsed = parse(source, ParseOptions::from(Mode::Module)).unwrap();
            let indexer = Indexer::from_tokens(parsed.tokens(), source);
            let suppressions = Suppressions::from_tokens(
                source,
                parsed.tokens(),
                &indexer,
                &LinterSettings::default().with_preview_mode(),
            );
            DebugSuppressions {
                source,
                suppressions,
            }
        }
    }

    struct DebugSuppressions<'a> {
        source: &'a str,
        suppressions: Suppressions,
    }

    impl fmt::Debug for DebugSuppressions<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.debug_struct("Suppressions")
                .field(
                    "valid",
                    &self
                        .suppressions
                        .valid
                        .iter()
                        .map(|suppression| DebugSuppression {
                            source: self.source,
                            suppression,
                        })
                        .collect_vec(),
                )
                .field(
                    "invalid",
                    &self
                        .suppressions
                        .invalid
                        .iter()
                        .map(|invalid| DebugInvalidSuppression {
                            source: self.source,
                            invalid,
                        })
                        .collect_vec(),
                )
                .field(
                    "errors",
                    &self
                        .suppressions
                        .errors
                        .iter()
                        .map(|error| DebugParseError {
                            source: self.source,
                            error,
                        })
                        .collect_vec(),
                )
                .finish()
        }
    }

    struct DebugSuppression<'a> {
        source: &'a str,
        suppression: &'a Suppression,
    }

    impl fmt::Debug for DebugSuppression<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.debug_struct("Suppression")
                .field("covered_source", &&self.source[self.suppression.range])
                .field("code", &self.suppression.code)
                .field(
                    "disable_comment",
                    &DebugSuppressionComment {
                        source: self.source,
                        comment: Some(self.suppression.comments.first().clone()),
                    },
                )
                .field(
                    "enable_comment",
                    &DebugSuppressionComment {
                        source: self.source,
                        comment: self.suppression.comments.second().cloned(),
                    },
                )
                .finish()
        }
    }

    struct DebugInvalidSuppression<'a> {
        source: &'a str,
        invalid: &'a InvalidSuppression,
    }

    impl fmt::Debug for DebugInvalidSuppression<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.debug_struct("InvalidSuppression")
                .field("kind", &self.invalid.kind)
                .field(
                    "comment",
                    &DebugSuppressionComment {
                        source: self.source,
                        comment: Some(self.invalid.comment.clone()),
                    },
                )
                .finish()
        }
    }

    struct DebugParseError<'a> {
        source: &'a str,
        error: &'a ParseError,
    }

    impl fmt::Debug for DebugParseError<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.debug_struct("ParseError")
                .field("text", &&self.source[self.error.range])
                .field("kind", &self.error.kind)
                .finish()
        }
    }

    struct DebugSuppressionComment<'a> {
        source: &'a str,
        comment: Option<SuppressionComment>,
    }

    impl fmt::Debug for DebugSuppressionComment<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            match &self.comment {
                Some(comment) => f
                    .debug_struct("SuppressionComment")
                    .field("text", &&self.source[comment.range])
                    .field("action", &comment.action)
                    .field(
                        "codes",
                        &DebugCodes {
                            source: self.source,
                            codes: &comment.codes,
                        },
                    )
                    .field("reason", &&self.source[comment.reason])
                    .finish(),
                None => f.debug_tuple("None").finish(),
            }
        }
    }

    struct DebugCodes<'a> {
        source: &'a str,
        codes: &'a [TextRange],
    }

    impl fmt::Debug for DebugCodes<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            let mut f = f.debug_list();
            for code in self.codes {
                f.entry(&&self.source[*code]);
            }
            f.finish()
        }
    }
}
