use std::borrow::Cow;
use std::collections::HashSet;

use rustc_hash::FxHashSet;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::comparable::ComparableExpr;
use ruff_python_ast::helpers::any_over_expr;
use ruff_python_ast::token::{TokenKind, Tokens};
use ruff_python_ast::visitor::{Visitor, walk_expr};
use ruff_python_ast::{
    AtomicNodeIndex, Expr, ExprBinOp, ExprNoneLiteral, InterpolatedElement,
    InterpolatedStringElement, Operator, PythonVersion,
};
use ruff_python_semantic::analyze::typing::traverse_union_and_optional;
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

use super::generate_union_fix;
use crate::Locator;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{Applicability, Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for duplicate union members.
///
/// ## Why is this bad?
/// Duplicate union members are redundant and should be removed.
///
/// ## Example
/// ```python
/// foo: str | str
/// ```
///
/// Use instead:
/// ```python
/// foo: str
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as safe unless the union contains comments.
///
/// For nested union, the fix will flatten type expressions into a single
/// top-level union.
///
/// ## References
/// - [Python documentation: `typing.Union`](https://docs.python.org/3/library/typing.html#typing.Union)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.262", category = Category::Correctness)]
pub(crate) struct DuplicateUnionMember {
    duplicate_name: String,
}

impl Violation for DuplicateUnionMember {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        format!("Duplicate union member `{}`", self.duplicate_name)
    }

    fn fix_title(&self) -> Option<String> {
        Some(format!(
            "Remove duplicate union member `{}`",
            self.duplicate_name
        ))
    }
}

