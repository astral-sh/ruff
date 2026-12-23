use std::fmt::{Debug, Write};

use insta::assert_snapshot;

use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor, TraversalSignal};
use ruff_python_ast::{
    AnyNode, AstNode, BoolOp, Builder, CmpOp, Expr, NodeKind, Operator, Singleton, Suite, UnaryOp,
    build,
};
use ruff_python_parser::{
    Mode, ParseOptions, parse, parse_expression, parse_module, parse_unchecked,
};
use ruff_python_trivia::textwrap::dedent;
use ruff_text_size::Ranged;

#[test]
fn interleaved_call_arguments() {
    let trace = trace_source_order_visitation("f(before, key=value, *after, **rest)");
    assert_snapshot!(trace);
}

#[test]
fn call_arguments_from_both_ends() {
    let source = "f(before, key=value, *after, **rest)";
    let parsed = parse_expression(source).unwrap();
    let call = parsed.expr().as_call_expr().unwrap();
    let mut arguments = call
        .arguments()
        .iter_source_order()
        .map(|arg| &source[arg.range()]);

    assert_eq!(arguments.len(), 4);
    assert_eq!(arguments.next_back(), Some("**rest"));
    assert_eq!(arguments.next(), Some("before"));
    assert_eq!(arguments.len(), 2);
    assert_eq!(arguments.next_back(), Some("*after"));
    assert_eq!(arguments.next(), Some("key=value"));
    assert_eq!(arguments.len(), 0);
    assert_eq!(arguments.next_back(), None);
    assert_eq!(arguments.next(), None);
}

#[test]
fn call_arguments_with_equal_offsets() {
    let parsed = parse_expression("f(a, key=b)").unwrap();
    let call = parsed.expr().as_call_expr().unwrap();
    let original = call.arguments();
    let mut builder = Builder::default();
    let args = builder.copy_nodes(original.args());
    let keyword = original.keywords().first().unwrap();
    let arg = keyword.arg().map(|name| builder.copy_node(name));
    let value = builder.copy_node(keyword.value());
    // A synthesized call can give both arguments the same source range.
    let keyword = builder.add(build::Keyword {
        range: original.args().first().unwrap().range(),
        arg,
        value,
    });
    let keywords = builder.list([keyword]);
    let id = builder.add(build::Arguments {
        range: original.range(),
        args,
        keywords,
    });

    let mut arguments = builder.get(id).iter_source_order();
    assert!(arguments.next_back().unwrap().as_keyword().is_some());
    assert!(arguments.next().unwrap().as_keyword().is_none());
    assert_eq!(arguments.len(), 0);
}

#[test]
fn copied_call_arguments_in_source_order() {
    let source = "f(before, key=[x, y], *after, **rest)";
    let parsed = parse_expression(source).unwrap();
    let call = parsed.expr().as_call_expr().unwrap();
    let mut builder = Builder::default();
    // Copying the list inside the keyword writes its elements between the two argument lists.
    let id = builder.copy_node(call.arguments());
    let arguments = builder.get(id);

    assert_eq!(arguments.args().len(), 2);
    assert_eq!(arguments.keywords().len(), 2);
    let children = arguments
        .children()
        .map(|child| &source[child.range()])
        .collect::<Vec<_>>();
    assert_eq!(children, ["before", "key=[x, y]", "*after", "**rest"]);
    let names = arguments
        .descendants()
        .filter(|node| node.kind() == NodeKind::ExprName)
        .map(|node| &source[node.range()])
        .collect::<Vec<_>>();
    assert_eq!(names, ["before", "x", "y", "after", "rest"]);
}

