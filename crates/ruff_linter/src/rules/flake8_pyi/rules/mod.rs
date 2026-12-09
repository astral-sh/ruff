use std::fmt;

use anyhow::Result;

use ruff_python_ast::{BuildId, Builder, Expr, ExprSubscript};
use ruff_python_codegen::Generator;
use ruff_text_size::Ranged;

use crate::checkers::ast::TypingImporter;
use crate::fix::syntax;
use crate::{Applicability, Edit, Fix};

pub(crate) use any_eq_ne_annotation::*;
pub(crate) use bad_version_info_comparison::*;
pub(crate) use collections_named_tuple::*;
pub(crate) use complex_assignment_in_stub::*;
pub(crate) use complex_if_statement_in_stub::*;
pub(crate) use custom_type_var_for_self::*;
pub(crate) use deprecated_byte_string_type::*;
pub(crate) use docstring_in_stubs::*;
pub(crate) use duplicate_literal_member::*;
pub(crate) use duplicate_union_member::*;
pub(crate) use ellipsis_in_non_empty_class_body::*;
pub(crate) use exit_annotations::*;
pub(crate) use future_annotations_in_stub::*;
pub(crate) use generic_not_last_base_class::*;
pub(crate) use iter_method_return_iterable::*;
pub(crate) use iter_method_with_generator_return_annotation::*;
pub(crate) use legacy_type_comment::*;
pub(crate) use literal_union_with_supertype::*;
pub(crate) use non_empty_stub_body::*;
pub(crate) use non_self_return_type::*;
pub(crate) use numeric_literal_too_long_in_stub::*;
pub(crate) use parameter_annotated_with_no_return::*;
pub(crate) use pass_in_stub_class_body::*;
pub(crate) use pass_statement_stub_body::*;
pub(crate) use pre_pep570_positional_argument::*;
pub(crate) use public_type_var_in_stub::*;
pub(crate) use quoted_annotation_in_stub::*;
pub(crate) use redundant_final_literal::*;
pub(crate) use redundant_none_literal::*;
pub(crate) use redundant_numeric_union::*;
pub(crate) use simple_defaults::*;
pub(crate) use str_or_repr_defined_in_stub::*;
pub(crate) use string_or_bytes_too_long_in_stub::*;
pub(crate) use stub_body_multiple_statements::*;
pub(crate) use type_alias_naming::*;
pub(crate) use unaliased_collections_abc_set_import::*;
pub(crate) use unnecessary_literal_union::*;
pub(crate) use unnecessary_type_union::*;
pub(crate) use unrecognized_platform::*;
pub(crate) use unrecognized_version_info::*;
pub(crate) use unsupported_method_call_on_all::*;
pub(crate) use unused_private_type_definition::*;

mod any_eq_ne_annotation;
mod bad_version_info_comparison;
mod collections_named_tuple;
mod complex_assignment_in_stub;
mod complex_if_statement_in_stub;
mod custom_type_var_for_self;
mod deprecated_byte_string_type;
mod docstring_in_stubs;
mod duplicate_literal_member;
mod duplicate_union_member;
mod ellipsis_in_non_empty_class_body;
mod exit_annotations;
mod future_annotations_in_stub;
mod generic_not_last_base_class;
mod iter_method_return_iterable;
mod iter_method_with_generator_return_annotation;
mod legacy_type_comment;
mod literal_union_with_supertype;
mod non_empty_stub_body;
mod non_self_return_type;
mod numeric_literal_too_long_in_stub;
mod parameter_annotated_with_no_return;
mod pass_in_stub_class_body;
mod pass_statement_stub_body;
mod pre_pep570_positional_argument;
mod public_type_var_in_stub;
mod quoted_annotation_in_stub;
mod redundant_final_literal;
mod redundant_none_literal;
mod redundant_numeric_union;
mod simple_defaults;
mod str_or_repr_defined_in_stub;
mod string_or_bytes_too_long_in_stub;
mod stub_body_multiple_statements;
mod type_alias_naming;
mod unaliased_collections_abc_set_import;
mod unnecessary_literal_union;
mod unnecessary_type_union;
mod unrecognized_platform;
mod unrecognized_version_info;
mod unsupported_method_call_on_all;
mod unused_private_type_definition;

// TODO(charlie): Replace this with a common utility for selecting the appropriate source
// module for a given `typing` member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypingModule {
    Typing,
    TypingExtensions,
}

impl TypingModule {
    fn as_str(self) -> &'static str {
        match self {
            TypingModule::Typing => "typing",
            TypingModule::TypingExtensions => "typing_extensions",
        }
    }
}

impl fmt::Display for TypingModule {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        fmt.write_str(self.as_str())
    }
}

/// Generate a [`Fix`] for two or more type expressions, e.g. `typing.Union[int, float, complex]`.
fn generate_union_fix<'a>(
    generator: Generator,
    importer: &TypingImporter,
    nodes: impl ExactSizeIterator<Item = Option<Expr<'a>>>,
    annotation: Expr<'_>,
    applicability: Applicability,
) -> Result<Fix> {
    debug_assert!(nodes.len() >= 2, "At least two nodes required");

    let (import_edit, binding) = importer.import(annotation.start())?;

    let mut builder = Builder::default();
    let value = syntax::name(&mut builder, &binding);
    let elts = builder.map_list(nodes, union_member);
    let union = syntax::subscript_tuple(&mut builder, value, elts);

    Ok(Fix::applicable_edits(
        Edit::range_replacement(generator.expr(builder.get(union)), annotation.range()),
        [import_edit],
        applicability,
    ))
}

/// Generate a union expression from the remaining members of a PEP 604 union.
fn generate_pep604_fix<'a>(
    generator: Generator,
    mut nodes: impl Iterator<Item = Option<Expr<'a>>>,
    annotation: Expr<'_>,
    applicability: Applicability,
) -> Option<Fix> {
    let mut builder = Builder::default();
    let mut union = union_member(&mut builder, nodes.next()?);
    for node in nodes {
        let member = union_member(&mut builder, node);
        union = syntax::bit_or(&mut builder, union, member);
    }
    Some(Fix::applicable_edit(
        Edit::range_replacement(generator.expr(builder.get(union)), annotation.range()),
        applicability,
    ))
}

/// `Optional[T]` contributes a `None` member without a corresponding source node.
fn union_member(
    builder: &mut Builder,
    member: Option<Expr<'_>>,
) -> BuildId<ruff_python_ast::kind::Expr> {
    match member {
        Some(node) => builder.copy_node(node),
        None => syntax::none(builder),
    }
}

/// Replaces a group of union members while keeping the other members and the union's spelling.
fn union_with_replacement<'a>(
    builder: &mut Builder,
    replacement: BuildId<ruff_python_ast::kind::Expr>,
    remaining: Vec<Expr<'a>>,
    subscript: Option<ExprSubscript<'a>>,
) -> BuildId<ruff_python_ast::kind::Expr> {
    if remaining.is_empty() {
        return replacement;
    }
    if let Some(subscript) = subscript {
        let value = builder.copy_node(subscript.value());
        let mut members = Vec::with_capacity(remaining.len() + 1);
        members.push(replacement);
        members.extend(
            remaining
                .into_iter()
                .map(|member| builder.copy_node(member)),
        );
        let elts = builder.list(members);
        syntax::subscript_tuple(builder, value, elts)
    } else {
        syntax::extend_union(builder, replacement, remaining)
    }
}