/// PYI016
pub(crate) fn duplicate_union_member<'a>(checker: &Checker, expr: &'a Expr) {
    let mut seen_nodes: HashSet<UnionMemberKey<'_>, _> = FxHashSet::default();
    let mut unique_nodes: Vec<&Expr> = Vec::new();
    let mut diagnostics = Vec::new();

    let mut union_type = UnionKind::TypingUnion;
    let mut optional_present = false;
    // Adds a member to `literal_exprs` if it is a `Literal` annotation
    let mut check_for_duplicate_members = |expr: &'a Expr, parent: &'a Expr| {
        if matches!(parent, Expr::BinOp(_)) {
            union_type = UnionKind::PEP604;
        }

        let virtual_expr = if is_optional_type(checker, expr) {
            // If the union member is an `Optional`, add a virtual `None` literal.
            optional_present = true;
            &VIRTUAL_NONE_LITERAL
        } else {
            expr
        };

        // If we've already seen this union member, raise a violation.
        if seen_nodes.insert(UnionMemberKey::from_expr(
            virtual_expr,
            checker.locator(),
            checker.tokens(),
        )) {
            unique_nodes.push(virtual_expr);
        } else {
            diagnostics.push(checker.report_diagnostic(
                DuplicateUnionMember {
                    duplicate_name: render_union_member(checker, virtual_expr),
                },
                // Use the real expression's range for diagnostics.
                expr.range(),
            ));
        }
    };

    // Traverse the union, collect all diagnostic members
    traverse_union_and_optional(&mut check_for_duplicate_members, checker.semantic(), expr);

    if diagnostics.is_empty() {
        return;
    }

    // Do not reduce `Union[None, ... None]` to avoid introducing a `TypeError` unintentionally
    // e.g. `isinstance(None, Union[None, None])`, if reduced to `isinstance(None, None)`, causes
    // `TypeError: isinstance() arg 2 must be a type, a tuple of types, or a union` to throw.
    if unique_nodes.iter().all(|expr| expr.is_none_literal_expr()) && !optional_present {
        return;
    }

    // Mark [`Fix`] as unsafe when comments are in range.
    let applicability = if checker.comment_ranges().intersects(expr.range()) {
        Applicability::Unsafe
    } else {
        Applicability::Safe
    };

    let has_non_debug_tstring = unique_nodes
        .iter()
        .any(|node| contains_non_debug_tstring(node));

    // Generate the flattened fix once.
    let fix = if let &[edit_expr] = unique_nodes.as_slice() {
        // Generate a [`Fix`] for a single type expression, e.g. `int`.
        Some(Fix::applicable_edit(
            Edit::range_replacement(render_union_member(checker, edit_expr), expr.range()),
            applicability,
        ))
    } else {
        match union_type {
            // See redundant numeric union
            UnionKind::PEP604 => Some(if has_non_debug_tstring {
                generate_pep604_source_fix(checker, &unique_nodes, expr, applicability)
            } else {
                generate_pep604_fix(checker, unique_nodes, expr, applicability)
            }),
            UnionKind::TypingUnion => {
                // Request `typing.Union`
                let Some(importer) = checker.typing_importer("Union", PythonVersion::lowest())
                else {
                    return;
                };
                if has_non_debug_tstring {
                    generate_typing_union_source_fix(
                        checker,
                        &importer,
                        &unique_nodes,
                        expr,
                        applicability,
                    )
                    .ok()
                } else {
                    generate_union_fix(
                        checker.generator(),
                        &importer,
                        unique_nodes,
                        expr,
                        applicability,
                    )
                    .ok()
                }
            }
        }
    };

    if let Some(fix) = fix {
        for diagnostic in &mut diagnostics {
            diagnostic.set_fix(fix.clone());
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct UnionMemberKey<'a> {
    comparable: ComparableExpr<'a>,
    /// Normalized raw expression text for each non-debug interpolation in any t-strings
    /// contained within this union member (PEP 750's `Interpolation.expression`).
    ///
    /// `ComparableExpr` intentionally ignores trivia and literal spellings (such as `00` vs
    /// `000`, ` 0` vs `0`, or `(0)` vs `0`), which are runtime-visible on t-string
    /// `Interpolation` objects.
    tstring_expressions: Vec<Cow<'a, str>>,
}

impl<'a> UnionMemberKey<'a> {
    fn from_expr(expr: &'a Expr, locator: &'a Locator<'a>, tokens: &Tokens) -> Self {
        let mut collector = TStringExpressionCollector {
            locator,
            tokens,
            expressions: Vec::new(),
        };
        collector.visit_expr(expr);

        Self {
            comparable: expr.into(),
            tstring_expressions: collector.expressions,
        }
    }
}

struct TStringExpressionCollector<'a, 'b> {
    locator: &'a Locator<'a>,
    tokens: &'b Tokens,
    expressions: Vec<Cow<'a, str>>,
}

impl<'a> Visitor<'a> for TStringExpressionCollector<'a, '_> {
    fn visit_expr(&mut self, expr: &'a Expr) {
        if let Expr::TString(tstring) = expr {
            for element in tstring.value.elements() {
                if let InterpolatedStringElement::Interpolation(interp) = element {
                    // Self-documenting interpolations (`t"{x=}"`) are already distinguished via
                    // `DebugText` inside `ComparableExpr`.
                    if interp.debug_text.is_none() {
                        self.expressions.push(tstring_interpolation_expression(
                            interp,
                            self.locator,
                            self.tokens,
                        ));
                    }
                }
            }
        }
        walk_expr(self, expr);
    }
}

/// Extract the raw source text between `{` and `!` / `:` / `}` for a non-debug t-string
/// interpolation, normalizing CR and CRLF to LF to match Python's compile-time normalization of
/// `Interpolation.expression`.
fn tstring_interpolation_expression<'a>(
    interp: &InterpolatedElement,
    locator: &'a Locator<'a>,
    tokens: &Tokens,
) -> Cow<'a, str> {
    let expr_start = interp.start() + "{".text_len();
    let search_end = interp
        .format_spec
        .as_deref()
        .map_or(interp.end(), Ranged::start);
    let search_start = interp.expression.end().min(search_end);

    let expr_end = tokens
        .in_range(TextRange::new(search_start, search_end))
        .iter()
        .find(|token| {
            matches!(
                token.kind(),
                TokenKind::Exclamation | TokenKind::Colon | TokenKind::Rbrace
            )
        })
        .map_or(search_end, Ranged::start)
        .max(expr_start);

    normalize_newlines(locator.slice(TextRange::new(expr_start, expr_end)))
}

fn normalize_newlines(contents: &str) -> Cow<'_, str> {
    if contents.contains('\r') {
        Cow::Owned(contents.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(contents)
    }
}

