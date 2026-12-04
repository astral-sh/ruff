//! Insert statements into Python code.

use std::ops::Add;

use ruff_diagnostics::Edit;
use ruff_python_ast::helpers::{is_docstring_stmt, is_dunder};
use ruff_python_ast::token::{TokenKind, Tokens};
use ruff_python_ast::{Expr, Stmt};
use ruff_python_codegen::Stylist;
use ruff_python_trivia::is_python_whitespace;
use ruff_python_trivia::{PythonWhitespace, textwrap::indent};
use ruff_source_file::{LineRanges, UniversalNewlineIterator};
use ruff_text_size::{Ranged, TextRange, TextSize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Placement<'a> {
    /// The content will be inserted inline with the existing code (i.e., within semicolon-delimited
    /// statements).
    Inline,
    /// The content will be inserted on its own line.
    OwnLine,
    /// The content will be inserted as an indented block.
    Indented(&'a str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Insertion<'a> {
    /// The content to add before the insertion.
    prefix: &'a str,
    /// The location at which to insert.
    location: TextSize,
    /// The content to add after the insertion.
    suffix: &'a str,
    /// The line placement of insertion.
    placement: Placement<'a>,
}

impl<'a> Insertion<'a> {
    /// Create an [`Insertion`] to insert (e.g.) an import statement at the start of a given
    /// file or cell, along with a prefix and suffix to use for the insertion.
    ///
    /// For example, given the following code:
    ///
    /// ```python
    /// """Hello, world!"""
    ///
    /// import os
    /// ```
    ///
    /// The insertion returned will begin at the start of the `import os` statement, and will
    /// include a trailing newline.
    ///
    /// If `within_range` is set, the insertion will be limited to the specified range. That is,
    /// the insertion is constrained to the given range rather than the start of the file.
    /// This is used for insertions in notebook cells where the source code and AST are for
    /// the entire notebook but the insertion should be constrained to a specific cell.
    pub fn start_of_file(
        body: &[Stmt],
        contents: &str,
        stylist: &Stylist,
        within_range: Option<TextRange>,
    ) -> Insertion<'static> {
        let body = within_range
            .map(|range| {
                let start = body.partition_point(|stmt| stmt.start() < range.start());
                let end = body.partition_point(|stmt| stmt.end() <= range.end());

                &body[start..end]
            })
            .unwrap_or(body);

        // Skip over any docstrings.
        let mut location = if let Some(mut location) = match_docstring_end(body) {
            // If the first token after the docstring is a semicolon, insert after the semicolon as
            // an inline statement.
            if let Some(offset) = match_semicolon(&contents[location.to_usize()..]) {
                return Insertion::inline(" ", location.add(offset).add(TextSize::of(';')), ";");
            }

            // While the first token after the docstring is a continuation character (i.e. "\"), advance
            // additional rows to prevent inserting in the same logical line.
            while match_continuation(&contents[location.to_usize()..]).is_some() {
                location = contents.full_line_end(location);
            }

            // Otherwise, advance to the next row.
            contents.full_line_end(location)
        } else if let Some(range) = within_range
            && range.start() != TextSize::ZERO
        {
            range.start()
        } else {
            contents.bom_start_offset()
        };

        // Skip over module-level dunder declarations (e.g. `__all__` and `__version__`).
        // PEP 8 asks for these to appear after the module docstring and before any imports
        // (other than `from __future__` imports).
        location = skip_dunder_declarations(body, contents, location);

        // Skip over commented lines, with whitespace separation. Track blank
        // lines after comments so we can preserve them between comments and
        // the first statement.
        let mut seen_comment = false;
        for line in
            UniversalNewlineIterator::with_offset(&contents[location.to_usize()..], location)
        {
            let trimmed_line = line.trim_whitespace_start();
            if trimmed_line.is_empty() {
                if seen_comment {
                    location = line.full_end();
                }
                continue;
            }

            if trimmed_line.starts_with('#') {
                location = line.full_end();
                seen_comment = true;
            } else {
                break;
            }
        }

        Insertion::own_line("", location, stylist.line_ending().as_str())
    }

    /// Advance the insertion point past any module-level dunder declarations that immediately
    /// follow the current insertion point.
    ///
    /// PEP 8 places module-level dunder declarations (e.g. `__all__` and `__version__`) after the
    /// module docstring and after any `from __future__` imports, but before all other imports.
    /// This is used when the insertion is anchored on a `from __future__` import, which is itself
    /// followed by those declarations in a compliant module.
    #[must_use]
    pub fn after_dunders(mut self, body: &[Stmt], contents: &str) -> Self {
        // An inline insertion (e.g. after a semicolon) must stay on its own line.
        if matches!(self.placement, Placement::OwnLine) {
            self.location = skip_dunder_declarations(body, contents, self.location);
        }
        self
    }

    /// Create an [`Insertion`] to insert (e.g.) an import after the end of the given
    /// [`Stmt`], along with a prefix and suffix to use for the insertion.
    ///
    /// For example, given the following code:
    ///
    /// ```python
    /// """Hello, world!"""
    ///
    /// import os
    /// import math
    ///
    ///
    /// def foo():
    ///     pass
    /// ```
    ///
    /// The insertion returned will begin after the newline after the last import statement, which
    /// in this case is the line after `import math`, and will include a trailing newline.
    ///
    /// The statement itself is assumed to be at the top-level of the module.
    pub fn end_of_statement(stmt: &Stmt, contents: &str, stylist: &Stylist) -> Insertion<'static> {
        let location = stmt.end();
        if let Some(offset) = match_semicolon(&contents[location.to_usize()..]) {
            // If the first token after the statement is a semicolon, insert after the semicolon as
            // an inline statement.
            Insertion::inline(" ", location.add(offset).add(TextSize::of(';')), ";")
        } else if match_continuation(&contents[location.to_usize()..]).is_some() {
            // If the first token after the statement is a continuation, insert after the statement
            // with a semicolon.
            Insertion::inline("; ", location, "")
        } else {
            // Otherwise, insert on the next line.
            Insertion::own_line(
                "",
                contents.full_line_end(location),
                stylist.line_ending().as_str(),
            )
        }
    }

    /// Create an [`Insertion`] to insert an additional member to import
    /// into a `from <module> import member1, member2, ...` statement.
    ///
    /// For example, given the following code:
    ///
    /// ```python
    /// """Hello, world!"""
    ///
    /// from collections import Counter
    ///
    ///
    /// def foo():
    ///     pass
    /// ```
    ///
    /// The insertion returned will begin after `Counter` but before the
    /// newline terminator. Callers can then call [`Insertion::into_edit`]
    /// with the additional member to add. A comma delimiter is handled
    /// automatically.
    ///
    /// The statement itself is assumed to be at the top-level of the module.
    ///
    /// This returns `None` when `stmt` isn't a `from ... import ...`
    /// statement.
    pub fn existing_import(stmt: &Stmt, tokens: &Tokens) -> Option<Insertion<'static>> {
        let Stmt::ImportFrom(ref import_from) = *stmt else {
            return None;
        };
        if let Some(at) = import_from.names.last().map(Ranged::end) {
            return Some(Insertion::inline(", ", at, ""));
        }
        // Our AST can deal with partial `from ... import`
        // statements, so we might not have any members
        // yet. In this case, we don't need the comma.
        //
        // ... however, unless we can be certain that
        // inserting this name leads to a valid AST, we
        // give up.
        let at = import_from.end();
        if !matches!(
            tokens
                .before(at)
                .last()
                .map(ruff_python_ast::token::Token::kind),
            Some(TokenKind::Import)
        ) {
            return None;
        }
        Some(Insertion::inline(" ", at, ""))
    }

    /// Create an [`Insertion`] to insert (e.g.) an import statement at the start of a given
    /// block, along with a prefix and suffix to use for the insertion.
    ///
    /// For example, given the following code:
    ///
    /// ```python
    /// if TYPE_CHECKING:
    ///     import os
    /// ```
    ///
    /// The insertion returned will begin at the start of the `import os` statement, and will
    /// include a trailing newline.
    ///
    /// The block itself is assumed to be at the top-level of the module.
    pub fn start_of_block(
        mut location: TextSize,
        contents: &'a str,
        stylist: &Stylist,
        tokens: &Tokens,
    ) -> Insertion<'a> {
        enum Awaiting {
            Colon(u32),
            Newline,
            Indent,
        }

        let mut state = Awaiting::Colon(0);
        for token in tokens.after(location) {
            match state {
                // Iterate until we find the colon indicating the start of the block body.
                Awaiting::Colon(depth) => match token.kind() {
                    TokenKind::Colon if depth == 0 => {
                        state = Awaiting::Newline;
                    }
                    TokenKind::Lpar | TokenKind::Lbrace | TokenKind::Lsqb => {
                        state = Awaiting::Colon(depth.saturating_add(1));
                    }
                    TokenKind::Rpar | TokenKind::Rbrace | TokenKind::Rsqb => {
                        state = Awaiting::Colon(depth.saturating_sub(1));
                    }
                    _ => {}
                },
                // Once we've seen the colon, we're looking for a newline; otherwise, there's no
                // block body (e.g. `if True: pass`).
                Awaiting::Newline => match token.kind() {
                    TokenKind::Comment => {}
                    TokenKind::Newline => {
                        state = Awaiting::Indent;
                    }
                    _ => {
                        location = token.start();
                        break;
                    }
                },
                // Once we've seen the newline, we're looking for the indentation of the block body.
                Awaiting::Indent => match token.kind() {
                    TokenKind::Comment => {}
                    TokenKind::NonLogicalNewline => {}
                    TokenKind::Indent => {
                        // This is like:
                        // ```python
                        // if True:
                        //     pass
                        // ```
                        // Where `range` is the indentation before the `pass` token.
                        return Insertion::indented(
                            "",
                            token.start(),
                            stylist.line_ending().as_str(),
                            &contents[token.range()],
                        );
                    }
                    _ => {
                        location = token.start();
                        break;
                    }
                },
            }
        }

        // This is like: `if True: pass`, where `location` is the start of the `pass` token.
        Insertion::inline("", location, "; ")
    }

    /// Convert this [`Insertion`] into an [`Edit`] that inserts the given content.
    pub fn into_edit(self, content: &str) -> Edit {
        let Insertion {
            prefix,
            location,
            suffix,
            placement,
        } = self;
        let content = format!("{prefix}{content}{suffix}");
        Edit::insertion(
            match placement {
                Placement::Indented(indentation) if !indentation.is_empty() => {
                    indent(&content, indentation).to_string()
                }
                _ => content,
            },
            location,
        )
    }

    /// Returns `true` if this [`Insertion`] is inline.
    pub fn is_inline(&self) -> bool {
        matches!(self.placement, Placement::Inline)
    }

    /// Create an [`Insertion`] that inserts content inline (i.e., within semicolon-delimited
    /// statements).
    fn inline(prefix: &'a str, location: TextSize, suffix: &'a str) -> Self {
        Self {
            prefix,
            location,
            suffix,
            placement: Placement::Inline,
        }
    }

    /// Create an [`Insertion`] that starts on its own line.
    fn own_line(prefix: &'a str, location: TextSize, suffix: &'a str) -> Self {
        Self {
            prefix,
            location,
            suffix,
            placement: Placement::OwnLine,
        }
    }

    /// Create an [`Insertion`] that starts on its own line, with the given indentation.
    fn indented(
        prefix: &'a str,
        location: TextSize,
        suffix: &'a str,
        indentation: &'a str,
    ) -> Self {
        Self {
            prefix,
            location,
            suffix,
            placement: Placement::Indented(indentation),
        }
    }
}

