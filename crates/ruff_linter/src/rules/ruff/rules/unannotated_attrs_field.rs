use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::{any_over_expr, map_callable, map_subscript};
use ruff_python_ast::{Arguments, Expr, ExprName, Keyword, Operator, Stmt, StmtClassDef};
use ruff_python_semantic::{Scope, SemanticModel};
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::{Parentheses, remove_argument};
use crate::rules::ruff::helpers::{
    AttrsAutoAttribs, DataclassKind, dataclass_kind, is_attrs_field, is_class_var_annotation,
};
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for unannotated fields declared with `attrs.field()`, `attr.ib()`,
/// or their aliases in attrs classes.
///
/// ## Why is this bad?
/// Some type checkers omit unannotated fields from the generated constructor,
/// even when the field specifies a `type` argument. Remove that argument when
/// adding an annotation, as attrs rejects fields that specify both.
///
/// ## Example
/// ```python
/// import attr
///
///
/// @attr.s
/// class Version:
///     year = attr.ib(type=int)
///     label = attr.ib(default="")
/// ```
///
/// With annotations, the class becomes
///
/// ```python
/// import attr
///
///
/// @attr.s
/// class Version:
///     year: int = attr.ib()
///     label: str = attr.ib(default="")
/// ```
///
/// ## Fix safety
/// The fix moves an explicit `type` argument to the annotation. It is unsafe
/// because this changes runtime introspection and can defer evaluation of
/// the type. With `from __future__ import annotations`, attrs can record
/// a string as the field type.
///
/// By default, `attrs.define` ignores annotations without a field call if
/// any explicit field is unannotated. Annotating the last such field can
/// change the constructor. Ruff withholds the fix when it detects this
/// mixture. Mark class variables with `ClassVar` before migrating the fields.
///
/// ## References
/// - [attrs documentation on type annotations](https://www.attrs.org/en/stable/types.html)
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Pedantic)]
pub(crate) struct UnannotatedAttrsField {
    has_type_argument: bool,
}

impl Violation for UnannotatedAttrsField {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Missing type annotation for attrs field".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        if self.has_type_argument {
            Some("Replace the `type` argument with a field annotation".to_string())
        } else {
            Some("Add a type annotation to the field".to_string())
        }
    }
}

/// `unannotated-attrs-field`
pub(crate) fn unannotated_attrs_field(checker: &Checker, class_def: &StmtClassDef, scope: &Scope) {
    let semantic = checker.semantic();
    let Some((DataclassKind::Attrs(auto_attribs), decorator)) = dataclass_kind(class_def, semantic)
    else {
        return;
    };

    // An explicit `these` mapping replaces field discovery in the class body.
    if let Expr::Call(call) = &decorator.expression
        && let Some(these) = call.arguments.find_keyword("these")
        && !these.value.is_none_literal_expr()
    {
        return;
    }

    // Only `define` and its variants retry field collection without annotations
    // if any explicit field is unannotated. Annotating the last such field
    // can activate previously ignored annotations.
    let may_add_fields = matches!(
        auto_attribs,
        AttrsAutoAttribs::None | AttrsAutoAttribs::Unknown
    ) && semantic
        .resolve_qualified_name(map_callable(&decorator.expression))
        .is_some_and(|name| matches!(name.segments(), [_, "define" | "frozen" | "mutable"]))
        && has_implicit_fields(checker, scope);

    for id in scope.binding_ids() {
        let binding = semantic.binding(id);
        if !binding.kind.is_assignment() || binding.is_global() || binding.is_nonlocal() {
            continue;
        }
        let Some(Stmt::Assign(assign)) = binding.statement(semantic) else {
            continue;
        };
        let [Expr::Name(target)] = assign.targets.as_slice() else {
            continue;
        };
        let Some(arguments) = field_arguments(&assign.value, semantic) else {
            continue;
        };

        // A separate annotation can precede or follow the assignment.
        if scope.shadowed_bindings(id).any(|id| {
            let stmt = semantic.binding(id).statement(semantic);
            matches!(stmt, Some(Stmt::AnnAssign(_))) || semantic.delayed_annotations(id).is_some()
        }) {
            continue;
        }

        let keyword = arguments.find_keyword("type");
        let mut diagnostic = checker.report_diagnostic(
            UnannotatedAttrsField {
                has_type_argument: keyword.is_some(),
            },
            target.range(),
        );
        if may_add_fields {
            diagnostic.info("Annotating all explicit fields may cause attrs to collect other annotated attributes");
        } else if let Some(keyword) = keyword
            && let Some(fix) = annotate_field(checker, assign.range(), target, arguments, keyword)
        {
            diagnostic.set_fix(fix);
        }
    }
}