fn contains_non_debug_tstring(expr: &Expr) -> bool {
    any_over_expr(expr, |expr| {
        matches!(
            expr,
            Expr::TString(tstring)
                if tstring.value.elements().any(|element| {
                    matches!(
                        element,
                        InterpolatedStringElement::Interpolation(interp)
                            if interp.debug_text.is_none()
                    )
                })
        )
    })
}

fn render_union_member(checker: &Checker, expr: &Expr) -> String {
    if contains_non_debug_tstring(expr) {
        checker.locator().slice(expr.range()).to_string()
    } else {
        checker.generator().expr(expr)
    }
}

fn render_pep604_member(checker: &Checker, expr: &Expr) -> String {
    let rendered = render_union_member(checker, expr);
    if contains_non_debug_tstring(expr)
        && matches!(
            expr,
            Expr::BoolOp(_)
                | Expr::Compare(_)
                | Expr::If(_)
                | Expr::Lambda(_)
                | Expr::Named(_)
                | Expr::Tuple(_)
                | Expr::Yield(_)
                | Expr::YieldFrom(_)
                | Expr::BinOp(ExprBinOp {
                    op: Operator::BitOr | Operator::BitXor,
                    ..
                })
        )
    {
        format!("({rendered})")
    } else {
        rendered
    }
}

fn generate_pep604_source_fix(
    checker: &Checker,
    nodes: &[&Expr],
    annotation: &Expr,
    applicability: Applicability,
) -> Fix {
    debug_assert!(nodes.len() >= 2, "At least two nodes required");

    let content = nodes
        .iter()
        .map(|node| render_pep604_member(checker, node))
        .collect::<Vec<_>>()
        .join(" | ");

    Fix::applicable_edit(
        Edit::range_replacement(content, annotation.range()),
        applicability,
    )
}

fn generate_typing_union_source_fix(
    checker: &Checker,
    importer: &crate::checkers::ast::TypingImporter,
    nodes: &[&Expr],
    annotation: &Expr,
    applicability: Applicability,
) -> anyhow::Result<Fix> {
    debug_assert!(nodes.len() >= 2, "At least two nodes required");

    let (import_edit, binding) = importer.import(annotation.start())?;
    let members = nodes
        .iter()
        .map(|node| {
            let rendered = render_union_member(checker, node);
            if matches!(node, Expr::Tuple(tuple) if !tuple.parenthesized) {
                format!("({rendered})")
            } else {
                rendered
            }
        })
        .collect::<Vec<_>>()
        .join(", ");

    Ok(Fix::applicable_edits(
        Edit::range_replacement(format!("{binding}[{members}]"), annotation.range()),
        [import_edit],
        applicability,
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnionKind {
    /// E.g., `typing.Union[int, str]`
    TypingUnion,
    /// E.g., `int | str`
    PEP604,
}

/// Generate a [`Fix`] for two or more type expressions, e.g. `int | float | complex`.
fn generate_pep604_fix(
    checker: &Checker,
    nodes: Vec<&Expr>,
    annotation: &Expr,
    applicability: Applicability,
) -> Fix {
    debug_assert!(nodes.len() >= 2, "At least two nodes required");

    let new_expr = nodes
        .into_iter()
        .fold(None, |acc: Option<Expr>, right: &Expr| {
            if let Some(left) = acc {
                Some(Expr::BinOp(ExprBinOp {
                    left: Box::new(left),
                    op: Operator::BitOr,
                    right: Box::new(right.clone()),
                    range: TextRange::default(),
                    node_index: ruff_python_ast::AtomicNodeIndex::NONE,
                }))
            } else {
                Some(right.clone())
            }
        })
        .unwrap();

    Fix::applicable_edit(
        Edit::range_replacement(checker.generator().expr(&new_expr), annotation.range()),
        applicability,
    )
}

static VIRTUAL_NONE_LITERAL: Expr = Expr::NoneLiteral(ExprNoneLiteral {
    node_index: AtomicNodeIndex::NONE,
    range: TextRange::new(TextSize::new(0), TextSize::new(0)),
});

fn is_optional_type(checker: &Checker, expr: &Expr) -> bool {
    checker.semantic().match_typing_expr(expr, "Optional")
}
