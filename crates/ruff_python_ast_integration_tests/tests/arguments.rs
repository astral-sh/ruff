use ruff_python_ast::Arguments;
use ruff_python_parser::{Mode, ParseOptions, parse_unchecked};
use ruff_text_size::{Ranged, TextSize};

fn call_arguments(source: &str) -> Arguments {
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Expression));
    let expression = parsed.into_syntax().expression().unwrap();
    expression.body.call_expr().unwrap().arguments
}

#[test]
fn argument_index_in_source_order() {
    let arguments = call_arguments("f(a, key=b, *items)");

    assert_eq!(arguments.index_at_offset(TextSize::of("f(a")), 0);
    assert_eq!(arguments.index_at_offset(TextSize::of("f(a,")), 1);
    assert_eq!(arguments.index_at_offset(TextSize::of("f(a, key=b")), 1);
    assert_eq!(arguments.index_at_offset(TextSize::of("f(a, key=b, *")), 2);
    assert_eq!(arguments.index_at_offset(arguments.end()), 3);
}

#[test]
fn argument_index_in_a_long_call() {
    let arguments = call_arguments("f(a, b, c, d, e, f, g, h, key=value)");

    assert_eq!(arguments.index_at_offset(arguments.items[7].end()), 7);
    assert_eq!(arguments.index_at_offset(arguments.items[8].start()), 8);
    assert_eq!(arguments.index_at_offset(arguments.end()), 9);
}

#[test]
fn first_positional_can_be_starred() {
    let arguments = call_arguments("f(key=value, *items)");

    let keyword = &arguments.items[0];
    assert!(keyword.is_keyword());
    assert!(!keyword.is_variadic());
    let starred = &arguments.items[1];
    assert!(starred.is_positional());
    assert!(starred.is_variadic());

    assert!(arguments.first_positional().unwrap().is_starred_expr());
    assert!(arguments.find_positional(0).is_none());
    assert!(arguments.any_unpacking());
    assert!(!arguments.any_keyword_unpacking());
}

#[test]
fn keyword_unpacking_counts_as_a_keyword() {
    let arguments = call_arguments("f(**kwargs)");

    assert!(arguments.items[0].is_keyword());
    assert!(arguments.items[0].is_variadic());
    assert!(arguments.any_keywords());
    assert!(arguments.any_unpacking());
    assert!(arguments.any_keyword_unpacking());
}

#[test]
fn find_argument_by_name_or_position() {
    let source = "f(first, *rest, named=keyword, *more)";
    let arguments = call_arguments(source);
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
fn find_argument_values_prefers_keywords() {
    let source = "f(a, b, *items, x=c, z=d)";
    let values = call_arguments(source)
        .find_argument_values(["x", "y", "z", "missing"])
        .map(|value| value.map(|expr| &source[expr.range()]));

    assert_eq!(values, [Some("c"), Some("b"), Some("d"), None]);
}

#[test]
fn duplicate_keywords_use_the_first_value() {
    let source = "f(pos, sep=first, *items, **mapping, last=end, sep=duplicate)";
    let arguments = call_arguments(source);
    let keywords = arguments
        .find_keywords(["last", "sep", "missing", "sep"])
        .map(|keyword| keyword.map(|kw| &source[kw.value.range()]));
    let values = arguments
        .find_argument_values(["last", "sep", "missing", "sep"])
        .map(|value| value.map(|expr| &source[expr.range()]));

    assert_eq!(keywords, [Some("end"), Some("first"), None, Some("first")]);
    assert_eq!(values, [Some("end"), Some("first"), None, Some("first")]);
}

fn positional_pair(source: &str) -> Option<[&str; 2]> {
    call_arguments(source)
        .as_positional_array()
        .map(|args| args.map(|expr| &source[expr.range()]))
}

#[test]
fn positional_array_requires_exact_arity() {
    assert_eq!(call_arguments("f()").as_positional_array::<0>(), Some([]));
    assert_eq!(positional_pair("f(a, b)"), Some(["a", "b"]));
    assert_eq!(positional_pair("f(a, *items)"), Some(["a", "*items"]));
    assert_eq!(positional_pair("f(a, b, c)"), None);
}

#[test]
fn positional_array_excludes_keywords() {
    assert_eq!(positional_pair("f(a, key=b)"), None);
    assert_eq!(positional_pair("f(key=b, *items)"), None);
    assert_eq!(positional_pair("f(a, **kwargs)"), None);
}

fn evaluation_order(source: &str) -> Vec<&str> {
    let mut order = Vec::new();
    call_arguments(source).for_each_in_evaluation_order(|argument| {
        order.push(&source[argument.value().range()]);
    });
    order
}

#[test]
fn evaluation_order_preserves_positional_and_keyword_order() {
    assert!(evaluation_order("f()").is_empty());
    assert_eq!(evaluation_order("f(x, y)"), ["x", "y"]);
    assert_eq!(evaluation_order("f(a=x, b=y)"), ["x", "y"]);
}

#[test]
fn starred_arguments_are_evaluated_before_keywords() {
    assert_eq!(evaluation_order("f(a=x, *y, b=z)"), ["*y", "x", "z"]);
    assert_eq!(
        evaluation_order("f(w, a=x, *y, b=z)"),
        ["w", "*y", "x", "z"]
    );
}