/// Find the end of the docstring (first string statement).
fn match_docstring_end(body: &[Stmt]) -> Option<TextSize> {
    let stmt = body.first()?;
    if !is_docstring_stmt(stmt) {
        return None;
    }
    Some(stmt.end())
}

/// Returns `true` if `stmt` declares a module-level dunder name, such as
/// `__all__ = [...]` or `__version__: str = "0.1.0"`.
fn is_dunder_declaration(stmt: &Stmt) -> bool {
    let target = match stmt {
        Stmt::Assign(assign) => match assign.targets.as_slice() {
            [target] => target,
            _ => return false,
        },
        Stmt::AnnAssign(assign) => &assign.target,
        _ => return false,
    };
    matches!(target, Expr::Name(name) if is_dunder(name.id.as_str()))
}

/// Skip over the module-level dunder declarations that start at or after `location`,
/// returning the location of the line that follows the last one.
///
/// PEP 8 places module-level dunder declarations (e.g. `__all__` and `__version__`)
/// after the module docstring and before any imports.
fn skip_dunder_declarations(body: &[Stmt], contents: &str, location: TextSize) -> TextSize {
    let mut location = location;
    let mut found = false;
    for stmt in body {
        if stmt.start() < location {
            continue;
        }
        if !is_dunder_declaration(stmt) {
            break;
        }
        location = contents.full_line_end(stmt.end());
        found = true;
    }

    if found {
        // Consume the blank lines that separate the dunder block from the imports that
        // follow it, so the new import joins that block instead of splitting it.
        for line in
            UniversalNewlineIterator::with_offset(&contents[location.to_usize()..], location)
        {
            if line.trim_whitespace().is_empty() {
                location = line.full_end();
            } else {
                break;
            }
        }
    }

    location
}

