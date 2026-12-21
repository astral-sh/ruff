//! Helpers to test if a specific preview style is enabled or not.
//!
//! The motivation for these functions isn't to avoid code duplication but to ease promoting preview styles
//! to stable. The challenge with directly using [`is_preview`](PyFormatContext::is_preview) is that it is unclear
//! for which specific feature this preview check is for. Having named functions simplifies the promotion:
//! Simply delete the function and let Rust tell you which checks you have to remove.

use crate::PyFormatContext;

/// Returns `true` if the [`hug_parens_with_braces_and_square_brackets`](https://github.com/astral-sh/ruff/issues/8279) preview style is enabled.
pub(crate) const fn is_hug_parens_with_braces_and_square_brackets_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`fluent_layout_split_first_call`](https://github.com/astral-sh/ruff/pull/21369) preview
/// style is enabled.
pub(crate) const fn is_fluent_layout_split_first_call_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`simplify_power_operator_hugging`](https://github.com/astral-sh/ruff/pull/32148) preview
/// style is enabled.
pub(crate) const fn is_simplify_power_operator_hugging_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`split_standalone_boolean_expressions`](https://github.com/astral-sh/ruff/pull/32149) preview
/// style is enabled.
pub(crate) const fn is_split_standalone_boolean_expressions_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`avoid_parens_for_unbreakable_rhs_in_assignments`](https://github.com/astral-sh/ruff/pull/TODO)
/// preview style is enabled.
pub(crate) const fn is_avoid_parens_for_unbreakable_rhs_in_assignments_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`remove_redundant_top_level_parentheses`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_remove_redundant_top_level_parentheses_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`parenthesize_tuple_in_yield`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_parenthesize_tuple_in_yield_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`remove_redundant_list_parentheses`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_remove_redundant_list_parentheses_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`remove_redundant_generator_parentheses`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_remove_redundant_generator_parentheses_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`remove_redundant_subscript_parentheses`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_remove_redundant_subscript_parentheses_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`hug_comparator`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_hug_comparator_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`keep_dict_keys_with_operators`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_keep_dict_keys_with_operators_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`pyi_overload_group_blank_lines`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_pyi_overload_group_blank_lines_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`pyi_blank_line_after_function_docstring`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_pyi_blank_line_after_function_docstring_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`keep_commented_expressions_together`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_keep_commented_expressions_together_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`symmetric_collection_operations`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_symmetric_collection_operations_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`remove_redundant_unpacking_parentheses`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_remove_redundant_unpacking_parentheses_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`remove_redundant_comparison_parentheses`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_remove_redundant_comparison_parentheses_enabled(
    context: &PyFormatContext,
) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`wrap_comprehension_in`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_wrap_comprehension_in_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}

/// Returns `true` if the
/// [`end_fmt_off_at_closing_bracket`](https://github.com/astral-sh/ruff/pull/TODO) preview
/// style is enabled.
pub(crate) const fn is_end_fmt_off_at_closing_bracket_enabled(context: &PyFormatContext) -> bool {
    context.is_preview()
}
