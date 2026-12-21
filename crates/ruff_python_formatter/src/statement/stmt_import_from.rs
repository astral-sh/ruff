use ruff_formatter::write;
use ruff_python_ast::StmtImportFrom;
use ruff_text_size::{Ranged, TextRange};

use crate::builders::{PyFormatterExtensions, TrailingComma, parenthesize_if_expands};
use crate::expression::parentheses::parenthesized;
use crate::other::commas::has_magic_trailing_comma;
use crate::other::identifier::DotDelimitedIdentifier;
use crate::prelude::*;
use crate::preview::is_keep_long_single_imports_enabled;

#[derive(Default)]
pub struct FormatStmtImportFrom;

impl FormatNodeRule<StmtImportFrom> for FormatStmtImportFrom {
    fn fmt_fields(&self, item: &StmtImportFrom, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtImportFrom {
            module,
            names,
            level,
            is_lazy,
            range: _,
            node_index: _,
        } = item;

        if *is_lazy {
            write!(f, [token("lazy"), space()])?;
        }

        write!(
            f,
            [
                token("from"),
                space(),
                format_with(|f| {
                    for _ in 0..*level {
                        token(".").fmt(f)?;
                    }
                    Ok(())
                }),
                module.as_ref().map(DotDelimitedIdentifier::new),
                space(),
                token("import"),
                space(),
            ]
        )?;

        if let [name] = names.as_slice() {
            // star can't be surrounded by parentheses
            if name.name.as_str() == "*" {
                return token("*").fmt(f);
            }

            // Splitting a single name usually saves very little space. A trailing
            // comma or a comment can still require the parenthesized layout.
            let comments = f.context().comments();
            if is_keep_long_single_imports_enabled(f.context())
                && !comments.has_dangling(item)
                && !comments.has_trailing(item)
                && !comments.contains_comments(name.into())
                && !has_magic_trailing_comma(TextRange::new(name.end(), item.end()), f.context())
            {
                return name.format().fmt(f);
            }
        }

        let names = format_with(|f| {
            f.join_comma_separated(item.end())
                .with_trailing_comma(TrailingComma::OneOrMore)
                .entries(names.iter().map(|name| (name, name.format())))
                .finish()
        });

        // A dangling comment on an import is a parenthesized comment, like:
        // ```python
        // from example import (  # comment
        //     A,
        //     B,
        // )
        // ```
        let comments = f.context().comments().clone();
        let parenthesized_comments = comments.dangling(item);

        if parenthesized_comments.is_empty() {
            parenthesize_if_expands(&names).fmt(f)
        } else {
            parenthesized("(", &names, ")")
                .with_dangling_comments(parenthesized_comments)
                .fmt(f)
        }
    }
}