/// If the next token is a semicolon, return its offset.
fn match_semicolon(s: &str) -> Option<TextSize> {
    for (offset, c) in s.char_indices() {
        match c {
            _ if is_python_whitespace(c) => continue,
            ';' => return Some(TextSize::try_from(offset).unwrap()),
            _ => break,
        }
    }
    None
}

/// If the next token is a continuation (`\`), return its offset.
fn match_continuation(s: &str) -> Option<TextSize> {
    for (offset, c) in s.char_indices() {
        match c {
            _ if is_python_whitespace(c) => continue,
            '\\' => return Some(TextSize::try_from(offset).unwrap()),
            _ => break,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use ruff_python_codegen::Stylist;
    use ruff_python_parser::parse_module;
    use ruff_source_file::LineEnding;
    use ruff_text_size::{Ranged, TextSize};

    use super::Insertion;

    fn insert(contents: &str) -> Result<Insertion<'_>> {
        let parsed = parse_module(contents)?;
        let stylist = Stylist::from_tokens(parsed.tokens(), contents);
        Ok(Insertion::start_of_file(
            parsed.suite(),
            contents,
            &stylist,
            None,
        ))
    }

    fn insert_text(contents: &str, content: &str) -> Result<String> {
        let insertion = insert(contents)?;
        let at = insertion.location.to_usize();
        Ok(format!(
            "{}{}{}{}{}",
            &contents[..at],
            insertion.prefix,
            content,
            insertion.suffix,
            &contents[at..]
        ))
    }

    #[test]
    fn start_of_file() -> Result<()> {
        let contents = "";
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(0), LineEnding::default().as_str())
        );

        let contents = r#"
"""Hello, world!""""#
            .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(19), LineEnding::default().as_str())
        );

        let contents = r#"
