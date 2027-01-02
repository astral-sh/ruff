//! Analysis of a module's `__all__` before semantic indexing.

use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_python_ast::name::Name;
use ruff_python_ast::token::{TokenFlags, TokenKind};
use ruff_python_ast::visitor::source_order::{
    SourceOrderVisitor, walk_expr as walk_source_order_expr, walk_stmt,
};
use ruff_python_ast::{Expr, ExprKind, Identifier, NodeList, Stmt, StmtKind, Suite};
use ruff_python_parser::{Mode, lexer::lex, parse_module};

use crate::{Db, ProgramFile};

/// Returns the elements of a list or tuple directly assigned to `__all__`.
fn literal_dunder_all_assignment(
    stmt: Stmt<'_>,
) -> Option<NodeList<'_, ruff_python_ast::kind::Expr>> {
    let (target, value) = match stmt.classify() {
        StmtKind::Assign(stmt_assign) => {
            let targets = stmt_assign.targets();
            let value = stmt_assign.value();

            let [target] = targets.as_array()?;
            (target, value)
        }
        StmtKind::AnnAssign(stmt_ann_assign) if let Some(value) = stmt_ann_assign.value() => {
            let target = stmt_ann_assign.target();
            (target, value)
        }
        _ => return None,
    };
    if !matches!(target.classify(), ExprKind::Name(name) if name.id() == "__all__") {
        return None;
    }
    value.as_list_or_tuple_elements()
}

/// The exports of a module with a literal `__all__`.
#[derive(Debug, PartialEq, Eq, get_size2::GetSize)]
pub struct StaticDunderAll {
    pub names: Box<[Name]>,
    pub getattr: ModuleGetAttr,
}

/// What the scan for `__all__` tells us about a module-level `__getattr__`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize)]
pub enum ModuleGetAttr {
    Absent,
    Unknown,
}

/// Returns a literal `__all__` without resolving imports or indexing the file.
///
/// This avoids expanding every name from a module that defines a small `__all__` after importing
/// a large namespace. Other uses of `__all__` fall back to collecting all potentially exported names.
#[salsa::tracked(returns(as_ref), heap_size=ruff_memory_usage::heap_size)]
pub fn static_dunder_all(db: &dyn Db, file: ProgramFile<'_>) -> Option<StaticDunderAll> {
    let source_file = file.file(db);
    // A wildcard import may visit hundreds of dependencies just to discover their exports.
    // Checked files need a complete AST anyway, and bundled stubs can be parsed without
    // caching their decompressed source.
    if !source_file.path(db).is_vendored_path() && !db.should_check_file(source_file) {
        let source = source_text(db, source_file);
        if source.as_notebook().is_none()
            && let Some(exports) = isolated_dunder_all(source.as_str())
        {
            return Some(exports);
        }
    }

    let module = parsed_module(db, file.python_file(db)).load(db);
    Some(StaticDunderAll {
        names: literal_exports(module.suite())?,
        getattr: ModuleGetAttr::Unknown,
    })
}

/// If `__all__` occurs just once, at the start of a module-level statement, parse only
/// that logical line. Fall back to the full AST whenever the tokens can't rule out other uses.
fn isolated_dunder_all(source: &str) -> Option<StaticDunderAll> {
    if !source.contains("__all__") {
        return None;
    }

    let mut lexer = lex(source, Mode::Module);
    let mut previous = TokenKind::Newline;
    let mut indent = 0;
    let mut start = None;
    let mut end = None;
    let mut getattr = ModuleGetAttr::Absent;
    let mut in_from_import = false;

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
                let name = &source[range];
                if name == "__getattr__" {
                    getattr = ModuleGetAttr::Unknown;
                } else if name == "__all__" {
                    if start.is_some() || indent != 0 || previous != TokenKind::Newline {
                        return None;
                    }
                    start = Some(range.start().to_usize());
                }
            }
            TokenKind::Newline => {
                if start.is_some() && end.is_none() {
                    end = Some(lexer.current_range().end().to_usize());
                }
                in_from_import = false;
            }
            // Include malformed imports like `from mod import (*)` that the parser can recover.
            TokenKind::From => in_from_import = true,
            TokenKind::Semi => in_from_import = false,
            TokenKind::Star if in_from_import => {
                // A later wildcard import could overwrite __all__. Even an earlier
                // wildcard import could bind __getattr__ without naming it.
                if start.is_some() {
                    return None;
                }
                getattr = ModuleGetAttr::Unknown;
            }
            _ => {}
        }
        previous = kind;
    }

    let line = parse_module(&source[start?..end?]).ok()?;
    Some(StaticDunderAll {
        names: literal_exports(line.suite())?,
        getattr,
    })
}

fn literal_exports(suite: Suite<'_>) -> Option<Box<[Name]>> {
    let (position, elements) = suite.iter().enumerate().find_map(|(position, stmt)| {
        literal_dunder_all_assignment(stmt).map(|elements| (position, elements))
    })?;
    let mut names = elements
        .iter()
        .map(|element| {
            Some(Name::new(
                element.as_string_literal_expr()?.value().to_str(),
            ))
        })
        .collect::<Option<Vec<_>>>()?;

    for (index, stmt) in suite.iter().enumerate() {
        let mut finder = UnknownDunderAllUse {
            initialized: index > position,
            found: false,
        };
        if index == position {
            if let StmtKind::AnnAssign(assignment) = stmt.classify() {
                finder.visit_expr(assignment.annotation());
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
    fn visit_expr(&mut self, expr: Expr<'a>) {
        let kind = expr.classify();
        if let ExprKind::Name(name) = kind
            && name.id() == "__all__"
        {
            self.found = true;
        } else if !self.found {
            walk_source_order_expr(self, kind);
        }
    }

    fn visit_identifier(&mut self, identifier: Identifier<'a>) {
        if identifier == "__all__" {
            self.found = true;
        }
    }

    fn visit_stmt(&mut self, stmt: Stmt<'a>) {
        if self.found {
            return;
        }
        let kind = stmt.classify();
        // A wildcard import can replace an existing `__all__`, but one before the literal
        // assignment is overwritten by that assignment.
        if self.initialized
            && let StmtKind::ImportFrom(import) = kind
            && import.names().iter().any(|alias| alias.name() == "*")
        {
            self.found = true;
        } else {
            walk_stmt(self, kind);
        }
    }
}
