//! Built-in source lint rules for ty.

use std::sync::LazyLock;

use ty_linter::RuleRegistry;
use ty_python_semantic::lint::{LintRegistry, LintRegistryBuilder};

pub static SOURCE_RULES: RuleRegistry = RuleRegistry::new(&[]);

/// Returns the registry used for rule selection, configuration and documentation.
pub fn default_lint_registry() -> &'static LintRegistry {
    static REGISTRY: LazyLock<LintRegistry> = LazyLock::new(|| {
        let mut registry = LintRegistryBuilder::default();
        register_lints(&mut registry);
        registry.build()
    });
    &REGISTRY
}

pub fn register_lints(registry: &mut LintRegistryBuilder) {
    ty_python_semantic::register_lints(registry);
    SOURCE_RULES.register_lints(registry);
}