"""Hello, world!"""
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(20), "\n")
        );

        let contents = r#"
"""Hello, world!"""
"""Hello, world!"""
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(20), "\n")
        );

        let contents = r#"
"""Hello, world!"""\

"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(22), "\n")
        );

        let contents = r#"
"""Hello, world!"""\
\

"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(24), "\n")
        );

        let contents = r"
x = 1
"
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(0), "\n")
        );

        let contents = r"
#!/usr/bin/env python3
"
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(23), "\n")
        );

        let contents = r#"
#!/usr/bin/env python3
"""Hello, world!"""
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(43), "\n")
        );

        let contents = r#"
"""Hello, world!"""
#!/usr/bin/env python3
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(43), "\n")
        );

        let contents = r#"
"""%s""" % "Hello, world!"
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(0), "\n")
        );

        let contents = r#"
"""Hello, world!"""; x = 1
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::inline(" ", TextSize::from(20), ";")
        );

        let contents = r#"
"""Hello, world!"""; x = 1; y = \
    2
"#
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::inline(" ", TextSize::from(20), ";")
        );

        // Script metadata comments followed by a blank line and imports.
        // The blank line between the comments and the import should be preserved.
        let contents = r"
# /// script
# dependencies = ['anyio']
# ///

import datetime as dt
"
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(47), "\n")
        );

        // Comments without a blank line before imports should insert right
        // after the comments (no blank line to preserve).
        let contents = r"
