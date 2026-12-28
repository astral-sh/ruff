use std::path::Path;

pub(crate) use executable_file_without_shebang::*;
pub(crate) use non_executable_file_with_shebang::*;
use ruff_python_trivia::CommentRanges;
use ruff_python_trivia::is_python_whitespace;
pub(crate) use shebang_leading_whitespace::*;
pub(crate) use shebang_missing_python::*;
pub(crate) use shebang_not_first_line::*;

use crate::Locator;
use ruff_text_size::TextSize;
use crate::checkers::ast::LintContext;
use crate::codes::Rule;
use crate::comments::shebang::ShebangDirective;

mod executable_file_without_shebang;
mod non_executable_file_with_shebang;
mod shebang_leading_whitespace;
mod shebang_missing_python;
mod shebang_not_first_line;

pub(crate) fn from_tokens(
    context: &LintContext,
    path: &Path,
    locator: &Locator,
    comment_ranges: &CommentRanges,
) {
    let mut has_any_shebang = false;
    for range in comment_ranges {
        let comment = locator.slice(range);
        if let Some(shebang) = ShebangDirective::try_extract(comment) {
            // Only a shebang at the very beginning of the file (possibly after
            // leading whitespace) counts as a real shebang for the executable
            // checks. A `#!` appearing later is an ordinary comment and should
            // only be reported by `shebang-not-first-line`.
            let is_leading = range.start() == TextSize::from(0)
                || locator
                    .up_to(range.start())
                    .chars()
                    .all(|c| is_python_whitespace(c) || matches!(c, '\r' | '\n'));

            if is_leading {
                has_any_shebang = true;

                shebang_missing_python(range, &shebang, context);

                if context.is_rule_enabled(Rule::NonExecutableFileWithShebang) {
                    non_executable_file_with_shebang(path, range, context);
                }

                shebang_leading_whitespace(context, range, locator);
            } else {
                shebang_not_first_line(range, locator, context);
            }
        }
    }

    if !has_any_shebang {
        if context.is_rule_enabled(Rule::ExecutableFileWithoutShebang) {
            executable_file_without_shebang(path, context);
        }
    }
}