#[test]
fn find_multiple_keywords_in_source_order() {
    let source = "f(pos, sep=first, *items, **mapping, last=end, sep=duplicate)";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Expression));
    let call = parsed
        .syntax()
        .as_expression()
        .unwrap()
        .body()
        .as_call_expr()
        .unwrap();
    let arguments = call.arguments();
    let requests = ["last", "positional", "sep", "missing", "sep"];
    let expected = std::array::from_fn(|i| arguments.find_argument_value(requests[i], i));
    assert_eq!(arguments.find_argument_values(requests), expected);
    let values = arguments
        .find_keywords(["last", "sep", "missing", "sep"])
        .map(|keyword| keyword.map(|kw| &source[kw.value().range()]));
    assert_eq!(values, [Some("end"), Some("first"), None, Some("first")]);
    assert!(arguments.find_keywords([]).is_empty());
    let duplicate = arguments.keywords().last().unwrap();
    assert_eq!(arguments.keyword_position(duplicate), Some(5));
}

#[test]
fn find_call_argument_in_source_order() {
    let source = "f(first, *rest, named=keyword, *more)";
    let parsed = ruff_python_parser::parse_expression(source).unwrap();
    let call = parsed.expr().as_call_expr().unwrap();
    let arguments = call.arguments();
    let value = |name, position| {
        arguments
            .find_argument_value(name, position)
            .map(|arg| &source[arg.range()])
    };

    assert_eq!(value("named", 0), Some("keyword"));
    assert_eq!(value("other", 0), Some("first"));
    assert_eq!(value("other", 1), None);
}

#[test]
fn fixed_positional_call_shape() {
    let positional = parse_expression("f(a, *items)").unwrap();
    let call = positional.expr().as_call_expr().unwrap();
    assert!(call.arguments().as_positional_array::<2>().is_some());

    let mixed = parse_expression("f(key=b, *items)").unwrap();
    let call = mixed.expr().as_call_expr().unwrap();
    assert!(call.arguments().as_positional_array::<2>().is_none());

    let parsed = parse_expression("f()").unwrap();
    let call = parsed.expr().as_call_expr().unwrap();
    let arguments = call.arguments();
    assert!(matches!(arguments.as_positional_array::<0>(), Some([])));
}

#[test]
fn unpacked_call_keywords() {
    let parsed = parse_expression("f(key=value, *args, **kwargs)").unwrap();
    let call = parsed.expr().as_call_expr().unwrap();
    let arguments = call.arguments();
    let flags: Vec<_> = arguments
        .keywords()
        .iter()
        .map(ruff_python_ast::Keyword::is_variadic)
        .collect();
    assert_eq!(flags, [false, true]);
}