# /// script
# dependencies = ['anyio']
# ///
import datetime as dt
"
        .trim_start();
        assert_eq!(
            insert(contents)?,
            Insertion::own_line("", TextSize::from(46), "\n")
        );

        // Module-level dunder declarations are inserted after, not before, because
        // PEP 8 places them between the module docstring and the imports.
        let contents = r#"
"""Hello, world!"""

__version__ = "0.1.0"
__all__ = ["foo"]

import os
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import itertools")?,
            r#"
"""Hello, world!"""

__version__ = "0.1.0"
__all__ = ["foo"]

import itertools
import os
"#
            .trim_start()
        );

        // Without a module docstring, the dunder declarations still come first.
        let contents = r#"
__all__ = ["foo"]

x = 1
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import os")?,
            r#"
__all__ = ["foo"]

import os
x = 1
"#
            .trim_start()
        );

        // Annotated declarations are dunder declarations too.
        let contents = r#"
__version__: str = "0.1.0"
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import os")?,
            r#"
__version__: str = "0.1.0"
import os
"#
            .trim_start()
        );

        // Anything other than a dunder declaration ends the skipped block.
        let contents = r#"
__version__ = "0.1.0"
LIMIT = 3

import os
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import sys")?,
            r#"
__version__ = "0.1.0"
import sys
LIMIT = 3

import os
"#
            .trim_start()
        );

        // Comments and multi-line declarations are part of the dunder block.
        let contents = r#"
__version__ = "0.1.0"
# Public API.
__all__ = [
    "foo",
]

import os
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import sys")?,
            r#"
__version__ = "0.1.0"
# Public API.
__all__ = [
    "foo",
]

import sys
import os
"#
            .trim_start()
        );

        // Without a blank line after the dunder block, the import follows directly.
        let contents = r#"
__all__ = ["foo"]
import os
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import sys")?,
            r#"
__all__ = ["foo"]
import sys
import os
"#
            .trim_start()
        );

        // Multiple assignment targets and non-name targets are not declarations
        // of a single module-level dunder.
        let contents = r#"
__version__ = __doc__ = "0.1.0"
"#
        .trim_start();
        assert_eq!(
            insert_text(contents, "import os")?,
            r#"
import os
__version__ = __doc__ = "0.1.0"
"#
            .trim_start()
        );

        Ok(())
    }

    #[test]
    fn start_of_block() {
        fn insert(contents: &str, offset: TextSize) -> Insertion<'_> {
            let parsed = parse_module(contents).unwrap();
            let stylist = Stylist::from_tokens(parsed.tokens(), contents);
            Insertion::start_of_block(offset, contents, &stylist, parsed.tokens())
        }

        let contents = "if True: pass";
        assert_eq!(
            insert(contents, TextSize::from(0)),
            Insertion::inline("", TextSize::from(9), "; ")
        );

        let contents = r"
if True:
    pass
