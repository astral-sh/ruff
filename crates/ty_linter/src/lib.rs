//! Registration, traversal, and diagnostic reporting for ty source lints.

use ruff_db::diagnostic::{Diagnostic, IntoDiagnosticMessage};
use ruff_db::parsed::ParsedModuleRef;
use ruff_python_ast::{AnyNodeRef, ModModule, token::Tokens};
use ruff_text_size::TextRange;
use ty_python_core::ProgramFile;
use ty_python_semantic::lint::{LintId, LintMetadata, LintRegistryBuilder};
use ty_python_semantic::{Db, DiagnosticGuard, FileLintDiagnostics, SemanticModel};

use crate::visitor::AstChecks;
pub use crate::visitor::NodeRegistration;

mod visitor;

/// A source lint and the callbacks it registers when enabled for a file.
pub struct Rule {
    pub lint: &'static LintMetadata,
    pub register: fn(&mut Registration<'_, '_>),
}

/// The source rules available to the checker.
pub struct RuleRegistry {
    rules: &'static [Rule],
}

impl RuleRegistry {
    pub const fn new(rules: &'static [Rule]) -> Self {
        Self { rules }
    }

    pub fn register_lints(&self, registry: &mut LintRegistryBuilder) {
        for rule in self.rules {
            registry.register_lint(rule.lint);
        }
    }

    /// Runs enabled source lints after type checking and before checking for unused suppressions.
    pub fn check_file(
        &self,
        db: &dyn Db,
        file: ProgramFile<'_>,
    ) -> Result<Box<[Diagnostic]>, Diagnostic> {
        if self.rules.is_empty() {
            return ty_python_semantic::check_file(db, file);
        }

        ty_python_semantic::check_file_with(db, file, |source, parsed, diagnostics| {
            let model = SemanticModel::new(db, file);
            let selection = db.rule_selection(file.file(db));
            let mut checks = Checks::default();
            for rule in self.rules {
                if selection.is_enabled(LintId::of(rule.lint)) {
                    (rule.register)(&mut Registration {
                        lint: rule.lint,
                        model: &model,
                        checks: &mut checks,
                    });
                }
            }

            let context = FileContext {
                db,
                source,
                parsed,
                diagnostics,
            };
            for handler in &checks.tokens {
                (handler.check)(&context.syntax(handler.lint, &[]));
            }
            if let Some(ast) = &checks.ast {
                ast.run(&context, &model);
            }
        })
    }
}

/// A semantic lint that prepares state once per file.
pub trait Lint<'db>: Sized {
    type Node;

    /// Returns `None` if the rule doesn't apply to this file.
    fn prepare(model: &'db SemanticModel<'db>) -> Option<Self>;

    fn check(&self, ctx: &SemanticContext<'_>, node: &Self::Node);
}

/// Registers callbacks for one enabled rule in the current file.
pub struct Registration<'a, 'db> {
    lint: &'static LintMetadata,
    model: &'db SemanticModel<'db>,
    checks: &'a mut Checks<'db>,
}

impl Registration<'_, '_> {
    /// Runs a check on the source and tokens once, before the AST traversal.
    pub fn tokens(&mut self, check: fn(&SyntaxContext<'_>)) {
        self.checks.tokens.push(Handler {
            lint: self.lint,
            check,
        });
    }
}

struct Handler<F> {
    lint: &'static LintMetadata,
    check: F,
}

#[derive(Default)]
struct Checks<'db> {
    tokens: Vec<Handler<fn(&SyntaxContext<'_>)>>,
    ast: Option<Box<AstChecks<'db>>>,
}

struct FileContext<'a> {
    db: &'a dyn Db,
    source: &'a str,
    parsed: &'a ParsedModuleRef,
    diagnostics: &'a FileLintDiagnostics<'a>,
}

impl FileContext<'_> {
    fn syntax<'a>(
        &'a self,
        lint: &'static LintMetadata,
        ancestors: &'a [AnyNodeRef<'a>],
    ) -> SyntaxContext<'a> {
        SyntaxContext {
            source: self.source,
            module: self.parsed.syntax(),
            ancestors,
            lint,
            file: self,
        }
    }
}

/// The source and location of a syntax or token check.
pub struct SyntaxContext<'a> {
    pub source: &'a str,
    pub module: &'a ModModule,
    /// Enclosing nodes in source traversal order, with the immediate parent last.
    pub ancestors: &'a [AnyNodeRef<'a>],
    lint: &'static LintMetadata,
    file: &'a FileContext<'a>,
}

impl SyntaxContext<'_> {
    pub fn tokens(&self) -> &Tokens {
        self.file.parsed.tokens(self.file.db)
    }

    /// Reports a finding under the registered rule's name and configured severity.
    pub fn report(
        &self,
        range: TextRange,
        message: impl IntoDiagnosticMessage,
    ) -> Option<DiagnosticGuard<'_>> {
        self.file.diagnostics.report(self.lint, range, message)
    }
}

/// The syntax context and ty's semantic model for the current file.
pub struct SemanticContext<'a> {
    pub model: &'a SemanticModel<'a>,
    syntax: SyntaxContext<'a>,
}

impl<'a> std::ops::Deref for SemanticContext<'a> {
    type Target = SyntaxContext<'a>;

    fn deref(&self) -> &Self::Target {
        &self.syntax
    }
}
