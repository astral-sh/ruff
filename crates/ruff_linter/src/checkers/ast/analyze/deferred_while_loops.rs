use ruff_python_ast::types::Node;

use crate::checkers::ast::Checker;
use crate::codes::Rule;
use crate::rules::flake8_bugbear;

/// Run lint rules over all deferred while-loops in the [`SemanticModel`].
pub(crate) fn deferred_while_loops(checker: &mut Checker) {
    let while_loops = std::mem::take(&mut checker.analyze.while_loops);
    for snapshot in while_loops {
        checker.semantic.restore(snapshot);

        let checker = &*checker;

        if checker.is_rule_enabled(Rule::FunctionUsesLoopVariable) {
            flake8_bugbear::rules::function_uses_loop_variable(
                checker,
                &Node::Stmt(checker.semantic.current_statement()),
            );
        }
    }
}
