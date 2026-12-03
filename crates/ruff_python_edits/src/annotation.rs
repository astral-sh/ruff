//! Utilities for quoting type expressions while preserving strings used as values.

use ruff_python_ast::str::Quote;
use ruff_python_ast::visitor::transformer::Transformer;
use ruff_python_ast::{self as ast, Expr, StringLiteralFlags};
use ruff_python_codegen::{Generator, Stylist};
use ruff_text_size::TextRange;

/// Render an expression as a string literal after the caller has expanded forward references.
pub fn quoted_type_expression(expr: &Expr, stylist: &Stylist, flags: StringLiteralFlags) -> String {
    let annotation = Generator::from(stylist).expr(expr);
    Generator::from(stylist).expr(&Expr::from(ast::StringLiteral {
        range: TextRange::default(),
        node_index: ast::AtomicNodeIndex::NONE,
        value: annotation.into_boxed_str(),
        flags,
    }))
}

/// An AST [`Transformer`] that gives string literals the opposite of the file's preferred
/// quote style wherever possible. This minimizes escaping when the caller uses the preferred
/// style to quote the whole annotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuoteRewriter(Quote);

impl QuoteRewriter {
    pub fn new(stylist: &Stylist) -> Self {
        Self(stylist.quote().opposite())
    }
}

impl Transformer for QuoteRewriter {
    fn visit_string_literal(&self, literal: &mut ast::StringLiteral) {
        // The generator emits raw strings verbatim. Switching delimiters could
        // terminate the literal early, and escaping the quote would change its value.
        if literal.flags.prefix().is_raw() && literal.value.contains(self.0.as_char()) {
            return;
        }
        literal.flags = literal.flags.with_quote_style(self.0);
    }
}
