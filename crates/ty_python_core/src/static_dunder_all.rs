//! Analysis of a module's `__all__` before semantic indexing.

use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_python_ast::{
    self as ast,
    name::Name,
    token::{TokenFlags, TokenKind},
    visitor::source_order::{
        SourceOrderVisitor, walk_expr as walk_source_order_expr,
        walk_stmt as walk_source_order_stmt,
    },
};
use ruff_python_parser::{Mode, lexer::lex, parse_module};

use crate::{Db, ProgramFile};

/// Returns the elements of a list or tuple directly assigned to `__all__`.
fn literal_dunder_all_assignment(stmt: &ast::Stmt) -> Option<&[ast::Expr]> {
    let (target, value) = match stmt {
        ast::Stmt::Assign(ast::StmtAssign { targets, value, .. }) => {
            let [target] = targets.as_slice() else {
                return None;
            };
            (target, value.as_ref())
        }
        ast::Stmt::AnnAssign(ast::StmtAnnAssign {
            target,
            value: Some(value),
            ..
        }) => (target.as_ref(), value.as_ref()),
        _ => return None,
    };
    if !matches!(target, ast::Expr::Name(name) if name.id == "__all__") {
        return None;
    }
    match value {
        ast::Expr::List(ast::ExprList { elts, .. })
        | ast::Expr::Tuple(ast::ExprTuple { elts, .. }) => Some(elts),
        _ => None,
    }
}

/// Returns a literal `__all__` without resolving imports or indexing the file.
///
/// This avoids expanding every name from a module that defines a small `__all__` after importing
/// a large namespace. Other uses of `__all__` fall back to collecting all potentially exported names.
#[salsa::tracked(returns(as_deref), heap_size=ruff_memory_usage::heap_size)]
pub fn static_dunder_all(db: &dyn Db, file: ProgramFile<'_>) -> Option<Box<[Name]>> {
    let source_file = file.file(db);
    // A wildcard import may visit hundreds of dependencies just to discover their exports.
    // Checked files need a complete AST anyway, and bundled stubs can be parsed without
    // caching their decompressed source.
    if !source_file.path(db).is_vendored_path() && !db.should_check_file(source_file) {
        let source = source_text(db, source_file);
        if source.as_notebook().is_none()
            && let Some(names) = isolated_dunder_all(source.as_str())
        {
            return Some(names);
        }
    }

    let module = parsed_module(db, file.python_file(db)).load(db);
    literal_exports(module.suite())
}

/// If `__all__` occurs just once, at the start of a module-level statement, parse only
/// that logical line. Fall back to the full AST whenever the tokens can't rule out other uses.
fn isolated_dunder_all(source: &str) -> Option<Box<[Name]>> {
    if !source.contains("__all__") {
        return None;
    }

    let mut lexer = lex(source, Mode::Module);
    let mut previous = TokenKind::Newline;
    let mut indent = 0;
    let mut start = None;
    let mut end = None;

    loop {
        let kind = lexer.next_token();
        match kind {
            TokenKind::EndOfFile => break,
            TokenKind::Unknown => return None,
            TokenKind::Indent => {
                indent += 1;
                continue;
            }
            TokenKind::Dedent => {
                indent -= 1;
                continue;
            }
            TokenKind::NonLogicalNewline | TokenKind::Comment => continue,
            TokenKind::Identifier => {
                // Python normalizes identifiers, so a different spelling could refer to __all__.
                if lexer
                    .current_flags()
                    .contains(TokenFlags::NON_ASCII_IDENTIFIER)
                {
                    return None;
                }
                let range = lexer.current_range();
                if &source[range] == "__all__" {
                    if start.is_some() || indent != 0 || previous != TokenKind::Newline {
                        return None;
                    }
                    start = Some(range.start().to_usize());
                }
            }
            TokenKind::Newline if start.is_some() && end.is_none() => {
                end = Some(lexer.current_range().end().to_usize());
            }
            // A later wildcard import could overwrite __all__ without naming it.
            TokenKind::Star if start.is_some() && previous == TokenKind::Import => return None,
            _ => {}
        }
        previous = kind;
    }

    let line = parse_module(&source[start?..end?]).ok()?;
    literal_exports(line.suite())
}

fn literal_exports(suite: &[ast::Stmt]) -> Option<Box<[Name]>> {
    let (position, elements) = suite.iter().enumerate().find_map(|(position, stmt)| {
        literal_dunder_all_assignment(stmt).map(|elements| (position, elements))
    })?;
    let mut names = elements
        .iter()
        .map(|element| Some(Name::new(element.as_string_literal_expr()?.value.to_str())))
        .collect::<Option<Vec<_>>>()?;

    for (index, stmt) in suite.iter().enumerate() {
        let mut finder = UnknownDunderAllUse {
            initialized: index > position,
            found: false,
        };
        if index == position {
            if let ast::Stmt::AnnAssign(assignment) = stmt {
                finder.visit_expr(&assignment.annotation);
            }
        } else {
            finder.visit_stmt(stmt);
        }
        if finder.found {
            return None;
        }
    }

    names.sort_unstable();
    names.dedup();
    Some(names.into_boxed_slice())
}

/// Finds operations that cannot be evaluated by `static_dunder_all`.
struct UnknownDunderAllUse {
    initialized: bool,
    found: bool,
}

impl<'a> SourceOrderVisitor<'a> for UnknownDunderAllUse {
    fn visit_expr(&mut self, expr: &'a ast::Expr) {
        if let ast::Expr::Name(name) = expr
            && name.id == "__all__"
        {
            self.found = true;
        } else if !self.found {
            walk_source_order_expr(self, expr);
        }
    }

    fn visit_identifier(&mut self, identifier: &'a ast::Identifier) {
        if identifier == "__all__" {
            self.found = true;
        }
    }

    fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
        // A wildcard import can replace an existing `__all__`, but one before the literal
        // assignment is overwritten by that assignment.
        if self.initialized
            && let ast::Stmt::ImportFrom(import) = stmt
            && import.names.iter().any(|alias| &alias.name == "*")
        {
            self.found = true;
        } else if !self.found {
            walk_source_order_stmt(self, stmt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolated_assignment_matches_the_full_ast() {
        for source in [
            "__all__ = ['x']",
            "__all__: tuple[str, ...] = ('z', 'a', 'z')\nx = 3 * 4\n",
            "from other import *\ndef f():\n    pass\n__all__ = [\n    'f',\n]\n",
            "x = '''\n__all__ = ['ignored']\n'''\n__all__ = [] # __all__\n",
        ] {
            let module = parse_module(source).unwrap();
            let expected = literal_exports(module.suite()).unwrap();
            assert_eq!(isolated_dunder_all(source).unwrap(), expected, "{source}");
        }
    }

    #[test]
    fn ambiguous_exports_require_the_full_ast() {
        for source in [
            "__all__ = names",
            "if cond:\n    __all__ = ['x']",
            "if cond: \\\n__all__ = ['x']",
            "call(\n__all__ = ['x']\n)",
            "x = '''\n__all__ = ['x']\n'''",
            "old = __all__\n__all__ = ['x']",
            "__all__ = ['x']\n__all__.append('y')",
            "__all__ = ['x']\nprint(f'{__all__}')",
            "__all__ = ['x']\n__ａｌｌ__ = ['y']",
            "__all__ = ['x']\nfrom other import \\\n*",
        ] {
            assert!(isolated_dunder_all(source).is_none(), "{source}");
        }
    }
}