fn field_arguments<'a>(value: &'a Expr, semantic: &SemanticModel) -> Option<&'a Arguments> {
    let call = value.as_call_expr()?;
    let name = semantic.resolve_qualified_name(&call.func)?;
    is_attrs_field(name.segments()).then_some(&call.arguments)
}

/// Could an annotation without an explicit field call become an attrs field?
fn has_implicit_fields(checker: &Checker, scope: &Scope) -> bool {
    let semantic = checker.semantic();
    scope.all_bindings().any(|(_, id)| {
        if semantic.delayed_annotations(id).is_some() {
            return true;
        }
        let Some(Stmt::AnnAssign(ann)) = semantic.binding(id).statement(semantic) else {
            return false;
        };
        if let Some(value) = &ann.value
            && field_arguments(value, semantic).is_some()
        {
            return false;
        }
        if !is_class_var_annotation(&ann.annotation, semantic) {
            return true;
        }
        // attrs recognizes stringified ClassVars by spelling, so it can
        // mistake an alias for an instance field.
        semantic.future_annotations_or_stub()
            && !matches!(
                checker.locator().slice(map_subscript(&ann.annotation)),
                "ClassVar" | "typing.ClassVar" | "t.ClassVar" | "typing_extensions.ClassVar"
            )
    })
}

fn annotate_field(
    checker: &Checker,
    assignment: TextRange,
    target: &ExprName,
    arguments: &Arguments,
    keyword: &Keyword,
) -> Option<Fix> {
    // Inserting an annotation inside a parenthesized target is invalid.
    if assignment.start() != target.start() {
        return None;
    }
    let locator = checker.locator();
    // Python rejects an annotated assignment with a type comment.
    let end = assignment.end();
    let trailing = locator.slice(TextRange::new(end, locator.line_end(end)));
    if let Some(comment) = trailing.trim_start().strip_prefix('#')
        && let Some(ty) = comment.trim_start().strip_prefix("type:")
        && !ty.trim_start().starts_with("ignore")
    {
        return None;
    }

    let annotation = &keyword.value;
    // `type=None` means no type was supplied.
    match annotation {
        Expr::Name(_) | Expr::Attribute(_) | Expr::Subscript(_) | Expr::StringLiteral(_) => {}
        Expr::BinOp(op) if op.op == Operator::BitOr => {}
        _ => return None,
    }
    // The assignment can shadow a name before the annotation is evaluated.
    if is_class_var_annotation(annotation, checker.semantic())
        || any_over_expr(annotation, |expr| {
            matches!(expr, Expr::Call(_) | Expr::Named(_))
                || expr.as_name_expr().is_some_and(|name| name.id == target.id)
        })
    {
        return None;
    }

    let removal = remove_argument(
        keyword,
        arguments,
        Parentheses::Preserve,
        locator.contents(),
        checker.tokens(),
    )
    .ok()?;
    if checker.comment_ranges().intersects(removal.range()) {
        return None;
    }

    let text = locator.slice(annotation);
    let annotation = if locator.contains_line_break(annotation.range()) {
        format!(": ({text})")
    } else {
        format!(": {text}")
    };
    Some(Fix::unsafe_edits(
        Edit::insertion(annotation, target.end()),
        [removal],
    ))
}