#[test]
fn function_arguments() {
    let source = r"def a(b, c,/, d, e = 20, *args, named=5, other=20, **kwargs): pass";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn function_positional_only_with_default() {
    let source = r"def a(b, c = 34,/, e = 20, *args): pass";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn compare() {
    let source = r"4 < x < 5";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn list_comprehension() {
    let source = "[x for x in numbers]";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn dict_comprehension() {
    let source = "{x: x**2 for x in numbers}";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn set_comprehension() {
    let source = "{x for x in numbers}";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn recovered_dictionary_unpacking() {
    #[derive(Default)]
    struct Names<'a>(Vec<&'a str>);

    impl<'a> SourceOrderVisitor<'a> for Names<'a> {
        fn enter_node(&mut self, kind: AnyNode<'a>) -> TraversalSignal {
            if let AnyNode::ExprName(name) = kind {
                self.0.push(name.id());
            }
            TraversalSignal::Traverse
        }
    }

    let source = dedent(
        "
        match x:
            case {**  # capture
                  rest} + 1: pass
        ",
    );
    let parsed = parse_unchecked(&source, ParseOptions::from(Mode::Module));
    assert!(!parsed.errors().is_empty());
    let mut names = Names::default();
    names.visit_mod(parsed.syntax());
    assert_eq!(names.0, ["x", "rest"]);
}

#[test]
fn mapping_items_from_both_ends() {
    let source = "match x:\n    case {1: a, **first, 2: b, **last}: pass";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Module))
        .try_into_module()
        .unwrap();
    let stmt = parsed.suite().first().unwrap().as_match_stmt().unwrap();
    let case = stmt.cases().first().unwrap();
    let items = case.pattern().as_match_mapping().unwrap().items();
    let expected: Vec<_> = items.into_iter().collect();
    let mut iter = items.into_iter();
    assert_eq!(iter.next_back(), Some(expected[3]));
    assert_eq!(iter.next(), Some(expected[0]));
    assert_eq!(iter.next_back(), Some(expected[2]));
    assert_eq!(iter.next_back(), Some(expected[1]));
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next_back(), None);
}

#[test]
fn mapping_pattern_with_misplaced_captures() {
    let source = dedent(
        "
        match x:
            case {'a': a, **first, 'b': b, **second}: pass
        ",
    );
    let parsed = parse_unchecked(&source, ParseOptions::from(Mode::Module));
    assert!(!parsed.errors().is_empty());

    let mut visitor = RecordVisitor::default();
    visitor.visit_mod(parsed.syntax());
    assert_snapshot!(visitor.output);
}

#[test]
fn match_class_pattern() {
    let source = r"
match x:
    case Point2D(0, 0):
        ...
    case Point3D(x=0, y=0, z=0):
        ...
";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn decorators() {
    let source = r"
@decorator
def a():
    pass

@test
class A:
    pass
";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn type_aliases() {
    let source = r"type X[T: str, U, *Ts, **P] = list[T]";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn class_type_parameters() {
    let source = r"class X[T: str, U, *Ts, **P]: ...";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn function_type_parameters() {
    let source = r"def X[T: str, U, *Ts, **P](): ...";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn string_literals() {
    let source = r"'a' 'b' 'c'";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn bytes_literals() {
    let source = r"b'a' b'b' b'c'";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn f_string_parts_from_either_end() {
    for (source, starts) in [("f''", &[0][..]), ("f'' 'x' f''", &[0, 4, 8])] {
        let parsed = parse_expression(source).unwrap();
        let mut parts = parsed.expr().as_f_string_expr().unwrap().value().iter();
        let mut expected = starts.iter().copied();
        while let Some(first) = expected.next() {
            assert_eq!(parts.len(), expected.len() + 1);
            assert_eq!(parts.next().map(|part| part.start().to_u32()), Some(first));
            assert_eq!(parts.len(), expected.len());
            assert_eq!(
                parts.next_back().map(|part| part.start().to_u32()),
                expected.next_back()
            );
        }
        assert_eq!(parts.len(), 0);
        assert!(parts.next().is_none());
        assert!(parts.next_back().is_none());
    }
}

#[test]
fn f_strings() {
    let source = r"'pre' f'foo {bar:.{x}f} baz'";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

#[test]
fn t_strings() {
    let source = r"t'pre' t'foo {bar:.{x}f} baz'";

    let trace = trace_source_order_visitation(source);

    assert_snapshot!(trace);
}

fn trace_source_order_visitation(source: &str) -> String {
    let parsed = parse(source, ParseOptions::from(Mode::Module)).unwrap();

    let mut visitor = RecordVisitor::default();
    visitor.visit_mod(parsed.syntax());

    visitor.output
}

#[test]
fn suites_and_annotations() {
    #[derive(Default)]
    struct Roles {
        suites: Vec<usize>,
        annotations: Vec<String>,
    }
    impl<'a> SourceOrderVisitor<'a> for Roles {
        fn visit_body(&mut self, body: Suite<'a>) {
            self.suites.push(body.len());
            source_order::walk_body(self, body);
        }

        fn visit_annotation(&mut self, expr: Expr<'a>) {
            if let Some(name) = expr.as_name_expr() {
                self.annotations.push(name.id().to_string());
            }
            source_order::walk_annotation(self, expr);
        }
    }

    let parsed = parse(
        "def f(x: A) -> B:\n    y: C = x\n    return y\n",
        ParseOptions::from(Mode::Module),
    )
    .unwrap();
    let mut roles = Roles::default();
    roles.visit_mod(parsed.syntax());
    assert_eq!(roles.suites, [1, 2]);
    assert_eq!(roles.annotations, ["A", "B", "C"]);
}

#[test]
fn skipped_statement_leaves_before_its_sibling() {
    #[derive(Default)]
    struct Trace(Vec<(&'static str, NodeKind)>);

    impl<'a> SourceOrderVisitor<'a> for Trace {
        fn enter_node(&mut self, node: AnyNode<'a>) -> TraversalSignal {
            self.0.push(("enter", node.node_kind()));
            if matches!(node, AnyNode::StmtIf(_)) {
                TraversalSignal::Skip
            } else {
                TraversalSignal::Traverse
            }
        }

        fn leave_node(&mut self, node: AnyNode<'a>) {
            self.0.push(("leave", node.node_kind()));
        }
    }

    let parsed = parse_module("if condition:\n    pass\npass\n").unwrap();
    let mut trace = Trace::default();
    trace.visit_body(parsed.syntax().body());
    assert_eq!(
        trace.0,
        [
            ("enter", NodeKind::StmtIf),
            ("leave", NodeKind::StmtIf),
            ("enter", NodeKind::StmtPass),
            ("leave", NodeKind::StmtPass),
        ],
    );
}

#[test]
fn typed_and_erased_argument_walks_skip_the_same_children() {
    #[derive(Default)]
    struct Trace(Vec<(&'static str, NodeKind)>);

    impl<'a> SourceOrderVisitor<'a> for Trace {
        fn enter_node(&mut self, node: AnyNode<'a>) -> TraversalSignal {
            self.0.push(("enter", node.node_kind()));
            match node {
                AnyNode::ExprBinOp(_) | AnyNode::Keyword(_) => TraversalSignal::Skip,
                _ => TraversalSignal::Traverse,
            }
        }

        fn leave_node(&mut self, node: AnyNode<'a>) {
            self.0.push(("leave", node.node_kind()));
        }
    }

    let parsed = parse_expression("f(a + b, c, k=d)").unwrap();
    let arguments = parsed.expr().as_call_expr().unwrap().arguments();
    let mut typed = Trace::default();
    source_order::walk_arguments(&mut typed, arguments);
    let mut erased = Trace::default();
    source_order::walk_node(&mut erased, arguments.into());
    assert_eq!(typed.0, erased.0);
    assert_eq!(
        typed.0,
        [
            ("enter", NodeKind::Arguments),
            ("enter", NodeKind::ExprBinOp),
            ("leave", NodeKind::ExprBinOp),
            ("enter", NodeKind::ExprName),
            ("leave", NodeKind::ExprName),
            ("enter", NodeKind::Keyword),
            ("leave", NodeKind::Keyword),
            ("leave", NodeKind::Arguments),
        ],
    );
}

/// Emits a `tree` with a node for every visited AST node (labelled by the AST node's kind)
/// and leaves for attributes.
#[derive(Default)]
struct RecordVisitor {
    depth: usize,
    output: String,
}

impl RecordVisitor {
    fn emit(&mut self, text: &dyn Debug) {
        for _ in 0..self.depth {
            self.output.push_str("  ");
        }

        writeln!(self.output, "- {text:?}").unwrap();
    }
}

impl<'a> SourceOrderVisitor<'a> for RecordVisitor {
    fn enter_node(&mut self, kind: AnyNode<'a>) -> TraversalSignal {
        self.emit(&kind.node_kind());
        self.depth += 1;

        TraversalSignal::Traverse
    }

    fn leave_node(&mut self, _node: AnyNode<'a>) {
        self.depth -= 1;
    }

    fn visit_singleton(&mut self, singleton: Singleton) {
        self.emit(&singleton);
    }

    fn visit_bool_op(&mut self, bool_op: BoolOp) {
        self.emit(&bool_op);
    }

    fn visit_operator(&mut self, operator: Operator) {
        self.emit(&operator);
    }

    fn visit_unary_op(&mut self, unary_op: UnaryOp) {
        self.emit(&unary_op);
    }

    fn visit_cmp_op(&mut self, cmp_op: CmpOp) {
        self.emit(&cmp_op);
    }
}