"
        .trim_start();
        assert_eq!(
            insert(contents, TextSize::from(0)),
            Insertion::indented("", TextSize::from(9), "\n", "    ")
        );
    }

    #[test]
    fn after_dunders() -> Result<()> {
        let contents = r#"
"""Hello, world!"""
from __future__ import annotations

__version__ = "0.1.0"
__all__ = ["foo"]

x = 1
"#
        .trim_start();
        let parsed = parse_module(contents)?;
        let stylist = Stylist::from_tokens(parsed.tokens(), contents);
        let body = parsed.suite();
        let future = &body[1];
        let insertion =
            Insertion::end_of_statement(future, contents, &stylist).after_dunders(body, contents);
        let at = insertion.location.to_usize();
        assert_eq!(
            format!(
                "{}{}import os{}{}",
                &contents[..at],
                insertion.prefix,
                insertion.suffix,
                &contents[at..]
            ),
            r#"
"""Hello, world!"""
from __future__ import annotations

__version__ = "0.1.0"
__all__ = ["foo"]

import os
x = 1
"#
            .trim_start()
        );
        Ok(())
    }

    #[test]
    fn existing_import_works() {
        fn snapshot(content: &str, member: &str) -> String {
            let parsed = parse_module(content).unwrap();
            let edit = Insertion::existing_import(parsed.suite().first().unwrap(), parsed.tokens())
                .unwrap()
                .into_edit(member);
            let insert_text = edit.content().expect("edit should be non-empty");

            let mut content = content.to_string();
            content.replace_range(edit.range().to_std_range(), insert_text);
            content
        }

        let source = r#"
from collections import Counter
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import Counter, defaultdict
        ",
        );

        let source = r#"
from collections import Counter, OrderedDict
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import Counter, OrderedDict, defaultdict
        ",
        );

        let source = r#"
from collections import (Counter)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (Counter, defaultdict)
        ",
        );

        let source = r#"
from collections import (Counter, OrderedDict)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (Counter, OrderedDict, defaultdict)
        ",
        );

        let source = r#"
from collections import (Counter,)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (Counter, defaultdict,)
        ",
        );

        let source = r#"
from collections import (Counter, OrderedDict,)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (Counter, OrderedDict, defaultdict,)
        ",
        );

        let source = r#"
from collections import (
  Counter
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter, defaultdict
        )
        ",
        );

        let source = r#"
from collections import (
  Counter,
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter, defaultdict,
        )
        ",
        );

        let source = r#"
from collections import (
  Counter,
  OrderedDict
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter,
          OrderedDict, defaultdict
        )
        ",
        );

        let source = r#"
from collections import (
  Counter,
  OrderedDict,
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter,
          OrderedDict, defaultdict,
        )
        ",
        );

        let source = r#"
from collections import \
  Counter
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @r"

        from collections import \
          Counter, defaultdict
        ",
        );

        let source = r#"
from collections import \
  Counter, OrderedDict
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @r"

        from collections import \
          Counter, OrderedDict, defaultdict
        ",
        );

        let source = r#"
from collections import \
  Counter, \
  OrderedDict
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @r"

        from collections import \
          Counter, \
          OrderedDict, defaultdict
        ",
        );

        /*
        from collections import (
            Collector # comment
        )

        from collections import (
            Collector, # comment
        )

        from collections import (
            Collector # comment
            ,
        )

        from collections import (
            Collector
            # comment
            ,
        )
                 */

        let source = r#"
from collections import (
  Counter # comment
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter, defaultdict # comment
        )
        ",
        );

        let source = r#"
from collections import (
  Counter, # comment
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter, defaultdict, # comment
        )
        ",
        );

        let source = r#"
from collections import (
  Counter # comment
  ,
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter, defaultdict # comment
          ,
        )
        ",
        );

        let source = r#"
from collections import (
  Counter
  # comment
  ,
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          Counter, defaultdict
          # comment
          ,
        )
        ",
        );

        let source = r#"
from collections import (
  # comment 1
  Counter # comment 2
  # comment 3
)
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import (
          # comment 1
          Counter, defaultdict # comment 2
          # comment 3
        )
        ",
        );

        let source = r#"
from collections import Counter # comment
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import Counter, defaultdict # comment
        ",
        );

        let source = r#"
from collections import Counter, OrderedDict # comment
"#;
        insta::assert_snapshot!(
            snapshot(source, "defaultdict"),
            @"

        from collections import Counter, OrderedDict, defaultdict # comment
        ",
        );
    }
}
