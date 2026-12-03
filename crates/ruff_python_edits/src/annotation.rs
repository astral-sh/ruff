use ruff_python_ast::str::Quote;
use ruff_python_ast::visitor::transformer::{Transformer, walk_expr};
use ruff_python_ast::{self as ast, Expr, StringLiteralFlags};
use ruff_python_codegen::{Generator, Stylist};
use ruff_python_parser::typing::parse_type_annotation;
use ruff_text_size::TextRange;

/// How to interpret the arguments of a subscript when quoting a type expression.
#[derive(Debug, Clone, Copy)]
pub enum AnnotationArguments {
    Types,
    /// Values, as in `typing.Literal`. Keep strings quoted but adjust their quote style.
    Values,
    /// A type followed by metadata, as in `typing.Annotated`.
    Annotated,
}

/// Render a type expression as a string literal, unquoting forward references.
///
/// `classify` receives the subscripted expression (e.g. `Literal` in `Literal["x"]`).
/// Return `None` to leave its arguments untouched.
pub fn quoted_type_expression(
    mut expr: Expr,
    source: &str,
    stylist: &Stylist,
    flags: StringLiteralFlags,
    classify: impl Fn(&Expr) -> Option<AnnotationArguments>,
) -> String {
    QuoteAnnotator {
        source,
        inner_quotes: QuoteRewriter(stylist.quote().opposite()),
        classify,
    }
    .visit_expr(&mut expr);
    let annotation = Generator::from(stylist).expr(&expr);
    Generator::from(stylist).expr(&Expr::from(ast::StringLiteral {
        range: TextRange::default(),
        node_index: ast::AtomicNodeIndex::NONE,
        value: annotation.into_boxed_str(),
        flags,
    }))
}

struct QuoteAnnotator<'a, F> {
    source: &'a str,
    inner_quotes: QuoteRewriter,
    classify: F,
}

impl<F: Fn(&Expr) -> Option<AnnotationArguments>> Transformer for QuoteAnnotator<'_, F> {
    fn visit_expr(&self, expr: &mut Expr) {
        match expr {
            Expr::Subscript(ast::ExprSubscript { value, slice, .. }) => {
                match (self.classify)(value) {
                    Some(AnnotationArguments::Types) => self.visit_expr(slice),
                    Some(AnnotationArguments::Values) => self.inner_quotes.visit_expr(slice),
                    Some(AnnotationArguments::Annotated) => {
                        if let Expr::Tuple(tuple) = slice.as_mut()
                            && let Some((ty, metadata)) = tuple.elts.split_first_mut()
                        {
                            self.visit_expr(ty);
                            for item in metadata {
                                self.inner_quotes.visit_expr(item);
                            }
                        }
                    }
                    None => {}
                }
            }
            Expr::StringLiteral(literal) => {
                // The parsed expression may itself contain forward references.
                if let Ok(annotation) = parse_type_annotation(literal, self.source) {
                    *expr = annotation.expression().clone();
                    self.visit_expr(expr);
                }
            }
            _ => walk_expr(self, expr),
        }
    }
}

/// Use the opposite of the file's preferred quote style for strings inside the annotation.
#[derive(Debug)]
struct QuoteRewriter(Quote);

impl Transformer for QuoteRewriter {
    fn visit_string_literal(&self, literal: &mut ast::StringLiteral) {
        literal.flags = literal.flags.with_quote_style(self.0);
    }
}
